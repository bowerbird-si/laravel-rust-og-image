# Cookbook

Switch themes, write custom pluggable SVG templates, load custom fonts into a cached `OgRenderer`, and adjust HTTP cache headers for Laravel routes.

## Use light or custom themes

Start from `OgTheme::light()` or `OgTheme::dark()` and override any `#RGB` or `#RRGGBB` hex color:

```rust
use laravel_rust_og_image::{OgCard, OgImageError, OgTheme};

fn build_card() -> Result<OgCard, OgImageError> {
    let theme = OgTheme::light()
        .accent("#0ea5e9")?
        .title_color("#0f172a")?;
    Ok(OgCard::new("Changelog")
        .subtitle("Highlights from this release")
        .theme(theme))
}
```

## Plug in a custom SVG template

Implement `OgTemplate` or pass a closure `Fn(&OgCard) -> Result<String, OgImageError>` to `OgRenderer::render_with_template` or `OgRenderer::png_response_with_template`. Always escape user-supplied strings with `escape_xml`:

```rust
use laravel_rust_og_image::{OgCard, OgImageError, OgRenderer, escape_xml};

fn render_custom(renderer: &OgRenderer, card: &OgCard) -> Result<Vec<u8>, OgImageError> {
    renderer.render_with_template(card, &|c: &OgCard| {
        let title = escape_xml(&c.title);
        Ok(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
  <rect width="{w}" height="{h}" fill="#111827"/>
  <text x="80" y="340" fill="#f9fafb" font-family="Open Sans" font-size="60" font-weight="700">{title}</text>
</svg>"##,
            w = c.width,
            h = c.height,
        ))
    })
}
```

## Load custom fonts and set cache headers

Build one `OgRenderer` at startup and clone it across routes. Clones share the underlying `Arc<fontdb::Database>`:

```rust
use laravel_rust_og_image::{OgImageError, OgRenderer};

fn build_renderer(custom_ttf: Vec<u8>) -> Result<OgRenderer, OgImageError> {
    OgRenderer::builder()
        .with_font_data(custom_ttf)
        .with_sans_serif_family("Brand Sans")
        .with_max_dimensions(2400, 1260)
        .with_cache_control("public, max-age=86400, immutable")?
        .build()
}
```

External file, URL, and embedded image `href` attributes inside SVG input are ignored during rasterization.
