# Asset provenance

The runtime asset and plugin references in `resources/config/presets.json`
come from the `assets` and `plugins` entries of Laravel-AdminLTE v4.1.0,
commit `a6b0e37d01ec317b2baf654a1d35d19419cfa85f`. The upstream MIT notice
is in `NOTICE`. The crate neither embeds nor downloads the referenced
AdminLTE, Bootstrap, OverlayScrollbars, plugin, image or font files.

`resources/assets/theme-init.js` is the package's own MIT code. The built-in
Blade resources are the Rust port of the corresponding PHP layout concepts.
The conformance JSON records structural output of the locked PHP application.
It is not a copy of the third-party CSS, JS, fonts or artwork.

Bootstrap Icons and Font Awesome Free are external, opt-in application
dependencies. Tests use their published set crates. The release archive does
not embed their SVG files, and Font Awesome copyright comments are retained
in the real rendered fixtures and applications that use those sets.

## Browser smoke check

The populated quick-start HTML ran in Chromium with the locked AdminLTE
4.10.4 distribution, Bootstrap 5.3.9, Bootstrap Icons 1.13.2, and
OverlayScrollbars 2.17.1. Playwright served those files from scratch through
request interception. At 1440 and 390 CSS pixels in light and dark modes,
the stylesheets loaded, the theme initialized, the menu SVGs rendered, and
the sidebar toggle changed the layout without horizontal overflow or page
errors. This is a browser test of the rendered example, not a deployment
or a claim that the package serves the vendor assets itself.
