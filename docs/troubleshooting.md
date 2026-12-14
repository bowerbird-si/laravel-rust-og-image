# Troubleshooting

Diagnose blank text, invalid color or dimension errors, and SVG parsing failures when rendering Open Graph cards.

| Symptom | Cause | Fix |
| --- | --- | --- |
| Text does not appear in rendered PNGs | `bundled-fonts` was disabled and no fonts were loaded into `OgRenderer::builder()`. | Enable the default `bundled-fonts` feature, pass TTF/OTF bytes with `with_font_data`, or opt into `with_system_fonts()`. |
| `OgImageError::InvalidColor` | A theme setter received a color outside `#RGB` or `#RRGGBB` hex syntax. | Pass a 3- or 6-digit hex color with a leading `#`, such as `#0f172a` or `#fff`. |
| `OgImageError::InvalidDimensions` or `DimensionsTooLarge` | Width or height was zero, exceeded the renderer's axis limit (default `4096`), or exceeded the `16,777,216`-pixel ceiling. | Keep card dimensions positive and within the configured bounds, or adjust `with_max_dimensions`. |
| `OgImageError::InvalidFontData` | Custom bytes passed to `with_font_data` did not contain a valid font face. | Verify the file is a valid TTF or OTF font (not WOFF2 or a truncated download). |
| `OgImageError::SvgParse` | A custom template or `rasterize_svg` input produced malformed XML or unsupported SVG syntax. | Escape dynamic text with `escape_xml` and ensure the root `<svg>` element sets valid `width`, `height`, or `viewBox`. |
| `OgImageError::InvalidCacheControl` | `with_cache_control` received characters not allowed in an HTTP header value. | Supply printable ASCII without control characters or line breaks. |
| Embedded `<image href="...">` is missing | Rasterization intentionally ignores file, URL, and image `href` references. | Draw vector shapes inline in SVG rather than referencing external assets. |
