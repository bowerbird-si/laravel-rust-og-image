//! Exercise SVG generation and PNG rasterization through the public API.

use std::io::Write;

use laravel_rust_og_image::{
    DefaultTemplate, OgCard, OgImageError, OgRenderer, OgTemplate, OgTheme, escape_xml,
};
use tiny_skia::Pixmap;

const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="8">
    <rect width="12" height="8" fill="blue"/>
</svg>"#;

fn assert_dimensions(png: &[u8], width: u32, height: u32) {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(&png[8..16], b"\0\0\0\rIHDR");
    let (dimensions, _) = png[16..24].as_chunks::<4>();
    assert_eq!(u32::from_be_bytes(dimensions[0]), width);
    assert_eq!(u32::from_be_bytes(dimensions[1]), height);
}

#[test]
fn raw_svg_renders_at_its_intrinsic_size() {
    let png = OgRenderer::default().rasterize_svg(SVG).unwrap();
    assert_dimensions(&png, 12, 8);
    assert_eq!(Pixmap::decode_png(&png).unwrap().data()[..4], [0, 0, 255, 255]);
}

#[cfg(feature = "bundled-fonts")]
#[test]
fn bundled_font_changes_pixels_when_the_title_changes() {
    let first = OgCard::new("Release notes").render_png().unwrap();
    let second = OgCard::new("Documentation").render_png().unwrap();
    let empty = OgCard::new("").render_png().unwrap();
    assert_dimensions(&first, 1200, 630);
    assert_dimensions(&second, 1200, 630);

    let first = Pixmap::decode_png(&first).unwrap();
    let second = Pixmap::decode_png(&second).unwrap();
    let empty = Pixmap::decode_png(&empty).unwrap();
    assert_ne!(first.data(), second.data());
    assert_ne!(first.data(), empty.data());
    assert_ne!(second.data(), empty.data());
}

#[cfg(feature = "bundled-fonts")]
#[test]
fn opt_out_and_custom_font_data_change_text_rendering() {
    let card = OgCard::new("Typography").dimensions(300, 158);
    let no_fonts = OgRenderer::builder().with_bundled_fonts(false).build().unwrap();
    let custom = OgRenderer::builder()
        .with_bundled_fonts(false)
        .with_font_data(include_bytes!("../assets/fonts/OpenSans-Regular.ttf").as_slice())
        .with_sans_serif_family("Open Sans")
        .with_monospace_family("Open Sans")
        .with_serif_family("Open Sans")
        .build()
        .unwrap();
    let no_text = no_fonts.render_png(&card).unwrap();
    let blank = no_fonts
        .render_png(&OgCard::new("").dimensions(300, 158))
        .unwrap();
    assert_eq!(
        Pixmap::decode_png(&no_text).unwrap(),
        Pixmap::decode_png(&blank).unwrap()
    );
    assert_ne!(
        Pixmap::decode_png(&no_text).unwrap(),
        Pixmap::decode_png(&custom.render_png(&card).unwrap()).unwrap()
    );
}

#[test]
fn invalid_font_data_is_reported() {
    let result = OgRenderer::builder()
        .with_font_data(b"invalid font".as_slice())
        .build();
    assert!(matches!(result, Err(OgImageError::InvalidFontData)));
}

#[test]
fn trait_objects_and_closures_can_supply_templates() {
    struct SolidColor;

    impl OgTemplate for SolidColor {
        fn render_svg(&self, card: &OgCard) -> Result<String, OgImageError> {
            Ok(format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}">
                    <title>{}</title><rect width="100%" height="100%" fill="blue"/>
                </svg>"#,
                card.width,
                card.height,
                escape_xml(&card.title),
            ))
        }
    }

    let card = OgCard::new("Blue & white").dimensions(12, 8);
    let renderer = OgRenderer::default();
    let custom: &dyn OgTemplate = &SolidColor;
    let svg = renderer.render_svg_with_template(&card, custom).unwrap();
    assert!(svg.contains("Blue &amp; white"));
    let png = renderer.render_with_template(&card, custom).unwrap();
    assert_dimensions(&png, 12, 8);
    assert_eq!(png, renderer.rasterize_svg(SVG).unwrap());
    let closure = |_: &OgCard| Ok(SVG.to_owned());
    assert_eq!(png, renderer.render_with_template(&card, &closure).unwrap());
}

#[test]
fn svg_escapes_all_text_fields_and_discards_illegal_xml_characters() {
    let input = "<script>&\"'\u{0}\u{b}\u{1}\u{fffe}";
    let escaped = "&lt;script&gt;&amp;&quot;&apos;";
    assert_eq!(escape_xml(input), escaped);
    assert_eq!(escape_xml("A\tB\nC\rD"), "A\tB\nC\rD");

    let card = OgCard::new(input).eyebrow(input).subtitle(input).footer(input);
    let svg = card.render_svg().unwrap();
    assert_eq!(svg.matches(escaped).count(), 4);
    assert!(!svg.contains("<script>"));
    assert!(!svg.contains(['\u{0}', '\u{b}', '\u{1}', '\u{fffe}']));
    assert!(OgRenderer::default().rasterize_svg(&svg).is_ok());
}

#[test]
fn image_hrefs_ignore_external_files_urls_and_embedded_data() {
    let mut image = tempfile::Builder::new().suffix(".svg").tempfile().unwrap();
    image.write_all(SVG.as_bytes()).unwrap();
    let path = escape_xml(&image.path().display().to_string());
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="8">
          <image width="12" height="8" href="{path}"/>
          <image width="12" height="8" href="https://example.invalid/image.svg"/>
          <image width="12" height="8" href="data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20width='12'%20height='8'%3E%3Crect%20width='12'%20height='8'%20fill='blue'/%3E%3C/svg%3E"/>
        </svg>"#
    );
    let default_tree = resvg::usvg::Tree::from_str(&markup, &resvg::usvg::Options::default()).unwrap();
    assert!(!default_tree.root().children().is_empty());

    let png = OgRenderer::default().rasterize_svg(&markup).unwrap();
    assert_dimensions(&png, 12, 8);
    assert!(
        Pixmap::decode_png(&png)
            .unwrap()
            .data()
            .iter()
            .all(|pixel| *pixel == 0)
    );
}

#[test]
fn palettes_validate_hex_and_render_distinct_images() {
    for value in [
        "red",
        "012",
        "#12",
        "#1234",
        "#12345678",
        "#ggg",
        "#fff ",
        "#é12",
        "#\"/>",
    ] {
        assert!(matches!(
            OgTheme::dark().accent(value),
            Err(OgImageError::InvalidColor(_))
        ));
    }
    let light = OgTheme::light()
        .background_start("#ABC")
        .unwrap()
        .background_end("#ABCDEF")
        .unwrap()
        .title_color("#102")
        .unwrap()
        .muted_color("#010203")
        .unwrap()
        .accent("#778")
        .unwrap();
    let card = OgCard::new("").dimensions(120, 63);
    let renderer = OgRenderer::default();

    let dark_png = renderer.render_png(&card).unwrap();
    let light_png = renderer.render_png(&card.theme(light)).unwrap();
    assert_ne!(
        Pixmap::decode_png(&dark_png).unwrap(),
        Pixmap::decode_png(&light_png).unwrap()
    );
}

#[test]
fn validates_card_svg_and_template_dimensions() {
    let renderer = OgRenderer::default();
    let card = OgCard::new("Title");
    assert!(matches!(
        renderer.render_png(&card.clone().dimensions(1200, 0)),
        Err(OgImageError::InvalidDimensions)
    ));
    assert!(matches!(
        renderer.render_svg(&card.clone().dimensions(u32::MAX, 1)),
        Err(OgImageError::DimensionsTooLarge)
    ));
    assert!(matches!(
        DefaultTemplate.render_svg(&card.clone().dimensions(0, 1)),
        Err(OgImageError::InvalidDimensions)
    ));
    assert!(matches!(
        renderer.rasterize_svg(r#"<svg xmlns="http://www.w3.org/2000/svg" width="0" height="630"/>"#),
        Err(OgImageError::InvalidDimensions)
    ));
    assert!(matches!(
        renderer.rasterize_svg("<svg"),
        Err(OgImageError::SvgParse(_))
    ));

    let limited = OgRenderer::builder().with_max_dimensions(10, 10).build().unwrap();
    let template = |_: &OgCard| Ok(SVG.to_owned());
    assert!(matches!(
        limited.render_with_template(&card.dimensions(10, 10), &template),
        Err(OgImageError::DimensionsTooLarge)
    ));
    let wide = OgRenderer::builder()
        .with_max_dimensions(50_000, 50_000)
        .build()
        .unwrap();
    let large = r#"<svg xmlns="http://www.w3.org/2000/svg" width="50000" height="50000"/>"#;
    assert!(matches!(
        wide.rasterize_svg(large),
        Err(OgImageError::DimensionsTooLarge)
    ));
}

#[test]
fn wraps_and_truncates_long_titles_and_omits_empty_text() {
    let empty = OgCard::new("  ").render_svg().unwrap();
    assert_eq!(empty.matches("<text ").count(), 0);

    let title = "A long heading with enough words to fill several lines and test how wrapping and truncation behave when this title is too long";
    for title in [title.to_owned(), "界".repeat(150), "W".repeat(200)] {
        let svg = OgCard::new(title).render_svg().unwrap();
        assert_eq!(svg.matches("<text ").count(), 3);
        assert!(svg.contains("…</text>"));
        assert!(svg.contains(r#"clip-path="url(#text-area)""#));
        assert!(svg.len() < 1500);
    }
}
