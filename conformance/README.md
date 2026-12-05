# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
jeroennoten/laravel-adminlte and writes the results to `fixtures/`. The Rust tests compare the package's
output with those fixtures.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id
├── php/         the Composer project that pins jeroennoten/laravel-adminlte v4.1.0
├── fixtures/    PHP's output, generated and committed, with provenance
└── generate.sh  the regeneration command named in parity.toml
```

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Never edit a fixture by hand. The php-parity skill describes cases, diffs and differences from PHP.

The layout cases compare ordered class lists, direction and authored color
mode, and sidebar and fixed-footer presence. The oracle renders
`adminlte::page` through the real Laravel view factory, including an untouched
default case. The results are structural facts, not a byte-for-byte match for
the full HTML document. The checked-in fixtures were generated on the
package's CI runner using the image digest in the parity manifest.
