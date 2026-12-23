# Cookbook

Recipes for breadcrumb headers, DataTables and Chart.js pages, permission-aware menus, strict-CSP dark mode, auth errors, and view overrides.

## Add breadcrumbs to a dashboard header

Inside your `adminlte::page` template, include `adminlte::partials.content-header` in the
`content_header` section. Pass the heading as a plain string in `page_title`.

```blade
@extends('adminlte::page')

@section('content_header')
@include('adminlte::partials.content-header', { page_title: page_title })
@endsection
```

To add a trail, install `oxblade-breadcrumbs` 0.4 in your application and register its provider
alongside `BladeServiceProvider` and `AdminLteServiceProvider`. Define a trail named after your
handler, such as `reports::show` for `/reports/show/{id}`.

```rust
use oxblade_breadcrumbs::{BreadcrumbsServiceProvider, Params, Trail};

let provider = BreadcrumbsServiceProvider::new();
provider.breadcrumbs().for_("reports::show", |trail: &mut Trail, params: &Params| {
    trail.push_link("Home", "/");
    trail.push(format!("Report {}", params.string(0)?));
    Ok(())
})?;
// In your application's with_providers callback:
providers.add(provider);
```

The provider captures the current route for the `web` group. In your page template, use
`breadcrumbs::exists()` to check for a matching definition before rendering the Bootstrap 5 view.

```blade
@extends('adminlte::page')

@section('content_header')
@include('adminlte::partials.content-header', {
  page_title: page_title,
  breadcrumbs_html: if breadcrumbs::exists() { breadcrumbs::view('breadcrumbs::bootstrap5') } else { '' }
})
@endsection
```

The heading renders on the left. When the trail has entries, the Bootstrap 5 breadcrumb navigation
floats right at the `sm` breakpoint and above. A route without a definition or with an empty trail
renders only the heading. The `breadcrumbs_html` slot accepts the trusted HTML returned by
`breadcrumbs::view`. Plain strings passed into the slot are escaped, as are the heading and trail labels.

## Build a reporting page with DataTables and Chart.js

**Goal:** Enable the built-in `Datatables` and `Chartjs` plugin presets on a single dashboard page so other pages load no plugin files, and inject page-specific CSS and JavaScript in the right order.

**Setup:** Register `BladeServiceProvider` and `AdminLteServiceProvider`, and serve AdminLTE 4 assets locally or via CDN. Bind the AdminLTE distribution version your application uses (here `"4.10.4"`) once and pass it to the resolvers.

In your handler, resolve `core_assets` and `plugin_assets`, then pass them with your page data into `view(...)`:

```rust
use std::collections::BTreeMap;

use laravel::view::view;
use oxblade_adminlte::{AssetConfig, AssetHost, Layout, PluginActivation, Plugins};
use serde_json::json;

struct CdnOnly;
impl AssetHost for CdnOnly {
    fn published(&self, _path: &str) -> bool {
        false
    }
    fn url(&self, path: &str) -> String {
        format!("/{path}")
    }
}

let version = "4.10.4"; // AdminLTE release served by your app or CDN
let layout = Layout::default().view("en");
let asset_config: AssetConfig = serde_json::from_value(json!({
    "mode": "cdn",
    "adminlte_version": version
}))?;
let core_assets = asset_config.page(layout.rtl(), version, &CdnOnly)?;

let plugins = Plugins::presets()?;
let page_plugins = BTreeMap::from([
    ("Datatables".to_string(), PluginActivation::Enable),
    ("Chartjs".to_string(), PluginActivation::Enable),
]);
let plugin_assets = plugins.resolve(
    &page_plugins,
    layout.rtl(),
    asset_config.version(version),
    &CdnOnly,
);

let orders = vec![
    json!({ "code": "ORD-1001", "total": "149.00" }),
    json!({ "code": "ORD-1002", "total": "82.50" }),
];

let html = view(
    "reports.sales",
    json!({
        "layout": layout,
        "brand": "Acme Admin",
        "core_assets": core_assets,
        "plugin_assets": plugin_assets,
        "orders": orders,
    }),
)
.render()
.map_err(|error| std::io::Error::other(format!("{error:?}")))?;
```

In `resources/views/reports/sales.blade.html`, extend `adminlte::page`:

```blade
@extends('adminlte::page')

@section('title')
Sales Report
@endsection

@section('content_header')
<h1>Monthly sales</h1>
@endsection

@section('content')
<div class="card">
  <div class="card-body">
    <canvas id="sales-chart" height="120"></canvas>
    <table id="orders-table" class="table table-striped">
      <thead><tr><th>Order</th><th>Total</th></tr></thead>
      <tbody>
        @foreach (order in orders)
          <tr><td>{{ order.code }}</td><td>{{ order.total }}</td></tr>
        @endforeach
      </tbody>
    </table>
  </div>
</div>
@endsection

@section('js')
<script src="/js/sales-report.js"></script>
@endsection
```

**How it works and pitfalls:**

- `adminlte::master` emits stylesheets in order: core CSS -> plugin CSS -> `@stack('css')` -> `@yield('css')`. Scripts load after the body: core JS (without `defer`) -> plugin JS (keeping each file's `defer` flag) -> `@stack('js')` -> `@yield('js')`.
- Plugin activation keys match the plugin's `name` field (case-sensitive: `"Chartjs"`, `"Datatables"`, `"DatatablesButtons"`, `"Select2"`, `"TomSelect"`, `"Tabulator"`, `"Flatpickr"`, `"Quill"`, `"NoUiSlider"`, `"Sweetalert2"`, `"Pace"`).
- `Plugins::presets()` leaves every plugin off by default, so pages that omit `plugin_assets` load only core AdminLTE files.

## Build a permission-aware sidebar menu

**Goal:** Compile one shared menu definition per request with user permissions, named route generation, translated labels, active-link highlighting and request-time menu edits.

**Setup:** Parse your base `MenuBuilder` once at startup (from config JSON or TOML), clone it per request when you edit items dynamically, and pass a request-scoped `MenuBindings` implementation to `compile(...)`.

```rust
use oxblade_adminlte::{Layout, MenuBindings, MenuBuilder, MenuEdit, MenuKey};
use serde_json::{Value, json};

struct UserContext<'a> {
    abilities: &'a [&'a str],
    locale: &'a str,
}

impl MenuBindings for UserContext<'_> {
    fn route(&self, name: &str, args: &Value) -> Option<String> {
        match name {
            "dashboard" => Some("/admin".into()),
            "reports.show" => args
                .get("slug")
                .and_then(Value::as_str)
                .map(|slug| format!("/admin/reports/{slug}")),
            _ => None,
        }
    }

    fn authorized(&self, ability: &str, _model: &Value) -> Option<bool> {
        Some(self.abilities.contains(&ability))
    }

    fn translate(&self, text: &str) -> String {
        if self.locale == "nl" && text == "Dashboard" {
            "Overzicht".into()
        } else {
            text.into()
        }
    }
}

// Parse once at startup:
let base: MenuBuilder = serde_json::from_value(json!([
    "MAIN",
    { "key": "dash", "text": "Dashboard", "route": "dashboard", "icon": "bi-house" },
    { "text": "Reports", "icon": "fas-chart-column", "submenu": [
        { "text": "Revenue", "route": ["reports.show", { "slug": "revenue" }], "can": "view-finance" },
        { "text": "Audit", "url": "/admin/audit", "can": ["view-audit", "super-admin"] }
    ]},
    { "text": "Help", "url": "/help", "topnav_right": true }
]))?;

// Clone per request before adding request-specific entries (equivalent to PHP's BuildingMenu):
let mut menu = base.clone();
let dynamic: MenuBuilder = serde_json::from_value(json!([
    { "text": "Switch account", "url": "/accounts", "icon": "bi-buildings" }
]))?;
menu.edit(&MenuKey::Text("dash".into()), MenuEdit::After, dynamic);

let layout = Layout::default().view("nl");
let bindings = UserContext {
    abilities: &["view-finance"],
    locale: "nl",
};
let compiled = menu.compile("/admin/reports/revenue", layout.topnav(), &bindings);
let menu_for_view = compiled.view();
```

**How it works and pitfalls:**

- A `can` list acts as logical OR until a binding fails: `Some(true)` grants immediately, `Some(false)` tries the next ability, and `None` denies immediately (fail-closed).
- If every child of a submenu is hidden by permissions, the parent `"Reports"` entry disappears automatically instead of leaving an empty group.
- Active state propagates upward: visiting `/admin/reports/revenue` marks `"Revenue"` active and marks `"Reports"` active and open.
- **Never treat menu visibility as access control.** Enforce the same abilities on your HTTP routes.

## Serve dark mode without a flash of the wrong theme under a strict CSP

**Goal:** Support `light`, `dark` or `auto` (system preference) color modes without flashing the wrong theme on page load and without `'unsafe-inline'` in your CSP `script-src`.

**Setup:** Configure `color_mode` in `Layout`, expose `oxblade_adminlte::THEME_INIT_JS` at a same-origin route, and serve local assets with CDN entries disabled.

```rust
use laravel::{Application, http::Response};
use oxblade_adminlte::{AssetConfig, AssetHost, Layout, SafeUrl, THEME_INIT_JS};
use serde_json::json;

// 1. Serve THEME_INIT_JS as an external same-origin script:
async fn theme_init_js() -> Response {
    Response::ok(THEME_INIT_JS)
        .header("content-type", "application/javascript; charset=utf-8")
        .header("cache-control", "public, max-age=3600")
}

// Mount the route in your application setup:
// Application::configure().with_routing(|routing, _| {
//     routing.web(|routes| {
//         routes.get("/assets/theme-init.js", theme_init_js);
//     });
// })

// 2. Configure local-only assets with CDN entries nulled so nothing loads off-origin:
struct LocalOnly;
impl AssetHost for LocalOnly {
    fn published(&self, _path: &str) -> bool {
        true
    }
    fn url(&self, path: &str) -> String {
        format!("/{path}")
    }
}

let layout_cfg: Layout = serde_json::from_value(json!({
    "color_mode": "auto",
    "fixed_sidebar": true
}))?;
let assets_cfg: AssetConfig = serde_json::from_value(json!({
    "mode": "local",
    "cdn_fallback": false,
    "fonts": false,
    "cdn": {
        "adminlte_css": null,
        "adminlte_js": null,
        "bootstrap_js": null,
        "bootstrap_icons_css": null,
        "overlayscrollbars_css": null,
        "overlayscrollbars_js": null
    }
}))?;

let layout = layout_cfg.view_with_assets("en", &assets_cfg);
let core_assets = assets_cfg.page(layout.rtl(), "4.10.4", &LocalOnly)?;
let theme_init_url: SafeUrl = "/assets/theme-init.js".parse()?;
```

Pass `"theme_init_url": theme_init_url` and `"core_assets": core_assets` to `adminlte::page`. Because `THEME_INIT_JS` loads from an external same-origin file and uses no `eval` or inline event handlers, a CSP such as `default-src 'self'; script-src 'self'; style-src 'self'` works without `'unsafe-inline'` scripts.

**How it works and pitfalls:**

- Setting `cdn_fallback: false` alone does **not** disable CDN fallback when a local location entry is missing or `null`. Null the unwanted `cdn` entries too and verify every local file is published on your `AssetHost`.
- `THEME_INIT_JS` intentionally stores nothing in `localStorage` or cookies and calls no server endpoint.

## Render authentication forms with validation errors and refilled input

**Goal:** Render sign-in, registration or password-reset cards with `adminlte::auth.form`, preserving safe user input on failure while never refilling passwords.

**Setup:** Build an `AuthForm` and pass it under `"auth"` alongside your `layout` and stylesheet.

```rust
use oxblade_adminlte::{AuthForm, AuthFormError, AuthKind, Layout, SafeUrl};

fn build_register_form(
    csrf_token: &str,
    old_name: &str,
    old_email: &str,
    email_error: Option<&str>,
) -> Result<AuthForm, AuthFormError> {
    let mut form = AuthForm::new(
        AuthKind::Register,
        "/register".parse().expect("valid path"),
        csrf_token,
    )?
    .old(old_name, old_email, false);

    if let Some(message) = email_error {
        form = form.with_error("email", message);
    }
    Ok(form)
}
```

Pass the form with a resolved `LayoutView` and `SafeUrl` stylesheet into `view("adminlte::auth.form", ...)`:

```rust
let layout = Layout::default().view("en");
let stylesheet: SafeUrl = "/vendor/adminlte/dist/css/adminlte.min.css".parse()?;

let data = serde_json::json!({
    "layout": layout,
    "auth": form,
    "brand": "Acme Portal",
    "stylesheet_url": stylesheet,
});
```

**How it works and pitfalls:**

- `AuthForm::new` rejects non-rooted or off-origin actions (`https://other.test/login` or `/login#frag` return `AuthFormError::InvalidAction`) and blank or whitespace-only CSRF or password-reset tokens (`AuthFormError::MissingToken`).
- `old(...)` refills only `name`, `email`, and `remember` — password and password-confirmation fields are never refilled.
- `with_error(field, msg)` attaches escaped text plus `aria-invalid` and `aria-describedby` to visible fields. Unknown or hidden fields (such as `_token`) are ignored silently.

## Override an embedded AdminLTE partial

**Goal:** Customize the navbar, sidebar or footer markup without copying every template out of `oxblade-adminlte`.

**Setup:** Register `AdminLteServiceProvider` after `BladeServiceProvider`. `oxblade-laravel` checks your application's `resources/views/vendor/adminlte/` directory before falling back to the embedded crate views.

Start from the shipped partial in [`crates/oxblade-adminlte/resources/views/partials/navbar.blade.html`](../crates/oxblade-adminlte/resources/views/partials/navbar.blade.html) so you keep the sidebar toggle button and navbar menu slots, then place your edited copy at `resources/views/vendor/adminlte/partials/navbar.blade.html`:

```blade
<nav class="app-header navbar navbar-expand bg-body" aria-label="{{ navbar_label ?? 'Primary navigation' }}">
  <div class="container-fluid">
    <ul class="navbar-nav">
      <li class="nav-item">
        <a class="nav-link" data-lte-toggle="sidebar" href="#" role="button" aria-label="{{ toggle_sidebar ?? 'Toggle navigation' }}">
          <span class="navbar-toggler-icon"></span>
        </a>
      </li>
      @yield('navbar_left')
    </ul>
    <ul class="navbar-nav ms-auto">
      @yield('navbar_right')
    </ul>
  </div>
</nav>
```

Any page extending `adminlte::page` now renders your custom navbar while keeping all other embedded `adminlte::*` views intact.

**How it works and pitfalls:**

- Prefer the built-in page sections (`navbar_left`, `navbar_right`, `navbar_user`, `sidebar`, `footer`, `content_header`, `content_top`, `content`, `content_bottom`) before overriding a partial, so future template updates apply automatically.

## Wire Bootstrap Icons and Font Awesome SVGs into menu entries

**Goal:** Replace PHP AdminLTE's icon font class strings (`fas fa-fw fa-user`) with inline SVGs rendered through [oxblade-icons](https://oss.bowerbird.si/oxblade-icons/).

**Setup:** Add `oxblade-icons` with `features = ["laravel"]` plus the sets you use from [oxblade-icon-sets](https://oss.bowerbird.si/oxblade-icon-sets/):

```toml
[dependencies]
oxblade-adminlte = "0.5"
oxblade-laravel = "0.8"
oxblade-icons = { version = "0.7", features = ["laravel"] }
oxblade-bootstrap-icons = "0.1"
oxblade-fa = "0.1"
```

Register `BladeServiceProvider` first so the Blade engine is available when `AdminLteServiceProvider` mounts the `adminlte::*` view namespace and `IconsServiceProvider` attaches the `@svg` directive:

```rust
use laravel::Application;
use oxblade_adminlte::AdminLteServiceProvider;
use oxblade_icons::{icon_set, laravel::IconsServiceProvider};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

let app = Application::configure()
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
```

Then set `"icon"` on each menu item to a single registered icon name (`"bi-house"`, `"fas-chart-column"`, `"far-bell"`, `"fab-github"`).

**How it works and pitfalls:**

- Do not pass PHP CSS class lists like `"fas fa-chart-column"` — `oxblade-adminlte` renders menu icons via `@svg(icon, 'nav-icon', { 'aria-hidden': 'true', focusable: 'false' })`, which requires one registered icon name.
- Font Awesome Free is CC BY 4.0: preserve attribution comments and notices when deploying. See [Menu icons](icons-font-awesome.md).
