# Getting started

Install the crate, generate a 1200 × 630 Open Graph PNG in memory using cached bundled fonts, and serve cards from a Laravel for Rust route.

## Install

Use Rust 1.99 or later with Laravel for Rust 0.3.

```shellscript
cargo add laravel-rust-og-image --git https://github.com/bowerbird-si/laravel-rust-og-image
```

The default features are `laravel` and `bundled-fonts`:

- Disable Laravel helpers for standalone Rust services with `--no-default-features --features bundled-fonts`.
- Disable bundled fonts if you supply your own TTF/OTF bytes or system fonts via `OgRenderer::builder()`.

## Render a PNG card

The [quick-start example](../crates/laravel-rust-og-image/examples/quickstart.rs) builds an `OgCard` and rasterizes it with `OgRenderer::new().render_png(&card)`. `OgRenderer::new()` shares one process-wide cached Open Sans font database so repeated renders never rescan fonts from disk.

| Default setting | Value |
| --- | --- |
| Dimensions | `1200 × 630` pixels |
| Theme | `OgTheme::dark()` (slate `#0f172a` to `#1e293b`, `#38bdf8` accent) |
| Bundled fonts | Open Sans Regular and Bold (Apache-2.0) |
| Max raster dimensions | `4096 × 4096` per axis, `16,777,216` total pixels |
| Laravel `Cache-Control` | `public, max-age=3600` |

## Serve cards from Laravel

See the [Laravel route example](../crates/laravel-rust-og-image/examples/laravel.rs) for a complete route setup. Call `card.to_png_response()` for quick route handlers, or share a configured `OgRenderer` and call `renderer.png_response(&card)` or `renderer.svg_response(&card)`. Successful responses send `200 OK`, the matching `Content-Type`, `X-Content-Type-Options: nosniff`, and `Cache-Control`.

Read the [cookbook](cookbook.md) for light/custom themes, pluggable SVG templates, and custom fonts.
