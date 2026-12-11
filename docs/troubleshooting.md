# Troubleshooting

Diagnose and fix the most common layout, menu, asset, auth form and icon problems in oxblade-adminlte.

## Error and symptom reference

| Error or symptom | Likely cause | Fix |
| --- | --- | --- |
| `AuthFormError::InvalidAction` | Auth form action is external, missing a leading `/`, or has a `#fragment` | Pass a rooted same-origin path such as `"/login".parse()?` |
| `AuthFormError::MissingToken` | CSRF token or reset token is empty or whitespace | Supply the active session CSRF token (and reset token for `ResetPassword`) |
| Menu items or submenus missing | `MenuBindings::authorized` defaults to fail-closed (`None`) | Implement `MenuBindings::authorized` to return `Some(true)` for granted abilities |
| Menu link renders `href="#"` | Route lookup returned `None` or URL failed `SafeUrl` validation | Return a rooted path or valid `http(s)://` URL and drop stray `url` keys |
| Asset or plugin URL omitted | Local path had leading `/`, `..`, or invalid scheme/type | Use relative public paths and `https://` or rooted `/` URLs |
| Menu icon fails or errors | PHP CSS class (`"fas fa-home"`) used instead of `oxblade-icons` name, or set missing | Register `IconsServiceProvider` with the set crate and pass `"fas-house"` |
| Light-mode flash on dark load | `theme_init_url` missing or blocked by CSP | Serve `oxblade_adminlte::THEME_INIT_JS` same-origin and pass `theme_init_url` |
| Blade extensions fail to attach | `oxblade-icons` and `oxblade-laravel` on mismatched `oxblade` minors | Use `oxblade-icons = "0.5"` with `oxblade-laravel = "0.6"` |

## Menu items are missing or an entire submenu disappeared

**Cause:** `MenuBindings::authorized` defaults to `None`, which is fail-closed: any entry with `can` is hidden when `authorized` returns `None` or `Some(false)`, and a submenu with no visible children is omitted automatically. An entry with `restricted: true` is also always hidden, and a nonempty `can` array containing only blank strings or `"0"` is denied.

**Fix:** Implement `MenuBindings::authorized` for your request context and return `Some(true)` for abilities the current user holds. Check that at least one child of a submenu is authorized for the current user.

## A menu link renders as `href="#"`

**Cause:** Either `MenuBindings::route` returned `None` for the named route, or the resolved URL failed `SafeUrl` validation (for example a plain relative path without a leading `/`, a `javascript:` URL, whitespace, or credentials in the URL). Note also that a non-empty, non-`"0"` `url` field takes precedence over `route`, even if that `url` fails validation.

**Fix:** Return a rooted path (`/reports`) or valid `http(s)://` URL from `MenuBindings::route` / `url`, and remove stray `url` keys on route-based menu entries.

## A menu item does not highlight as active on the current page

**Cause:** `compile` was called with a bare path missing its query string or leading slash, a `regex:` pattern used PCRE features unsupported by Rust's `regex` crate (such as look-ahead/look-behind or backreferences), or the pattern delimiter is not one of `/`, `#`, `~`, `%` with flags from `i`, `m`, `s`, `u`.

**Fix:** Pass the full request URL/path (including query string when `active` patterns contain `?`) to `menu.compile(&request_url, layout.topnav(), &bindings)`, and rewrite PCRE look-arounds into plain Rust regex patterns (for example `"regex:~^reports/[0-9]+$~"`).

## Local mode still emits CDN URLs even with `cdn_fallback: false`

**Cause:** Setting `local.<key>` to `null` disables that local location rather than disabling the whole asset. When no valid local entry exists for an enabled core asset, the resolver can still fall back to its CDN location.

**Fix:** For strict same-origin pages, publish the local file on your `AssetHost` AND explicitly set unwanted `cdn.<key>` entries to `null` (or disable optional assets like `"fonts": false` and `"bootstrap_icons": false`). See the [strict-CSP recipe](cookbook.md#serve-dark-mode-without-a-flash-of-the-wrong-theme-under-a-strict-csp).

## A custom asset or plugin URL was silently omitted

**Cause:** The asset resolver drops entries whose local path starts with `/`, contains a `.` or `..` segment, or includes `\`, `:`, `?`, `#`, or NUL, or whose final URL is neither `https://` nor a rooted `/` path, or whose file `type` is not `css` or `js`.

**Fix:** Store local paths relative to your public root without a leading slash (for example `"vendor/adminlte/dist/css/adminlte.min.css"`), return a rooted URL (`format!("/{path}")`) from `AssetHost::url`, and use `https://` for external CDN files.

## `AuthForm::new` returns `AuthFormError::InvalidAction` or `MissingToken`

**Cause:** `InvalidAction` happens when the action URL is an external URL (`https://...`), a relative path without a leading `/`, or includes a `#fragment`. `MissingToken` happens when the CSRF token (or the password-reset token in `AuthKind::ResetPassword`) is empty or whitespace-only.

**Fix:** Pass a rooted same-origin path such as `"/login".parse()?` and supply the non-empty CSRF token from the active session.

## `AuthForm::with_error` does not show an error message

**Cause:** `with_error` attaches messages only to visible fields present in the selected `AuthKind` (for example `"email"`, `"password"`, `"name"`, `"password_confirmation"`). Unknown field names and hidden fields (such as `"_token"` or `"token"`) are ignored.

**Fix:** Check the field names for your `AuthKind` in [Auth forms](auth-forms.md) and surface form-level or token errors in your page layout or alert block.

## Menu icons fail to render or show an unknown-icon error

**Cause:** Either the PHP CSS class syntax (`"fas fa-home"`) was used instead of a single `oxblade-icons` name (`"fas-house"`), or `IconsServiceProvider` was not registered with the matching icon set crate (`oxblade-bootstrap-icons` for `bi-*`, `oxblade_fa::solid` for `fas-*`, `oxblade_fa::regular` for `far-*`, `oxblade_fa::brands` for `fab-*`).

**Fix:** Register `IconsServiceProvider` with the required sets (see [Menu icons](icons-font-awesome.md)) and use single icon names in menu entries.

## Screen flashes light before switching to dark mode

**Cause:** `color_mode` is set to `dark` or `auto`, but `theme_init_url` was not passed to the view (or the route serving `THEME_INIT_JS` failed / was blocked by CSP).

**Fix:** Serve `oxblade_adminlte::THEME_INIT_JS` at a same-origin URL (such as `/assets/theme-init.js`) with `Content-Type: application/javascript; charset=utf-8` and pass `"theme_init_url"` in the view data.

## Icons or Blade extensions do not register when using `oxblade` 0.3

**Cause:** `oxblade-icons` 0.4 uses `oxblade-laravel` 0.5 (and `0.3` uses `0.4`, `0.2` uses `0.3`, `0.1` uses `0.2`). Its icon extensions cannot attach to an engine from `oxblade-laravel` 0.6.

**Fix:** Use `oxblade-laravel = "0.6"` together with `oxblade-icons = "0.5"` and its `laravel` feature. Keep registering `IconsServiceProvider` after `BladeServiceProvider`. If you register icons directly on a standalone Blade builder, handle the error with `blade::register(builder, icons)?`.

## Next steps

- Configure request-local menus and permissions in [Menus](menus.md).
- Configure local vs CDN assets and strict CSP in [Assets and plugins](assets-and-plugins.md).
- Copy tested dashboard recipes from the [Cookbook](cookbook.md).
