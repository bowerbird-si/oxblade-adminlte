# Dashboard threat model

This is the design for the first release, not a claim about the scaffold.

The application owns the layout, template overrides, optional trusted HTML, icon registry, asset presets, and plugin URLs. HTTP requests, translated menu text and values returned from application callbacks are data, not HTML. Escape text and attribute values for their output context. Validate data attribute names and enforce the permitted schemes on the final resolved menu and asset URLs. Test the latter after application URL callbacks and version substitution. Do not fetch plugin URLs from the server at render time.

A menu is built for one request. A restricted entry is invisible when its authorization check denies access, errs, or is unavailable. Rendering a menu never grants permission to access a route. The application must enforce permissions on every destination separately. Test concurrent mixed-permission renders from a shared app and verify no menu state crosses request boundaries.

Theme initialization uses fixed application code with typed inputs. No request values become inline script or stylesheet source. Document the asset origins and Content Security Policy requirements. The crate does not install auth routes, download scripts, or ship vendor JS, fonts, or icons. The Font Awesome adapter uses the application's icon registry and preserves the crate's attribution.

The URL validator and menu pattern compilation are exercised by
`fuzz/fuzz_targets/view_inputs.rs`. Its invariants require an unavailable
authorizer to keep restricted entries hidden and accepted form actions to stay
on the current origin. Use bounded fuzz runs and keep generated corpus and
failure artifacts out of published packages.

The checked-in seeds cover rooted and absolute URLs, a fragment, and a
representative regex and glob. Run with a separate writable corpus, followed
by `fuzz/seeds/view_inputs`, so libFuzzer can extend the inputs without
editing the tracked seeds.
