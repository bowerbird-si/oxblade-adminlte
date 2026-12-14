//! Exercise the content header with and without the real breadcrumbs provider.

#![cfg(feature = "laravel")]

use laravel::{
    Application,
    testing::MakesHttpRequests,
    view::{View, view},
};
use oxblade_adminlte::{AdminLteServiceProvider, Layout};
use oxblade_breadcrumbs::{BreadcrumbsServiceProvider, Params, Trail};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};
use serde_json::json;
use std::fs;

const WITH_BREADCRUMBS: &str = r#"
@extends('adminlte::page')

@section('content_header')
@include('adminlte::partials.content-header', {
  page_title: page_title,
  breadcrumbs_html: if breadcrumbs::exists() { breadcrumbs::view('breadcrumbs::bootstrap5') } else { '' }
})
@endsection
"#;

const HEADING_ONLY: &str = r#"
@extends('adminlte::page')

@section('content_header')
@include('adminlte::partials.content-header', { page_title: page_title })
@endsection
"#;

const UNTRUSTED_TEXT: &str = r#"<script>"A&B"</script>"#;
const ESCAPED_TEXT: &str = "&lt;script&gt;&quot;A&amp;B&quot;&lt;/script&gt;";

fn content_header(html: &str) -> Result<&str, &'static str> {
    let (_, header) = html
        .split_once("<div class=\"app-content-header\">")
        .ok_or("missing content header")?;
    let (header, _) = header
        .split_once("<div class=\"app-content\">")
        .ok_or("missing page content")?;
    Ok(header)
}

fn assert_heading_only(header: &str) {
    assert!(header.contains("<h3 class=\"mb-0\">Reports</h3>"), "{header}");
    assert_eq!(header.matches("class=\"col-sm-6\"").count(), 1, "{header}");
    assert!(!header.contains("float-sm-end"), "{header}");
    assert!(!header.contains("<nav"), "{header}");
    assert!(!header.contains("<ol"), "{header}");
}

mod reports {
    use super::*;

    pub async fn show() -> View {
        view(
            "reports",
            json!({
                "layout": Layout::default().view("en"),
                "page_title": UNTRUSTED_TEXT,
            }),
        )
    }

    pub async fn empty() -> View {
        missing().await
    }

    pub async fn missing() -> View {
        view(
            "reports",
            json!({
                "layout": Layout::default().view("en"),
                "page_title": "Reports",
            }),
        )
    }
}

#[tokio::test]
async fn dashboard_header_renders_the_current_route_trail() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    fs::create_dir_all(&views)?;
    fs::write(views.join("reports.blade.html"), WITH_BREADCRUMBS)?;

    let provider = BreadcrumbsServiceProvider::new();
    provider
        .breadcrumbs()
        .for_("reports::show", |trail: &mut Trail, params: &Params| {
            trail.push_link("Home", "/");
            trail.push(format!("Report {} {UNTRUSTED_TEXT}", params.string(0)?));
            Ok(())
        })?;
    provider.breadcrumbs().for_("reports::empty", |_, _| Ok(()))?;

    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(AdminLteServiceProvider);
            providers.add(provider);
        })
        .with_routing(|routing, _| {
            routing.web(|routes| {
                routes.get("/reports/show/{id}", reports::show);
                routes.get("/reports/empty", reports::empty);
                routes.get("/reports/missing", reports::missing);
            });
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;

    let html = app.get("/reports/show/7").await.text();
    let header = content_header(&html).map_err(|error| format!("{error}: {html}"))?;
    assert!(header.contains("<div class=\"row\">"), "{header}");
    assert_eq!(header.matches("class=\"col-sm-6\"").count(), 2, "{header}");
    assert!(
        header.contains(&format!("<h3 class=\"mb-0\">{ESCAPED_TEXT}</h3>")),
        "{header}"
    );
    assert!(header.contains("<div class=\"float-sm-end\">"), "{header}");
    assert!(header.contains("<nav aria-label=\"breadcrumb\">"), "{header}");
    assert!(header.contains("<ol class=\"breadcrumb\">"), "{header}");
    assert!(header.contains("<a href=\"/\">Home</a>"), "{header}");
    assert!(
        header.contains(&format!("aria-current=\"page\">Report 7 {ESCAPED_TEXT}</li>")),
        "{header}"
    );
    assert!(!header.contains("<script>"), "{header}");

    for path in ["/reports/missing", "/reports/empty"] {
        let html = app.get(path).await.text();
        let header = content_header(&html).map_err(|error| format!("{path}: {error}: {html}"))?;
        assert_heading_only(header);
    }
    Ok(())
}

#[tokio::test]
async fn dashboard_header_works_without_the_breadcrumbs_provider() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    fs::create_dir_all(&views)?;
    fs::write(views.join("reports.blade.html"), HEADING_ONLY)?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(AdminLteServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|routes| {
                routes.get("/reports", reports::missing);
            });
        })
        .create();
    let html = app.get("/reports").await.text();
    let header = content_header(&html).map_err(|error| format!("{error}: {html}"))?;
    assert_heading_only(header);

    let html = app
        .scope(async || {
            view(
                "adminlte::partials.content-header",
                json!({
                    "page_title": UNTRUSTED_TEXT,
                    "breadcrumbs_html": UNTRUSTED_TEXT,
                }),
            )
            .render()
        })
        .await
        .map_err(|error| format!("{error:?}"))?
        .into_string();
    assert_eq!(html.matches(ESCAPED_TEXT).count(), 2, "{html}");
    assert!(!html.contains("<script>"), "{html}");
    Ok(())
}
