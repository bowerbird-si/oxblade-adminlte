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
  @pushonce('css', 'once-style')
  <link rel="stylesheet" href="/once.css">
  @endpushonce
  @pushonce('css', 'once-style')
  <link rel="stylesheet" href="/once.css">
  @endpushonce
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
    assert!(html.contains("<title>Dashboard"), "{html}");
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
    assert_eq!(html.matches("/once.css").count(), 1, "{html}");
    Ok(())
}

#[tokio::test]
async fn topnav_slots_targets_and_assets_share_one_layout() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    fs::create_dir_all(&views)?;
    fs::write(
        views.join("top.blade.html"),
        r#"
@extends('adminlte::page')
@section('content_top')
<div>Top slot</div>
@endsection
@section('content_bottom')
<div>Bottom slot</div>
@endsection
@section('navbar_left')
<li>Left slot</li>
@endsection
@section('navbar_right')
<li>Right slot</li>
@endsection
@section('navbar_user')
<li>User slot</li>
@endsection
@section('footer')
<p>Footer slot</p>
@endsection
@section('content')
@push('js')
<script src="/dashboard.js"></script>
@endpush
<p>Content slot</p>
@endsection
@section('js')
<script src="/page.js"></script>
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
        })
        .create();
    let layout: Layout = serde_json::from_value(json!({
        "topnav": true, "topnav_container": "container-xl", "color_mode": "dark"
    }))?;
    let view_data = json!({
        "layout": layout.view("fr"),
        "logo_url": "/images/logo.svg",
        "logo_alt": "Logo du tableau",
        "theme_init_url": "/assets/theme-init.js",
        "skip_content": "Aller au contenu",
        "skip_navigation": "Aller à la navigation"
    });
    let html = app
        .scope(async || view("top", view_data).render())
        .await
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?
        .into_string();
    assert!(
        html.contains("lang=\"fr\"") && html.contains("data-bs-theme=\"dark\""),
        "{html}"
    );
    assert!(
        html.contains("href=\"#main-content\">Aller au contenu") && html.contains("id=\"main-content\""),
        "{html}"
    );
    assert!(
        html.contains("href=\"#navigation\">Aller à la navigation") && html.contains("id=\"navigation\""),
        "{html}"
    );
    assert!(
        html.contains("src=\"/images/logo.svg\" alt=\"Logo du tableau\""),
        "{html}"
    );
    assert!(
        html.contains("<script src=\"/assets/theme-init.js\"></script>"),
        "{html}"
    );
    assert!(html.matches("class=\"container-xl\"").count() >= 3, "{html}");
    assert!(!html.contains("<aside"), "{html}");
    assert!(
        html.contains("Top slot") && html.contains("Content slot") && html.contains("Bottom slot"),
        "{html}"
    );
    assert!(
        html.contains("Left slot") && html.contains("Right slot") && html.contains("User slot"),
        "{html}"
    );
    assert!(
        html.contains("<footer class=\"app-footer\">") && html.contains("Footer slot"),
        "{html}"
    );
    let pushed = html.find("/dashboard.js").ok_or("missing JS push")?;
    let yielded = html.find("/page.js").ok_or("missing page JS")?;
    assert!(pushed < yielded, "{html}");
    Ok(())
}
