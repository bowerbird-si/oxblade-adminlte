# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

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
