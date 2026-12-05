//! Exercise the embedded auth forms and compare their structure with PHP.

#![cfg(feature = "laravel")]

use laravel::{Application, view::view};
use oxblade_adminlte::{AdminLteServiceProvider, AuthForm, AuthFormError, AuthKind, Layout};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};
use regex::Regex;
use serde_json::{Value, json};

#[test]
fn rejects_missing_tokens_and_nonlocal_form_actions() -> Result<(), oxblade_adminlte::InvalidUrl> {
    assert!(matches!(
        AuthForm::new(AuthKind::SignIn, "https://example.test/login".parse()?, "csrf"),
        Err(AuthFormError::InvalidAction)
    ));
    assert!(matches!(
        AuthForm::new(AuthKind::SignIn, "/login".parse()?, ""),
        Err(AuthFormError::MissingToken)
    ));
    assert!(matches!(
        AuthForm::new(
            AuthKind::ResetPassword { token: String::new() },
            "/reset".parse()?,
            "csrf"
        ),
        Err(AuthFormError::MissingToken)
    ));
    Ok(())
}

#[tokio::test]
async fn auth_forms_match_php_fields_and_keep_user_text_escaped() -> Result<(), Box<dyn std::error::Error>> {
    let fixture: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/auth.json"))?;
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_config(|config, _| {
            config.app.debug = false;
        })
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(AdminLteServiceProvider);
        })
        .create();
    let cases = fixture["cases"].as_array().ok_or("missing cases")?;
    let inputs = Regex::new(r#"<input\s+[^>]*type="([^"]*)"\s+name="([^"]*)"[^>]*>"#)?;
    for item in cases {
        let kind = match item["id"].as_str() {
            Some("login") => AuthKind::SignIn,
            Some("registration") => AuthKind::Register,
            Some("request-reset") => AuthKind::RequestReset,
            Some("reset-password") => AuthKind::ResetPassword {
                token: "fixture-reset".into(),
            },
            Some("confirm-password") => AuthKind::ConfirmPassword,
            Some("verify-email") => AuthKind::VerifyEmail,
            _ => return Err("unknown auth fixture".into()),
        };
        let expected = &item["out"];
        let action = expected["form"]["action"]
            .as_str()
            .ok_or("missing action")?
            .strip_prefix("https://dashboard.test")
            .ok_or("different fixture origin")?;
        let body = expected["body"].as_str().ok_or("missing body classes")?;
        let form = AuthForm::new(kind, action.parse()?, "fixture-csrf")?
            .old("A \"Reader\"", "reader@example.test", true)
            .with_error("email", "Enter an <email> address");
        let data = json!({"auth": form, "layout": Layout::default().view("en")});
        let html = app
            .scope(async || view("adminlte::auth.form", data).render())
            .await
            .map_err(|error| std::io::Error::other(format!("{error:?}")))?
            .into_string();
        let actual: Vec<Value> = inputs
            .captures_iter(&html)
            .map(|capture| json!({"name":&capture[2], "type":&capture[1]}))
            .collect();
        assert_eq!(json!(actual), expected["form"]["inputs"], "{}", item["id"]);
        assert!(html.contains(&format!("<body class=\"{body}\">")), "{html}");
        assert!(
            html.contains(&format!("method=\"post\" action=\"{action}\"")),
            "{html}"
        );
        assert!(html.contains("name=\"_token\" value=\"fixture-csrf\""), "{html}");
        assert!(!html.contains("<email>"), "{html}");
        if matches!(
            item["id"].as_str(),
            Some("login" | "registration" | "request-reset" | "reset-password")
        ) {
            assert!(html.contains("Enter an &lt;email&gt; address"), "{html}");
        }
    }
    Ok(())
}

#[test]
fn reset_kind_debug_redacts_credentials() {
    let kind = AuthKind::ResetPassword {
        token: "fixture-reset-token".into(),
    };
    let debug = format!("{kind:?}");
    assert!(debug.contains("<redacted>"));
    assert!(!debug.contains("fixture-reset-token"));
}
