//! Test real Bootstrap and Font Awesome artwork through the dashboard.

#![cfg(feature = "laravel")]

use laravel::{Application, view::view};
use oxblade_adminlte::{AdminLteServiceProvider, Layout, MenuBindings, MenuBuilder};
use oxblade_icons::{icon_set, laravel::IconsServiceProvider};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};
use serde_json::json;

struct Guest;
impl MenuBindings for Guest {}

#[tokio::test]
async fn dashboard_icons_keep_accessibility_hooks_and_notice() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_config(|config, _| {
            config.app.debug = false;
        })
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(AdminLteServiceProvider);
            providers.add(
                IconsServiceProvider::new()
                    .set(icon_set!(oxblade_bootstrap_icons))
                    .set(icon_set!(oxblade_fa::solid))
                    .set(icon_set!(oxblade_fa::regular))
                    .set(icon_set!(oxblade_fa::brands)),
            );
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;
    let menu: MenuBuilder = serde_json::from_value(json!([
        {"text":"Home","url":"/","icon":"bi-house"},
        {"text":"Report","url":"/report","icon":"fas-house"},
        {"text":"Calendar","url":"/calendar","icon":"far-calendar","topnav":true},
        {"text":"Source","url":"/source","icon":"fab-github","topnav_right":true}
    ]))?;
    let layout = Layout::default().view("en");
    let menu = menu.compile("/", layout.topnav(), &Guest);
    let html = app
        .scope(async || {
            view(
                "adminlte::page",
                json!({
                    "layout":layout, "menu":menu.view()
                }),
            )
            .render()
        })
        .await
        .map_err(|error| error.to_string())?
        .into_string();
    assert_eq!(html.matches("<svg").count(), 4, "{html}");
    assert_eq!(
        html.matches("aria-hidden=\"true\" focusable=\"false\" class=\"nav-icon\"")
            .count(),
        4,
        "{html}"
    );
    assert_eq!(html.matches("<!--! Font Awesome Free").count(), 3, "{html}");
    Ok(())
}
