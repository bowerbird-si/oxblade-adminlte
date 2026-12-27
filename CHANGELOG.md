# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.6.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5). The dashboard example and the rendering tests use `oxblade-laravel` 0.9, `oxblade-icons` 0.8 and `oxblade-breadcrumbs` 0.5.

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.5
Update your dependencies in `Cargo.toml`:

```toml
[dependencies]
oxblade-laravel = "0.9"
laravel-rust = "0.7"
oxblade-adminlte = "0.6"
```

For inline menu icons and the breadcrumb content header, use `oxblade-icons` 0.8 and `oxblade-breadcrumbs` 0.5, the releases the rendering tests use.

## [0.5.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4). The dashboard example and the rendering tests use `oxblade-laravel` 0.8, `oxblade-icons` 0.7 and `oxblade-breadcrumbs` 0.4.

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.4

Update your dependencies in `Cargo.toml`:

```toml
[dependencies]
oxblade-laravel = "0.8"
laravel-rust = "0.5"
oxblade-adminlte = "0.5"
```

For inline menu icons and the breadcrumb content header, use `oxblade-icons` 0.7 and `oxblade-breadcrumbs` 0.4, the releases the rendering tests use.

## [0.4.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
oxblade-adminlte = "0.3"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-adminlte = "0.4"
```


## [0.3.0] - 2026-12-14

### Added

- The `adminlte::partials.content-header` template pairs a page heading with an optional Bootstrap 5
  breadcrumb trail in an AdminLTE 4 grid. The breadcrumb column is omitted for empty trails.
- A cookbook recipe for using `oxblade-breadcrumbs` 0.2 with the new partial.

### Upgrade from 0.2

Update your application's dependency to `oxblade-adminlte = "0.3"`. To use the new header, include the
partial in your page's `content_header` section. Applications that want route-based trails can register
`oxblade-breadcrumbs` and pass its Bootstrap 5 view output to the partial.

## [0.2.0] - 2026-12-11

### Changed

- **Breaking:** The `laravel` feature (enabled by default) now requires `laravel-rust` 0.3, replacing
  0.2.0. The dashboard views, rendering tests, and examples are verified and documented with `oxblade`
  0.6, `oxblade-laravel` 0.6, and `oxblade-icons` 0.5.

### Migration from 0.1

Update your application's direct dependencies to `oxblade-adminlte = "0.2"`, `laravel-rust` `"0.3"`,
`oxblade` / `oxblade-laravel` `"0.6"`, and (if using inline menu icons)
`oxblade-icons = { version = "0.5", features = ["laravel"] }`.

## [0.1.0] - 2026-12-05

### Added

- Embedded AdminLTE dashboard layouts with top navigation, sidebar, content slots, fixed footer, RTL, palettes and print settings.
- Request-local menus with keyed edits, route and permission callbacks, and active-link matching.
- Local/CDN asset resolution and the eleven PHP runtime plugin presets, with explicit per-page switches.
- Six auth views for application-owned routes and CSRF validation.
- Inline Bootstrap Icons and Font Awesome Free through the application's oxblade-icons provider.
- Thirty PHP fixtures from Laravel-AdminLTE v4.1.0, using the kit's pinned PHP image.
