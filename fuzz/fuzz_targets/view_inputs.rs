#![no_main]

use libfuzzer_sys::fuzz_target;
use oxblade_adminlte::{AuthForm, AuthKind, MenuBindings, MenuBuilder, SafeUrl};
use serde_json::json;

struct Guest;
impl MenuBindings for Guest {}

fuzz_target!(|input: &str| {
    if input.len() > 1024 {
        return;
    }
    if let Ok(url) = input.parse::<SafeUrl>() {
        assert_eq!(url.as_str(), input);
        let auth = AuthForm::new(AuthKind::SignIn, url, "fixture-token");
        assert_eq!(auth.is_ok(), input.starts_with('/') && !input.contains('#'));
    }
    let menu: MenuBuilder = serde_json::from_value(json!([
        {"text":"Public","url":"/"},
        {"text":"Restricted","url":input,"can":"account","active":input},
        {"text":"Pattern","url":"/reports","active":input}
    ]))
    .unwrap();
    let compiled = menu.compile("https://dashboard.test/reports", false, &Guest);
    assert_eq!(compiled.items().len(), 2);
    assert!(compiled.items().iter().all(|item| item.text() != "Restricted"));
});
