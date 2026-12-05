//! Compare ordered menu compilation against PHP's real filters and builder.

use oxblade_adminlte::{MenuBindings, MenuBuilder, MenuEdit, MenuKey};
use serde_json::{Value, json};

struct Bindings<'a> {
    allows: &'a Value,
}

impl MenuBindings for Bindings<'_> {
    fn url(&self, value: &str) -> String {
        if value.contains(':') || value.starts_with(['#', '/']) {
            value.to_owned()
        } else {
            format!("https://dashboard.test/{value}")
        }
    }

    fn route(&self, name: &str, arguments: &Value) -> Option<String> {
        if name != "report" {
            return None;
        }
        let period = arguments["period"].as_str()?;
        Some(format!("https://dashboard.test/reports/{period}"))
    }

    fn authorized(&self, ability: &str, arguments: &Value) -> Option<bool> {
        Some(self.allows.get(ability) == Some(arguments))
    }
}

fn projection(items: &[Value], php: bool) -> Value {
    Value::Array(
        items
            .iter()
            .map(|item| {
                let children = if php { &item["submenu"] } else { &item["children"] };
                json!({
                    "key": item["key"],
                    "text": item["text"],
                    "href": item["href"],
                    "active": item["active"],
                    "class": item["class"],
                    "submenu_class": item["submenu_class"].as_str().unwrap_or_default(),
                    "children": projection(children.as_array().map(Vec::as_slice).unwrap_or_default(), php),
                })
            })
            .collect(),
    )
}

#[test]
fn menu_matches_php_oracle() -> Result<(), Box<dyn std::error::Error>> {
    let source: Value = serde_json::from_str(include_str!("../../../conformance/cases/menu.json"))?;
    let fixture: Value = serde_json::from_str(include_str!("../../../conformance/fixtures/menu.json"))?;
    let inputs = source["cases"].as_array().ok_or("missing inputs")?;
    let outputs = fixture["cases"].as_array().ok_or("missing outputs")?;
    assert_eq!(inputs.len(), outputs.len());

    for (input, output) in inputs.iter().zip(outputs) {
        let id = input["id"].as_str().ok_or("missing id")?;
        assert_eq!(input["id"], output["id"]);
        let mut builder: MenuBuilder = serde_json::from_value(input["items"].clone())?;
        if let Some(operations) = input["operations"].as_array() {
            for op in operations {
                let edit = match op[0].as_str() {
                    Some("addBefore") => MenuEdit::Before,
                    Some("addAfter") => MenuEdit::After,
                    Some("addIn") => MenuEdit::Inside,
                    Some("remove") => MenuEdit::Remove,
                    _ => return Err(format!("unknown operation in {id}").into()),
                };
                let key: MenuKey = serde_json::from_value(op[1].clone())?;
                let items = if edit == MenuEdit::Remove {
                    MenuBuilder::default()
                } else {
                    serde_json::from_value(json!([op[2]]))?
                };
                builder.edit(&key, edit, items);
            }
        }
        let menu = builder.compile(
            input["url"].as_str().ok_or("missing url")?,
            input["topnav"].as_bool().unwrap_or_default(),
            &Bindings {
                allows: &input["allows"],
            },
        );
        let actual = serde_json::to_value(menu.items())?;
        assert_eq!(
            projection(actual.as_array().ok_or("not an array")?, false),
            projection(output["out"]["items"].as_array().ok_or("missing items")?, true),
            "{id}",
        );
        for section in ["sidebar", "navbar-left", "navbar-right", "navbar-user"] {
            let keys: Result<Vec<_>, _> = menu
                .section(section)
                .map(|item| serde_json::to_value(item).map(|value| value["key"].clone()))
                .collect();
            assert_eq!(json!(keys?), output["out"]["sections"][section], "{id}/{section}");
        }
    }
    Ok(())
}

#[cfg(feature = "laravel")]
#[tokio::test]
async fn dashboard_renders_a_compiled_menu_as_escaped_markup() -> Result<(), Box<dyn std::error::Error>> {
    use laravel::{Application, view::view};
    use oxblade_adminlte::{AdminLteServiceProvider, Layout};
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};

    let builder: MenuBuilder = serde_json::from_value(json!([
        {"text":"<Reports>","submenu":[
            {"text":"Week","url":"/reports","data":{"label":"A \"quoted\" value"}}
        ]},
        {"text":"Restricted","url":"/staff","can":"view-staff"},
        {"text":"Right","url":"/right","topnav_right":true}
    ]))?;
    let menu = builder.compile(
        "https://dashboard.test/reports",
        false,
        &Bindings { allows: &Value::Null },
    );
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
    let data = json!({"layout": Layout::default().view("en"), "menu": menu.view()});
    let html = app
        .scope(async || view("adminlte::page", data).render())
        .await
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?
        .into_string();
    assert!(html.contains("&lt;Reports&gt;"), "{html}");
    assert!(html.contains("menu-open"), "{html}");
    assert!(
        html.contains("data-label=\"A &quot;quoted&quot; value\""),
        "{html}"
    );
    assert!(html.contains("href=\"/right\""), "{html}");
    assert!(!html.contains("Restricted"), "{html}");
    Ok(())
}

#[test]
fn append_preserves_order() -> Result<(), serde_json::Error> {
    let mut menu: MenuBuilder = serde_json::from_str(r#"["First"]"#)?;
    menu.add(serde_json::from_str(r#"["Second"]"#)?);
    let menu = menu.compile("/", false, &Bindings { allows: &Value::Null });
    assert_eq!(
        menu.items().iter().map(|item| item.text()).collect::<Vec<_>>(),
        ["First", "Second"]
    );
    Ok(())
}

#[test]
fn denies_nonempty_blank_ability_lists_and_checks_route_callback_urls() -> Result<(), serde_json::Error> {
    struct Routes;
    impl MenuBindings for Routes {
        fn route(&self, _: &str, _: &Value) -> Option<String> {
            Some("ftp://example.test/reports".into())
        }
    }
    let builder: MenuBuilder = serde_json::from_value(json!([
        {"text":"Route fallback","route":"reports"},
        {"text":"Empty ability","url":"/","can":""},
        {"text":"Empty ability list","url":"/","can":[]},
        {"text":"Blank abilities","url":"/","can":["","0"]}
    ]))?;
    let menu = builder.compile("/", false, &Routes);
    let visible = serde_json::to_value(menu.items())?;
    assert_eq!(menu.items().len(), 3);
    assert_eq!(visible[0]["href"], "#");
    assert!(menu.items().iter().all(|item| item.text() != "Blank abilities"));
    Ok(())
}

#[cfg(feature = "laravel")]
#[tokio::test]
async fn one_booted_app_renders_isolated_menus_and_nested_navbar_groups()
-> Result<(), Box<dyn std::error::Error>> {
    use laravel::{Application, view::view};
    use oxblade_adminlte::{AdminLteServiceProvider, Layout};
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};
    struct Access(bool);
    impl MenuBindings for Access {
        fn authorized(&self, ability: &str, _: &Value) -> Option<bool> {
            Some(ability == "staff" && self.0)
        }
    }

    let builder: MenuBuilder = serde_json::from_value(json!([
        {"text":"Reports","topnav":true,"submenu":[
            {"text":"Archive","label":"A","data":{"scope":"archive"},"submenu":[
                {"text":"Weekly","url":"/reports/weekly","label":"W","data":{"scope":"weekly"}},
                {"text":"Staff report","url":"/reports/staff","can":"staff"}
            ]}
        ]}
    ]))?;
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(AdminLteServiceProvider);
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;
    let barrier = std::sync::Barrier::new(2);
    let render = |staff| -> std::io::Result<String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(app.scope(async || {
            let menu = builder.compile("/", false, &Access(staff));
            barrier.wait();
            view(
                "adminlte::page",
                json!({"layout":Layout::default().view("en"), "menu":menu.view()}),
            )
            .render()
            .map(|html| html.into_string())
            .map_err(|error| std::io::Error::other(format!("{error:?}")))
        }))
    };
    let (staff, guest) = std::thread::scope(|scope| {
        let staff = scope.spawn(|| render(true));
        let guest = scope.spawn(|| render(false));
        (staff.join(), guest.join())
    });
    let staff = staff.map_err(|_| "staff render worker panicked")??;
    let guest = guest.map_err(|_| "guest render worker panicked")??;
    assert!(staff.contains("Staff report") && !guest.contains("Staff report"));
    for html in [staff, guest] {
        assert!(html.contains("data-bs-auto-close=\"outside\""), "{html}");
        assert!(
            html.contains("<details>") && html.contains("<summary class=\"dropdown-item "),
            "{html}"
        );
        assert!(
            html.contains("data-scope=\"archive\"") && html.contains("data-scope=\"weekly\""),
            "{html}"
        );
        assert!(
            html.contains("href=\"/reports/weekly\" class=\"dropdown-item "),
            "{html}"
        );
        assert!(html.contains("text-bg-secondary\">A</span>"), "{html}");
    }
    Ok(())
}
