# Migrating from PHP

Map `jeroennoten/laravel-adminlte` v4 layouts, menus, plugins, and auth forms to `oxblade-adminlte` in Laravel for Rust.

## Side-by-side overview

In PHP, `laravel-adminlte` reads `config/adminlte.php`, fires a `BuildingMenu` event, and pulls routes and permissions from the global container. In Rust, `oxblade-adminlte` keeps every request explicit: deserialize `Layout`, `MenuBuilder`, `AssetConfig` and `Plugins` from your configuration, compile the menu per request with a `MenuBindings` struct, and pass the resolved values into `adminlte::page`.

PHP (`config/adminlte.php` + controller):

```php
// config/adminlte.php defines 'menu' => [['text' => 'Reports', 'route' => 'reports.index', 'can' => 'view-reports']];
return view('dashboard');
```

Rust (`oxblade-adminlte` handler):

```rust
let compiled = menu.compile(&request_url, layout.topnav(), &bindings);
view("dashboard", json!({
    "layout": layout.view("en"),
    "brand": "Dashboard",
    "menu": compiled.view(),
}))
```

## Call and configuration mapping (0.1)

Only the parts ported in 0.1 are listed below; remaining upstream features are tracked in [`parity.toml`](../parity.toml).

| PHP (`jeroennoten/laravel-adminlte`) | Rust (`oxblade-adminlte`) |
| --- | --- |
| `AdminLteServiceProvider` (auto-discovered) | Register `BladeServiceProvider` then `oxblade_adminlte::AdminLteServiceProvider` |
| `@extends('adminlte::page')` | `@extends('adminlte::page')`, passing `"layout": layout.view(locale)` in view data |
| `config('adminlte.layout_*')`, `classes_*` | Deserialize `Layout`, then call `Layout::view(locale)` or `Layout::view_with_assets(locale, &assets)` |
| `LayoutHelper::makeBodyClasses()` | `LayoutView::body_classes()` |
| `config('adminlte.menu')` | Deserialize `MenuBuilder` |
| `BuildingMenu` event, `$event->menu->add(...)` | `MenuBuilder::add` before `compile(...)` |
| `addBefore`, `addAfter`, `addIn`, `remove` | `MenuBuilder::edit` with `MenuEdit::Before`, `After`, `Inside` or `Remove` |
| `itemKeyExists` | `MenuBuilder::contains_key(&key)` |
| `Gate`, `route()`, `url()`, `__()` in menu filters | Implement `MenuBindings` for your per-request context |
| `AdminLte::menu('sidebar')` | `MenuBuilder::compile(url, layout.topnav(), &bindings)`, then `Menu::section("sidebar")` or `Menu::view()` |
| `config('adminlte.assets')` | Deserialize `AssetConfig`, then `AssetConfig::page(layout.rtl(), version, &host)` |
| `config('adminlte.plugins')` | `Plugins::presets()` or deserialize your own `Plugins` |
| `@section('plugins.Chartjs', true)` | `BTreeMap` with `PluginActivation::Enable` for `"Chartjs"` passed to `Plugins::resolve` |
| `auth/login`, `auth/register`, `auth/passwords/*`, `auth/verify` | `AuthForm::new(AuthKind::..., action, csrf_token)` rendered with `adminlte::auth.form` |
| `'icon' => 'fas fa-fw fa-user'` | `"icon": "fas-user"` rendered via `@svg` with [oxblade-icons](https://oss.bowerbird.si/oxblade-icons/) |
| `resources/views/vendor/adminlte/...` overrides | Same path under `resources/views/vendor/adminlte/` |

## Before and after: plugins and menu

PHP Blade view:

```blade
@extends('adminlte::page')
@section('plugins.Chartjs', true)
@section('title', 'Reports')
@section('content')
    <canvas id="revenue"></canvas>
@endsection
```

Rust handler (using `asset_config` and `host` from [Assets and plugins](assets-and-plugins.md)) and oxblade view:

```rust
let layout = Layout::default().view("en");
let plugins = Plugins::presets()?;
let extra = plugins.resolve(
    &BTreeMap::from([("Chartjs".to_string(), PluginActivation::Enable)]),
    layout.rtl(),
    asset_config.version("4.10.4"),
    &host,
);
// Pass "layout": layout and "plugin_assets": extra into view("reports", ...)
```

```blade
@extends('adminlte::page')
@section('title', 'Reports')
@section('content')
    <canvas id="revenue"></canvas>
@endsection
```

## Deliberate differences to plan for

- **No global config helpers in views:** pass `brand`, `logo_url`, `menu`, `core_assets`, `plugin_assets`, `theme_init_url` and `csrf_token` explicitly in view data.
- **Fail-closed authorization:** if `MenuBindings::authorized` returns `None`, restricted entries stay hidden instead of falling through.
- **No persistence for color mode:** `THEME_INIT_JS` applies the configured mode or browser preference without cookies, `localStorage` or a toggle endpoint.
- **Strict URL checks:** invalid menu URLs become `#`; invalid asset URLs are omitted; protocol-relative CDN presets normalize to `https://`.
- **Rust regex engine:** `regex:` menu active patterns match the URL path using Rust's `regex` crate (no PCRE look-arounds or backreferences).
- **In-place nested navbar disclosure:** nested groups inside navbar dropdowns expand in place rather than opening floating sub-dropdowns.
- **Inline SVG menu icons:** replace CSS icon classes with registered `oxblade-icons` names (`bi-house`, `fas-chart-column`). See [Menu icons](icons-font-awesome.md).
- **Not yet ported in 0.1:** UI Blade components (cards, info boxes, modals, form inputs), right sidebar, search widget, fullscreen toggle, user menu widget, preloaders, iframe mode, lock screen and artisan asset commands (`adminlte:install`, `adminlte:plugins`). See [`parity.toml`](../parity.toml) and the README's [Differences from PHP](../README.md#differences-from-php).
