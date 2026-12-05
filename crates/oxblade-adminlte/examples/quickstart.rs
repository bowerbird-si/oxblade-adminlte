//! Render an embedded AdminLTE page using the application's Blade provider.

#[cfg(feature = "laravel")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use laravel::{Application, view::view};
    use oxblade_adminlte::{AdminLteServiceProvider, Layout, SafeUrl};
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};
    use serde_json::json;

    let root = tempfile::tempdir()?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(AdminLteServiceProvider);
        })
        .create();
    let stylesheet: SafeUrl = "/assets/adminlte.css".parse()?;
    let script: SafeUrl = "/assets/adminlte.js".parse()?;
    let html = app
        .scope(async || {
            view(
                "adminlte::page",
                json!({
                    "layout": Layout::default().view("en"),
                    "brand": "Dashboard",
                    "stylesheet_url": stylesheet,
                    "script_url": script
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
