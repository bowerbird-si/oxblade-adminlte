//! Compare plugin activation and core asset selection with the pinned PHP package.

use oxblade_adminlte::{AssetConfig, AssetHost, PluginActivation, Plugins};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

struct Host {
    published: bool,
}

impl AssetHost for Host {
    fn published(&self, path: &str) -> bool {
        self.published && path == "vendor/adminlte/dist/css/adminlte.min.css"
    }

    fn url(&self, path: &str) -> String {
        format!("https://dashboard.test/{path}")
    }
}

fn php_attribute(tag: &str, attr: &str) -> Option<String> {
    let (_, value) = tag.split_once(&format!("{attr}=\""))?;
    let (value, _) = value.split_once('"')?;
    if value.starts_with("//") {
        return Some(format!("https:{value}"));
    }
    Some(value.to_owned())
}

fn config_from_php(config: &Map<String, Value>) -> Value {
    let mut map = Map::new();
    for (name, value) in config {
        if let Some((group, key)) = name.split_once('.') {
            let item = map.entry(group).or_insert_with(|| Value::Object(Map::new()));
            if let Some(options) = item.as_object_mut() {
                options.insert(key.into(), value.clone());
            }
        } else {
            map.insert(name.clone(), value.clone());
        }
    }
    Value::Object(map)
}

#[test]
fn asset_and_plugin_resolution_matches_php() -> Result<(), Box<dyn std::error::Error>> {
    let input: Value = serde_json::from_str(include_str!("../../../conformance/cases/plugins.json"))?;
    let fixture: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/plugins.json"))?;
    let inputs = input["cases"].as_array().ok_or("missing inputs")?;
    let expected = fixture["cases"].as_array().ok_or("missing outputs")?;
    assert_eq!(inputs.len(), expected.len());
    for (input, expected) in inputs.iter().zip(expected) {
        let id = input["id"].as_str().ok_or("missing id")?;
        assert_eq!(input["id"], expected["id"]);
        let rtl = input["rtl"].as_bool().unwrap_or_default();
        let host = Host {
            published: input["local_available"].as_bool().unwrap_or_default(),
        };
        match input["fn"].as_str() {
            Some("assets") => {
                let config: AssetConfig = serde_json::from_value(config_from_php(
                    input["config"].as_object().ok_or("missing config")?,
                ))?;
                assert_eq!(
                    json!({"version":config.version("4.10.4"),"css":config.resolve("adminlte_css", rtl, "4.10.4", &host)?}),
                    expected["out"],
                    "{id}",
                );
            }
            Some("plugins") => {
                let plugins: Plugins = serde_json::from_value(json!({
                    "first": {
                        "name":"aliased",
                        "active": input["active"],
                        "files":[
                            {"type":"js","asset":true,"location":"plugins/local.js","defer":true},
                            {"type":"css","location":"//assets.test/base-{version}.css","rtl":"//assets.test/rtl-{version}.css"},
                            {"type":"js","location":"https://assets.test/second.js"},
                            {"type":"unsupported","location":"https://assets.test/unsupported"},
                            {"type":"css"}
                        ]
                    },
                    "last": {"active":true,"files":[{"type":"css","location":"https://assets.test/last.css"}]}
                }))?;
                let mut overrides = BTreeMap::new();
                for (key, value) in input["sections"].as_object().ok_or("missing sections")? {
                    let enable = value.as_str().is_some_and(|text| !text.is_empty() && text != "0");
                    overrides.insert(
                        key.clone(),
                        if enable {
                            PluginActivation::Enable
                        } else {
                            PluginActivation::Disable
                        },
                    );
                }
                let actual = serde_json::to_value(plugins.resolve(&overrides, rtl, "4.10", &host))?;
                let php = &expected["out"];
                let css: Vec<_> = php["css"]
                    .as_array()
                    .ok_or("missing css")?
                    .iter()
                    .filter_map(|tag| php_attribute(tag.as_str()?, "href"))
                    .collect();
                let scripts: Vec<_> = php["js"]
                    .as_array()
                    .ok_or("missing js")?
                    .iter()
                    .filter_map(|tag| {
                        let tag = tag.as_str()?;
                        Some(json!({"url":php_attribute(tag, "src")?, "defer":tag.contains(" defer")}))
                    })
                    .collect();
                assert_eq!(actual, json!({"css":css,"js":scripts}), "{id}");
            }
            _ => return Err(format!("unknown fixture in {id}").into()),
        }
    }
    Ok(())
}

#[cfg(feature = "laravel")]
#[tokio::test]
async fn dashboard_renders_styles_before_scripts_and_honors_defer() -> Result<(), Box<dyn std::error::Error>>
{
    use laravel::{Application, view::view};
    use oxblade_adminlte::{AdminLteServiceProvider, Layout};
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};
    let plugins: Plugins = serde_json::from_value(json!({
        "probe": {"active":true,"files":[
            {"type":"js","location":"https://assets.test/first.js","defer":true},
            {"type":"css","location":"//assets.test/probe.css"},
            {"type":"js","location":"https://assets.test/second.js"}
        ]}
    }))?;
    let host = Host { published: false };
    let assets = plugins.resolve(&BTreeMap::new(), false, "4.10", &host);
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(AdminLteServiceProvider);
        })
        .create();
    let data = json!({"layout":Layout::default().view("en"),"plugin_assets":assets});
    let html = app
        .scope(async || view("adminlte::page", data).render())
        .await
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?
        .into_string();
    let css = html.find("https://assets.test/probe.css").ok_or("missing CSS")?;
    let end_head = html.find("</head>").ok_or("missing head")?;
    let js = html
        .find("\"https://assets.test/first.js\"  defer")
        .ok_or("missing deferred JS")?;
    let second = html
        .find("https://assets.test/second.js")
        .ok_or("missing second JS")?;
    assert!(css < end_head && end_head < js && js < second, "{html}");
    Ok(())
}

#[test]
fn runtime_presets_are_opt_in_and_keep_the_pinned_references() -> Result<(), Box<dyn std::error::Error>> {
    let host = Host { published: false };
    let presets = Plugins::presets()?;
    assert_eq!(
        serde_json::to_value(presets.resolve(&BTreeMap::new(), false, "4.10", &host))?,
        json!({"css":[],"js":[]})
    );
    for name in [
        "Datatables",
        "DatatablesButtons",
        "Select2",
        "TomSelect",
        "Tabulator",
        "Flatpickr",
        "Quill",
        "NoUiSlider",
        "Chartjs",
        "Sweetalert2",
        "Pace",
    ] {
        let enabled = BTreeMap::from([(name.to_owned(), PluginActivation::Enable)]);
        let snapshot = serde_json::to_value(presets.resolve(&enabled, false, "4.10", &host))?;
        let css = snapshot["css"].as_array().ok_or("missing CSS pass")?;
        let js = snapshot["js"].as_array().ok_or("missing JS pass")?;
        assert!(!css.is_empty() || !js.is_empty(), "{name}");
    }
    Ok(())
}

#[test]
fn rejects_plain_http_and_validates_final_asset_urls() -> Result<(), serde_json::Error> {
    struct InsecureHost;
    impl AssetHost for InsecureHost {
        fn published(&self, _: &str) -> bool {
            true
        }
        fn url(&self, _: &str) -> String {
            "http://example.test/local.css".into()
        }
    }
    let unresolved = AssetConfig::default().resolve("adminlte_css", false, "4.10.4", &InsecureHost)?;
    assert!(unresolved.is_none());
    let config: AssetConfig = serde_json::from_value(json!({
        "mode": "cdn", "adminlte_version": "invalid version",
        "local": {"adminlte_css": null}
    }))?;
    assert!(
        config
            .resolve("adminlte_css", false, "4.10.4", &InsecureHost)?
            .is_none()
    );
    let plugins: Plugins = serde_json::from_value(json!({
        "demo":{"active":true,"files":[{"type":"css","location":"http://example.test/asset.css"}]}
    }))?;
    assert!(
        plugins
            .resolve(&BTreeMap::new(), false, "4.10", &InsecureHost)
            .css()
            .is_empty()
    );
    Ok(())
}

#[test]
fn base_assets_match_php_order_and_load_core_scripts_before_inline_code() -> Result<(), serde_json::Error> {
    let host = Host { published: false };
    let config = AssetConfig::default();
    let snapshot = serde_json::to_value(config.page(false, "4.10.4", &host)?)?;
    assert_eq!(
        snapshot["css"],
        json!([
            "https://cdn.jsdelivr.net/npm/@fontsource/source-sans-3@5.3.1/index.css",
            "https://cdn.jsdelivr.net/npm/overlayscrollbars@2.17.1/styles/overlayscrollbars.min.css",
            "https://cdn.jsdelivr.net/npm/bootstrap-icons@1.13.2/font/bootstrap-icons.min.css",
            "https://cdn.jsdelivr.net/npm/admin-lte@4.10/dist/css/adminlte.min.css"
        ])
    );
    assert_eq!(
        snapshot["js"],
        json!([
            {"url":"https://cdn.jsdelivr.net/npm/overlayscrollbars@2.17.1/browser/overlayscrollbars.browser.es6.min.js","defer":false},
            {"url":"https://cdn.jsdelivr.net/npm/bootstrap@5.3.9/dist/js/bootstrap.bundle.min.js","defer":false},
            {"url":"https://cdn.jsdelivr.net/npm/admin-lte@4.10/dist/js/adminlte.min.js","defer":false}
        ])
    );
    let local: AssetConfig = serde_json::from_value(json!({"fonts":false}))?;
    assert_eq!(local.page(false, "4.10.4", &host)?.css().len(), 3);
    Ok(())
}
