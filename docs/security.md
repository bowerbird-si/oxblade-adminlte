# Security

Understand what oxblade-adminlte enforces on URLs, menu authorization, escaping and CSP origins, and what your application must enforce itself.

## Trust boundary

The application owns the layout configuration, template overrides, optional trusted HTML in Blade sections, the icon registry, and asset/plugin URLs. HTTP requests, user-supplied strings, translated menu labels and values returned from application callbacks are treated as data, not HTML. See the full [threat model](../design/threat-model.md).

## What the crate enforces

- **Menu and view URL validation (`SafeUrl`):** `SafeUrl` accepts only `http://` or `https://` URLs with a host and no embedded credentials, single-slash rooted paths (`/admin/users`), and fragments (`#top`). It rejects relative paths (`admin/users`), protocol-relative URLs (`//evil.test`), `javascript:`/`data:` schemes, whitespace, control characters and backslashes. Invalid menu URLs fall back to `#`.
- **Stricter asset URL validation:** resolved core and plugin stylesheets/scripts allow only `https://` URLs and rooted paths (normalizing protocol-relative presets like `//cdn.datatables.net/...` to `https://...`). Local asset paths reject leading `/`, empty segments, `.` and `..`, `\`, `:`, NUL, `?` and `#`. Invalid entries are omitted instead of rendered.
- **Same-origin auth form actions:** `AuthForm::new` requires a rooted same-origin path without fragments (`/login`) and rejects off-origin URLs (`AuthFormError::InvalidAction`) as well as empty or whitespace-only CSRF and reset tokens (`AuthFormError::MissingToken`).
- **Fail-closed menu authorization:** `restricted: true` always hides an entry. For `can`, `MenuBindings::authorized` returning `None` (unavailable or error) denies immediately. With default bindings, all restricted entries are hidden. Menus are compiled per request so concurrent users never share state.
- **Escaping and `data-*` filtering:** menu text, translated labels, auth form error messages and `data` attribute values are escaped for HTML. `data-*` keys allow only ASCII alphanumerics, `-` and `_`; non-scalar values are dropped.
- **No inline theme script from request input:** `THEME_INIT_JS` is static Rust-embedded JavaScript driven by typed layout attributes; no request data enters inline scripts or styles.

## What your application must still enforce

- **Enforce authorization on every route.** Hiding a menu link never prevents a user from requesting its URL directly. Always check permissions in route middleware or handlers.
- **Validate direct view URLs.** Direct template keys (`logo_url`, `stylesheet_url`, `script_url`, `theme_init_url`) do not pass through the asset resolver; parse them with `SafeUrl` before placing them in view data.
- **Auth logic, CSRF, rate limiting and password handling.** `adminlte::auth.form` renders markup only. Your application owns authentication handlers, CSRF verification, brute-force rate limiting, session regeneration and password hashing.
- **Content Security Policy and SRI.** Core CDN presets use `cdn.jsdelivr.net`; optional plugin presets also reference `cdnjs.cloudflare.com` and `cdn.datatables.net`. Allow only the origins you use in `style-src`, `script-src` and `font-src` (or serve local assets and null CDN entries). Generated `<link>` and `<script>` tags do not include Subresource Integrity hashes; emit app-authored tags if your policy requires SRI.
- **Serve vendor assets and icon sets under their own licences.** The crate never downloads or bundles AdminLTE, Bootstrap, plugin or font files; keep each upstream notice with the files you serve, and keep Font Awesome's CC BY 4.0 attribution when using `oxblade-fa`.

## Reporting a vulnerability

Report security issues privately through GitHub's private vulnerability reporting workflow described in [SECURITY.md](../SECURITY.md). Do not open a public issue for an undisclosed vulnerability.
