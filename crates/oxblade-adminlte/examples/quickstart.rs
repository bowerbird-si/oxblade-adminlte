//! Render a dashboard with real menu icons, assets and content from an application view.

#[cfg(feature = "laravel")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use laravel::{Application, view::view};
    use oxblade_adminlte::{
        AdminLteServiceProvider, AssetConfig, AssetHost, Layout, MenuBindings, MenuBuilder,
    };
    use oxblade_icons::{icon_set, laravel::IconsServiceProvider};
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};
    use serde_json::json;

    struct Demo;
    impl MenuBindings for Demo {}
    impl AssetHost for Demo {
        fn published(&self, _: &str) -> bool {
            false
        }
        fn url(&self, path: &str) -> String {
            format!("/{path}")
        }
    }

    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    std::fs::create_dir_all(&views)?;
    std::fs::write(
        views.join("overview.blade.html"),
        r#"
@extends('adminlte::page')
@section('title')
Dashboard
@endsection
@section('content_header')
<h1>Dashboard</h1>
@endsection
@section('content')
<div class="card">
  <div class="card-body">
    <h2 class="h5">Overview</h2>
    <p class="mb-0">Your dashboard is ready.</p>
  </div>
</div>
@endsection
"#,
    )?;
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
                    .set(icon_set!(oxblade_fa::solid)),
            );
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;
    let layout = Layout::default().view("en");
    let config: AssetConfig = serde_json::from_value(json!({"mode":"cdn","adminlte_version":"4.10.4"}))?;
    let core_assets = config.page(layout.rtl(), "4.10.4", &Demo)?;
    let menu: MenuBuilder = serde_json::from_value(json!([
        {"text":"Overview","url":"/","icon":"bi-house"},
        {"text":"Reports","icon":"fas-chart-column","submenu":[
            {"text":"Weekly","url":"/reports/weekly"}
        ]}
    ]))?;
    let menu = menu.compile("/", layout.topnav(), &Demo);
    let html = app
        .scope(async || {
            view(
                "overview",
                json!({
                    "layout": layout,
                    "brand": "Dashboard",
                    "core_assets": core_assets,
                    "theme_init_url": "/assets/theme-init.js",
                    "menu": menu.view()
                }),
            )
            .render()
        })
        .await
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    println!("{}", html.into_string());
    Ok(())
}

#[cfg(not(feature = "laravel"))]
fn main() {
    println!(
        "{}",
        oxblade_adminlte::Layout::default().view("en").body_classes()
    );
}
