//! Verify typed layout output against the pinned PHP oracle.

use oxblade_adminlte::{AssetConfig, Layout};
use serde_json::json;

#[test]
fn body_class_order_and_topnav_sidebar_suppression() -> Result<(), serde_json::Error> {
    let layout: Layout = serde_json::from_value(json!({
        "topnav": true,
        "fixed_navbar": true,
        "fixed_footer": true,
        "compact": true,
        "sidebar_collapse": true
    }))?;
    assert_eq!(
        layout.view("en").body_classes(),
        "fixed-header fixed-footer compact-mode bg-body-tertiary"
    );
    let layout: Layout = serde_json::from_value(json!({
        "sidebar_expand":"xl","sidebar_collapse":true,"sidebar_mini":false,
        "sidebar_nav_compact":true,"sidebar_nav_indent":true,
        "sidebar_without_hover":true,"body_class":"layout-fixed"
    }))?;
    assert_eq!(
        layout.view("en").body_classes(),
        "layout-fixed sidebar-expand-xl sidebar-collapse nav-compact nav-indent sidebar-without-hover"
    );
    Ok(())
}

#[test]
fn layout_tokens_match_the_pinned_php_oracle() -> Result<(), Box<dyn std::error::Error>> {
    use serde_json::{Map, Value};

    let input: Value = serde_json::from_str(include_str!("../../../conformance/cases/layout.json"))?;
    let fixture_path = std::env::var_os("OXBLADE_ADMINLTE_LAYOUT_FIXTURE").map_or_else(
        || std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/layout.json"),
        std::path::PathBuf::from,
    );
    let fixture: Value = serde_json::from_slice(&std::fs::read(fixture_path)?)?;
    let inputs = input["cases"].as_array().ok_or("missing input cases")?;
    let outputs = fixture["cases"].as_array().ok_or("missing fixture cases")?;
    assert_eq!(inputs.len(), outputs.len());

    for (input, output) in inputs.iter().zip(outputs) {
        assert_eq!(input["id"], output["id"]);
        let id = input["id"].as_str().ok_or("case has no id")?;
        let locale = input["locale"].as_str().ok_or("case has no locale")?;
        let config = input["config"].as_object().ok_or("case has no config")?;
        let settings: Map<String, Value> = config
            .iter()
            .filter(|(key, _)| !key.starts_with("assets."))
            .map(|(key, value)| {
                let setting = match key.as_str() {
                    "layout_topnav" => "topnav",
                    "layout_fixed_navbar" => "fixed_navbar",
                    "layout_fixed_footer" => "fixed_footer",
                    "layout_fixed_sidebar" => "fixed_sidebar",
                    "layout_compact" => "compact",
                    "classes_topnav_container" => "topnav_container",
                    "classes_wrapper" => "wrapper_class",
                    "classes_content_wrapper" => "content_class",
                    "classes_body" => "body_class",
                    "rtl.enabled" => "rtl",
                    "color_mode.default" => "color_mode",
                    "sidebar_nav_pills" => "sidebar_pills",
                    other => other,
                };
                (setting.to_owned(), value.clone())
            })
            .collect();
        let layout: Layout = serde_json::from_value(settings.into())?;
        let mut asset_config = Map::new();
        let mut palette = Map::new();
        for (key, value) in config {
            if let Some(key) = key.strip_prefix("assets.palette.") {
                palette.insert(key.into(), value.clone());
            } else if let Some(key) = key.strip_prefix("assets.") {
                asset_config.insert(key.into(), value.clone());
            }
        }
        asset_config.insert("palette".into(), Value::Object(palette));
        let assets: AssetConfig = serde_json::from_value(asset_config.into())?;
        let view = serde_json::to_value(layout.view_with_assets(locale, &assets))?;
        let expected = &output["out"];
        for key in [
            "body_classes",
            "wrapper_classes",
            "content_classes",
            "sidebar_nav_classes",
        ] {
            assert_eq!(view[key], expected[key], "{id}/{key}");
        }
        let mut attributes = Vec::new();
        if view["rtl"].as_bool() == Some(true) {
            attributes.push("dir=\"rtl\"".to_owned());
        }
        if let Some(theme) = view["theme"].as_str() {
            attributes.push(format!("data-bs-theme=\"{theme}\""));
        }
        for (field, attribute) in [
            ("palette_primary", "data-lte-primary"),
            ("palette_contrast", "data-lte-contrast"),
            ("print", "data-lte-print"),
        ] {
            if let Some(value) = view[field].as_str() {
                attributes.push(format!("{attribute}=\"{value}\""));
            }
        }
        assert_eq!(attributes.join(" "), expected["html_attributes"], "{id}");
        assert_eq!(
            view["topnav"].as_bool().map(|value| !value),
            expected["has_sidebar"].as_bool(),
            "{id}"
        );
        assert_eq!(view["fixed_footer"], expected["has_footer"], "{id}");
    }
    Ok(())
}

#[test]
fn sidebar_breakpoint_attributes_follow_bootstrap_widths() -> Result<(), serde_json::Error> {
    for (name, width) in [
        ("sm", Some(576)),
        ("md", Some(768)),
        ("lg", None),
        ("xl", Some(1200)),
        ("xxl", Some(1400)),
    ] {
        let layout: Layout = serde_json::from_value(json!({"sidebar_expand": name}))?;
        let view = layout.view("en");
        assert!(view.body_classes().contains(&format!("sidebar-expand-{name}")));
        assert_eq!(serde_json::to_value(view)?["sidebar_breakpoint"], json!(width));
    }
    Ok(())
}
