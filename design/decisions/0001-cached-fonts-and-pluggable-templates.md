# 0001. Process-wide font cache and pluggable SVG templates

## Decision

- Bundle Apache-2.0 Open Sans Regular and Bold behind the default `bundled-fonts` feature and share one `OnceLock<Arc<fontdb::Database>>` across `OgRenderer::new()` instances.
- Leave system font scanning opt-in via `OgRendererBuilder::with_system_fonts()`.
- Separate card data (`OgCard`, `OgTheme`) from layout (`OgTemplate`, `DefaultTemplate`) and rasterization (`OgRenderer`), while disabling external `href` image loading in `resvg`.

## Consequences

- PNG rendering produces identical glyph output in minimal Linux containers and CI environments without installed system fonts and avoids rescanning font directories on every request.
- Applications can swap in bespoke SVG layouts without replacing the font cache, pixel bounds checks, or Laravel response helpers.
- The crate declares `license = "MIT AND Apache-2.0"` and ships `LICENSE`, `NOTICE`, and `LICENSES/Apache-2.0.txt` to cover both the MIT library code and the Apache-2.0 bundled fonts.
