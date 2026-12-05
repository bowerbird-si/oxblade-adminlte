# Migrating from PHP

This page lists each jeroennoten/laravel-adminlte call and its Rust equivalent, for code moving from
PHP. Only the parts ported in 0.1 are listed.

| PHP | Rust |
| --- | --- |
| `AdminLteServiceProvider` (auto-discovered) | Register `oxblade_adminlte::AdminLteServiceProvider` |
| `@extends('adminlte::page')` | `@extends('adminlte::page')`, with a `layout` value in the view data |
| `config('adminlte.layout_*')`, `classes_*` | Deserialize `Layout`, then `Layout::view(locale)` |
| `LayoutHelper::makeBodyClasses()` | `LayoutView::body_classes()` |
| `config('adminlte.menu')` | Deserialize `MenuBuilder` |
| `BuildingMenu` event, `$event->menu->add(...)` | `MenuBuilder::add` before compiling |
| `addBefore`, `addAfter`, `addIn`, `remove` | `MenuBuilder::edit` with `MenuEdit::Before`, `After`, `Inside`, `Remove` |
| `itemKeyExists` | `MenuBuilder::contains_key` |
| `Gate`, `route()`, `url()`, `__()` in menu filters | A `MenuBindings` implementation |
| `AdminLte::menu('sidebar')` | `MenuBuilder::compile(...)`, then `Menu::section("sidebar")` |
| `config('adminlte.assets')` | Deserialize `AssetConfig`, then `AssetConfig::page` |
| `config('adminlte.plugins')` | `Plugins::presets()` or your own `Plugins` |
| `@section('plugins.Chartjs', true)` | `PluginActivation::Enable` for `"Chartjs"` |
| `auth/login`, `auth/register`, `auth/passwords/*`, `auth/verify` | `AuthForm` with an `AuthKind`, rendered with `adminlte::auth.form` |
