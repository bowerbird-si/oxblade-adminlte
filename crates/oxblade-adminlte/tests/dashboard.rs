//! Exercise the packaged view namespace through a Laravel application.

#![cfg(feature = "laravel")]

use laravel::{foundation::Application, view::view};
use oxblade_adminlte::{AdminLteServiceProvider, Layout};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};
use serde_json::json;
use std::fs;

#[tokio::test]
async fn dashboard_uses_embedded_views_and_application_override() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    fs::create_dir_all(views.join("vendor/adminlte/partials"))?;
    fs::write(
        views.join("dashboard.blade.html"),
        r#"
@extends('adminlte::page')
@section('title')
Dashboard
@endsection
@section('content_header')
<h1>Overview</h1>
@endsection
@section('content')
  @push('css')
  <link rel="stylesheet" href="/dashboard.css">
  @endpush
  <p>{{ message }}</p>
@endsection
@section('css')
<link rel="stylesheet" href="/page.css">
@endsection
"#,
    )?;
    fs::write(
        views.join("vendor/adminlte/partials/navbar.blade.html"),
        "<nav>Application navbar</nav>",
    )?;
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
    let layout: Layout = serde_json::from_value(json!({"fixed_footer":true}))?;
    let html = app
        .scope(async || {
            view(
                "dashboard",
                json!({
                    "layout": layout.view("ar_SA"),
                    "message": "<b>Escaped</b>",
                    "csrf_token": "fixture-token",
                    "stylesheet_url": "/assets/adminlte.css",
                    "script_url": "/assets/adminlte.js"
                }),
            )
            .render()
        })
        .await
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?
        .into_string();

    assert!(html.contains("lang=\"ar-SA\" dir=\"rtl\""), "{html}");
    assert!(html.contains("<nav>Application navbar</nav>"), "{html}");
    assert!(html.contains("class=\"app-footer\""), "{html}");
    assert!(html.contains("&lt;b&gt;Escaped&lt;/b&gt;"), "{html}");
    assert!(html.contains("class=\"app-sidebar"), "{html}");
    assert!(
        html.contains("name=\"csrf-token\" content=\"fixture-token\""),
        "{html}"
    );
    let pushed = html.find("/dashboard.css").ok_or("missing CSS push")?;
    let yielded = html.find("/page.css").ok_or("missing page CSS")?;
    let head = html.find("</head>").ok_or("missing head")?;
    assert!(pushed < yielded && yielded < head, "{html}");
    Ok(())
}
