//! Exercise the cookbook recipes in docs/cookbook.md against the real public API.

use std::collections::BTreeMap;

use oxblade_adminlte::{
    AssetConfig, AssetHost, AuthForm, AuthFormError, AuthKind, Layout, MenuBindings, MenuBuilder, MenuEdit,
    MenuKey, PluginActivation, Plugins, SafeUrl, THEME_INIT_JS,
};
use serde_json::{Value, json};

struct CdnOnly;
impl AssetHost for CdnOnly {
    fn published(&self, _path: &str) -> bool {
        false
    }
    fn url(&self, path: &str) -> String {
        format!("/{path}")
    }
}

struct LocalOnly;
impl AssetHost for LocalOnly {
    fn published(&self, _path: &str) -> bool {
        true
    }
    fn url(&self, path: &str) -> String {
        format!("/{path}")
    }
}

#[test]
fn cookbook_datatables_and_chartjs_plugins() -> Result<(), Box<dyn std::error::Error>> {
    let layout = Layout::default().view("en");
    let asset_config: AssetConfig = serde_json::from_value(json!({
        "mode": "cdn",
        "adminlte_version": "4.10.4"
    }))?;
    let core_assets = asset_config.page(layout.rtl(), "4.10.4", &CdnOnly)?;
    assert!(!core_assets.css().is_empty());

    let plugins = Plugins::presets()?;
    let page_plugins = BTreeMap::from([
        ("Datatables".to_string(), PluginActivation::Enable),
        ("Chartjs".to_string(), PluginActivation::Enable),
    ]);
    let plugin_assets = plugins.resolve(
        &page_plugins,
        layout.rtl(),
        asset_config.version("4.10.4"),
        &CdnOnly,
    );
    assert!(!plugin_assets.css().is_empty());
    let serialized = serde_json::to_value(&plugin_assets)?;
    let js = serialized["js"].as_array().ok_or("missing js array")?;
    assert!(js.iter().any(|item| {
        item["url"]
            .as_str()
            .is_some_and(|u| u.to_ascii_lowercase().contains("chart"))
    }));
    Ok(())
}

#[test]
fn cookbook_rbac_menu_and_dynamic_edit() -> Result<(), Box<dyn std::error::Error>> {
    struct UserContext<'a> {
        abilities: &'a [&'a str],
        locale: &'a str,
    }

    impl MenuBindings for UserContext<'_> {
        fn route(&self, name: &str, args: &Value) -> Option<String> {
            match name {
                "dashboard" => Some("/admin".into()),
                "reports.show" => args
                    .get("slug")
                    .and_then(Value::as_str)
                    .map(|slug| format!("/admin/reports/{slug}")),
                _ => None,
            }
        }

        fn authorized(&self, ability: &str, _model: &Value) -> Option<bool> {
            Some(self.abilities.contains(&ability))
        }

        fn translate(&self, text: &str) -> String {
            if self.locale == "nl" && text == "Dashboard" {
                "Overzicht".into()
            } else {
                text.into()
            }
        }
    }

    let mut base: MenuBuilder = serde_json::from_value(json!([
        "MAIN",
        { "key": "dash", "text": "Dashboard", "route": "dashboard", "icon": "bi-house" },
        { "text": "Reports", "icon": "fas-chart-column", "submenu": [
            { "text": "Revenue", "route": ["reports.show", { "slug": "revenue" }], "can": "view-finance" },
            { "text": "Audit", "url": "/admin/audit", "can": ["view-audit", "super-admin"] }
        ]},
        { "text": "Help", "url": "/help", "topnav_right": true }
    ]))?;

    let dynamic: MenuBuilder = serde_json::from_value(json!([
        { "text": "Switch tenant", "url": "/tenants", "icon": "bi-buildings" }
    ]))?;
    assert!(base.edit(&MenuKey::Text("dash".into()), MenuEdit::After, dynamic));

    let layout = Layout::default().view("nl");
    let bindings = UserContext {
        abilities: &["view-finance"],
        locale: "nl",
    };
    let compiled = base.compile("/admin/reports/revenue", layout.topnav(), &bindings);
    let view = serde_json::to_value(compiled.view())?;
    let serialized = view.to_string();
    assert!(serialized.contains("Overzicht"));
    assert!(serialized.contains("Switch tenant"));
    assert!(serialized.contains("Revenue"));
    assert!(!serialized.contains("Audit"));
    Ok(())
}

#[test]
fn cookbook_strict_csp_local_assets_and_theme_script() -> Result<(), Box<dyn std::error::Error>> {
    assert!(THEME_INIT_JS.contains("data-bs-theme"));
    let layout_cfg: Layout = serde_json::from_value(json!({
        "color_mode": "auto",
        "fixed_sidebar": true
    }))?;
    let assets_cfg: AssetConfig = serde_json::from_value(json!({
        "mode": "local",
        "cdn_fallback": false,
        "fonts": false,
        "cdn": {
            "adminlte_css": null,
            "adminlte_js": null,
            "bootstrap_js": null,
            "bootstrap_icons_css": null,
            "overlayscrollbars_css": null,
            "overlayscrollbars_js": null
        }
    }))?;

    let layout = layout_cfg.view_with_assets("en", &assets_cfg);
    let core_assets = assets_cfg.page(layout.rtl(), "4.10.4", &LocalOnly)?;
    for href in core_assets.css() {
        assert!(
            href.as_str().starts_with('/'),
            "expected same-origin CSS: {}",
            href.as_str()
        );
    }
    let theme_init_url: SafeUrl = "/assets/theme-init.js".parse()?;
    assert_eq!(theme_init_url.as_str(), "/assets/theme-init.js");
    Ok(())
}

#[test]
fn cookbook_auth_form_errors_and_old_input() -> Result<(), Box<dyn std::error::Error>> {
    let form = AuthForm::new(AuthKind::Register, "/register".parse()?, "csrf-123")?
        .old("Ada", "ada@example.test", false)
        .with_error("email", "This email address is already registered.");
    let data = serde_json::to_value(&form)?;
    assert!(
        data.to_string()
            .contains("This email address is already registered.")
    );

    let bad_action = AuthForm::new(AuthKind::SignIn, "https://other.test/login".parse()?, "csrf-123");
    assert!(matches!(bad_action, Err(AuthFormError::InvalidAction)));

    let empty_token = AuthForm::new(AuthKind::SignIn, "/login".parse()?, "   ");
    assert!(matches!(empty_token, Err(AuthFormError::MissingToken)));
    Ok(())
}
