# Open Graph image generator

This package renders Open Graph social preview cards to SVG and PNG in pure Rust with cached fonts, bundled defaults, pluggable SVG templates, and Laravel for Rust 0.3 response helpers.

## Rendering contract

- `OgCard` stores `title`, optional `eyebrow`, `subtitle`, and `footer`, `width` and `height` (default `1200 × 630`), and `theme` (`OgTheme`).
- `OgTheme` provides neutral `dark()` (default) and `light()` palettes and validates `#RGB` / `#RRGGBB` hex colors on every setter.
- `OgTemplate` allows callers to supply custom SVG templates (via trait implementations, trait objects, or closures `Fn(&OgCard) -> Result<String, OgImageError>`). `DefaultTemplate` wraps titles up to three lines and subtitles up to two lines with ellipses, using `escape_xml` to escape XML entities and strip illegal XML control characters.
- `OgRenderer` caches the bundled `Open Sans` Regular and Bold font database in a process-wide `OnceLock<Arc<fontdb::Database>>` behind the default `bundled-fonts` feature so repeated PNG renders share one loaded font database without touching the filesystem.
- `OgRendererBuilder` supports custom TTF/OTF font bytes (`with_font_data`), opt-in system fonts (`with_system_fonts`), font family configuration, axis limits (default `4096 × 4096` with a `16,777,216`-pixel ceiling), and custom `Cache-Control` headers.
- SVG rasterization ignores file, URL, and embedded image `href` attributes to prevent filesystem or network access during rendering.

## Laravel integration

Enabled by default behind the `laravel` Cargo feature:

- `OgRenderer::png_response`, `png_response_with_template`, and `svg_response` return `Result<laravel::http::Response, OgImageError>` with `200 OK`, the matching `Content-Type`, `X-Content-Type-Options: nosniff`, and `Cache-Control: public, max-age=3600` (configurable).
- `OgCard::to_png_response` (when both `laravel` and `bundled-fonts` are enabled) returns a PNG response or a generic `500` on render error.

## Scope

The package generates SVG and PNG Open Graph cards in memory. Response caching (HTTP CDNs or disk cache), rate limiting, and authorization of dynamic card parameters belong in the application layer.
