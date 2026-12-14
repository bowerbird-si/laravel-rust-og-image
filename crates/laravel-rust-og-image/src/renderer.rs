use std::fmt;
use std::sync::Arc;
#[cfg(feature = "bundled-fonts")]
use std::sync::OnceLock;

#[cfg(feature = "laravel")]
use ::laravel::axum::http::HeaderValue;
use resvg::usvg::{self, ImageHrefResolver, Options, Tree, fontdb};
use tiny_skia::{Pixmap, Transform};

use crate::{DefaultTemplate, OgCard, OgImageError, OgTemplate};

#[cfg(feature = "bundled-fonts")]
const BUNDLED_FAMILY: &str = "Open Sans";
const MAX_PIXELS: u64 = 4096 * 4096;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Dimensions {
    width: u32,
    height: u32,
}

impl Default for Dimensions {
    fn default() -> Self {
        Self {
            width: 4096,
            height: 4096,
        }
    }
}

impl Dimensions {
    pub(crate) fn validate(self, width: u32, height: u32) -> Result<(), OgImageError> {
        if width == 0 || height == 0 {
            return Err(OgImageError::InvalidDimensions);
        }
        if width > self.width || height > self.height || u64::from(width) * u64::from(height) > MAX_PIXELS {
            return Err(OgImageError::DimensionsTooLarge);
        }
        Ok(())
    }
}

/// A cloneable SVG and PNG renderer that shares its font database across clones.
///
/// ```
/// use laravel_rust_og_image::{OgCard, OgRenderer};
/// let renderer = OgRenderer::default();
/// let svg = renderer.render_svg(&OgCard::new("Release notes"))?;
/// assert!(svg.contains("Release notes"));
/// # Ok::<(), laravel_rust_og_image::OgImageError>(())
/// ```
#[derive(Clone)]
pub struct OgRenderer {
    fonts: Arc<fontdb::Database>,
    limits: Dimensions,
    #[cfg(feature = "laravel")]
    pub(crate) cache_control: HeaderValue,
}

impl fmt::Debug for OgRenderer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OgRenderer")
            .field("font_faces", &self.fonts.len())
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

impl Default for OgRenderer {
    fn default() -> Self {
        Self {
            #[cfg(feature = "bundled-fonts")]
            fonts: Arc::clone(bundled_fonts()),
            #[cfg(not(feature = "bundled-fonts"))]
            fonts: Arc::new(fontdb::Database::new()),
            limits: Dimensions::default(),
            #[cfg(feature = "laravel")]
            cache_control: default_cache_control(),
        }
    }
}

impl OgRenderer {
    /// Create a renderer using the process-wide Open Sans font database.
    ///
    /// ```
    /// let renderer = laravel_rust_og_image::OgRenderer::new();
    /// let clone = renderer.clone();
    /// # let _ = clone;
    /// ```
    #[cfg(feature = "bundled-fonts")]
    pub fn new() -> Self {
        Self::default()
    }

    /// Start configuring a renderer.
    ///
    /// ```
    /// let renderer = laravel_rust_og_image::OgRenderer::builder()
    ///     .with_max_dimensions(1600, 900).build()?;
    /// # let _ = renderer;
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn builder() -> OgRendererBuilder {
        OgRendererBuilder::default()
    }

    /// Generate SVG using the default template.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgCard, OgRenderer};
    /// let svg = OgRenderer::default().render_svg(&OgCard::new("Updates"))?;
    /// assert!(svg.contains("Updates"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn render_svg(&self, card: &OgCard) -> Result<String, OgImageError> {
        self.render_svg_with_template(card, &DefaultTemplate)
    }

    /// Validate the card dimensions and generate SVG using the given template.
    ///
    /// ```
    /// use laravel_rust_og_image::{DefaultTemplate, OgCard, OgRenderer};
    /// let svg = OgRenderer::default().render_svg_with_template(&OgCard::new("Updates"), &DefaultTemplate)?;
    /// assert!(svg.contains("Updates"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn render_svg_with_template(
        &self,
        card: &OgCard,
        template: &(impl OgTemplate + ?Sized),
    ) -> Result<String, OgImageError> {
        self.limits.validate(card.width, card.height)?;
        template.render_svg(card)
    }

    /// Render a card to PNG using the default template.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgCard, OgRenderer};
    /// let png = OgRenderer::default().render_png(&OgCard::new("").dimensions(120, 63))?;
    /// assert!(png.starts_with(b"\x89PNG"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn render_png(&self, card: &OgCard) -> Result<Vec<u8>, OgImageError> {
        self.render_with_template(card, &DefaultTemplate)
    }

    /// Render a card and custom template to PNG.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgCard, OgRenderer};
    /// let template = |_: &OgCard| Ok(
    ///     r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#.to_owned()
    /// );
    /// let png = OgRenderer::default().render_with_template(&OgCard::new("Updates"), &template)?;
    /// assert!(png.starts_with(b"\x89PNG"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn render_with_template(
        &self,
        card: &OgCard,
        template: &(impl OgTemplate + ?Sized),
    ) -> Result<Vec<u8>, OgImageError> {
        let svg = self.render_svg_with_template(card, template)?;
        self.rasterize_svg(&svg)
    }

    /// Rasterize SVG markup to PNG using the configured font database and output limits.
    ///
    /// Image hrefs, including local files and embedded data, are ignored. Internal SVG references
    /// such as gradients still work. Pass SVG from trusted sources because the dimension checks
    /// bound the output pixmap and SVG parsing and rendering costs depend on the input.
    ///
    /// ```
    /// let renderer = laravel_rust_og_image::OgRenderer::default();
    /// let png = renderer.rasterize_svg(
    ///     r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#
    /// )?;
    /// assert!(png.starts_with(b"\x89PNG"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn rasterize_svg(&self, svg: &str) -> Result<Vec<u8>, OgImageError> {
        let options = Options {
            resources_dir: None,
            image_href_resolver: ImageHrefResolver {
                resolve_data: Box::new(|_, _, _| None),
                resolve_string: Box::new(|_, _| None),
            },
            font_family: self.fonts.family_name(&fontdb::Family::SansSerif).to_owned(),
            fontdb: Arc::clone(&self.fonts),
            ..Options::default()
        };
        let tree = Tree::from_str(svg, &options).map_err(|error| match error {
            usvg::Error::InvalidSize => OgImageError::InvalidDimensions,
            other => OgImageError::SvgParse(other),
        })?;
        let size = tree.size().to_int_size();
        self.limits.validate(size.width(), size.height())?;

        // Four bytes per pixel, bounded by Dimensions::validate.
        let len = (u64::from(size.width()) * u64::from(size.height()) * 4) as usize;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(len)
            .map_err(|_| OgImageError::PixmapAllocation)?;
        pixels.resize(len, 0);
        let mut pixmap = Pixmap::from_vec(pixels, size).ok_or(OgImageError::PixmapAllocation)?;
        resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
        pixmap
            .encode_png()
            .map_err(|error| OgImageError::PngEncode(Box::new(error)))
    }
}

/// Configure font sources, generic font families, and raster dimensions.
///
/// By default, the builder uses Open Sans when bundled fonts are compiled in. It starts with an
/// empty font database otherwise. System fonts are opt-in.
///
/// ```
/// use laravel_rust_og_image::OgRendererBuilder;
/// let renderer = OgRendererBuilder::default().build()?;
/// # let _ = renderer;
/// # Ok::<(), laravel_rust_og_image::OgImageError>(())
/// ```
pub struct OgRendererBuilder {
    #[cfg(feature = "bundled-fonts")]
    use_bundled_fonts: bool,
    use_system_fonts: bool,
    font_data: Vec<Vec<u8>>,
    sans_serif: Option<String>,
    monospace: Option<String>,
    serif: Option<String>,
    limits: Dimensions,
    #[cfg(feature = "laravel")]
    cache_control: HeaderValue,
}

impl Default for OgRendererBuilder {
    fn default() -> Self {
        Self {
            #[cfg(feature = "bundled-fonts")]
            use_bundled_fonts: true,
            use_system_fonts: false,
            font_data: Vec::new(),
            sans_serif: None,
            monospace: None,
            serif: None,
            limits: Dimensions::default(),
            #[cfg(feature = "laravel")]
            cache_control: default_cache_control(),
        }
    }
}

impl OgRendererBuilder {
    /// Enable or disable the bundled Open Sans faces. They are enabled by default.
    ///
    /// ```
    /// use laravel_rust_og_image::OgRenderer;
    /// let renderer = OgRenderer::builder().with_bundled_fonts(false).build()?;
    /// # let _ = renderer;
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    #[cfg(feature = "bundled-fonts")]
    pub fn with_bundled_fonts(mut self, enabled: bool) -> Self {
        self.use_bundled_fonts = enabled;
        self
    }

    /// Add TTF or OTF data. The builder checks for readable font faces when built.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgImageError, OgRenderer};
    /// let result = OgRenderer::builder().with_font_data(b"invalid font".to_vec()).build();
    /// assert!(matches!(result, Err(OgImageError::InvalidFontData)));
    /// ```
    pub fn with_font_data(mut self, data: impl Into<Vec<u8>>) -> Self {
        self.font_data.push(data.into());
        self
    }

    /// Search the host's system font directories when building the renderer.
    ///
    /// ```
    /// let builder = laravel_rust_og_image::OgRenderer::builder().with_system_fonts();
    /// # let _ = builder;
    /// ```
    pub fn with_system_fonts(mut self) -> Self {
        self.use_system_fonts = true;
        self
    }

    /// Set the family used for the SVG generic `sans-serif` family and unspecified text.
    ///
    /// ```
    /// let builder = laravel_rust_og_image::OgRenderer::builder().with_sans_serif_family("Inter");
    /// # let _ = builder;
    /// ```
    pub fn with_sans_serif_family(mut self, family: impl Into<String>) -> Self {
        self.sans_serif = Some(family.into());
        self
    }

    /// Set the family used for the SVG generic `monospace` family.
    ///
    /// ```
    /// let builder = laravel_rust_og_image::OgRenderer::builder().with_monospace_family("Fira Mono");
    /// # let _ = builder;
    /// ```
    pub fn with_monospace_family(mut self, family: impl Into<String>) -> Self {
        self.monospace = Some(family.into());
        self
    }

    /// Set the family used for the SVG generic `serif` family.
    ///
    /// ```
    /// let builder = laravel_rust_og_image::OgRenderer::builder().with_serif_family("Source Serif 4");
    /// # let _ = builder;
    /// ```
    pub fn with_serif_family(mut self, family: impl Into<String>) -> Self {
        self.serif = Some(family.into());
        self
    }

    /// Set the maximum width and height in pixels. Each defaults to 4096.
    ///
    /// The output also has a fixed limit of 16,777,216 pixels. The builder rejects zero limits.
    ///
    /// ```
    /// let result = laravel_rust_og_image::OgRenderer::builder().with_max_dimensions(800, 600).build();
    /// assert!(result.is_ok());
    /// ```
    pub fn with_max_dimensions(mut self, width: u32, height: u32) -> Self {
        self.limits = Dimensions { width, height };
        self
    }

    /// Set the Cache-Control header on successful image responses. The default is
    /// `public, max-age=3600`.
    ///
    /// ```
    /// let renderer = laravel_rust_og_image::OgRenderer::builder()
    ///     .with_cache_control("private, no-store")?.build()?;
    /// # let _ = renderer;
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    #[cfg(feature = "laravel")]
    pub fn with_cache_control(mut self, value: impl AsRef<str>) -> Result<Self, OgImageError> {
        self.cache_control =
            HeaderValue::from_str(value.as_ref()).map_err(|_| OgImageError::InvalidCacheControl)?;
        Ok(self)
    }

    /// Build a renderer and load additional font sources, if configured.
    ///
    /// With bundled fonts, omitted generic families use Open Sans. Otherwise, omitted families
    /// use the first loaded family when one is available. An empty database can render SVG shapes
    /// and backgrounds. Load fonts to rasterize text.
    ///
    /// ```
    /// assert!(laravel_rust_og_image::OgRenderer::builder().build().is_ok());
    /// ```
    pub fn build(self) -> Result<OgRenderer, OgImageError> {
        if self.limits.width == 0 || self.limits.height == 0 {
            return Err(OgImageError::InvalidDimensions);
        }

        let limits = self.limits;
        #[cfg(feature = "laravel")]
        let cache_control = self.cache_control.clone();

        Ok(OgRenderer {
            fonts: self.build_fonts()?,
            limits,
            #[cfg(feature = "laravel")]
            cache_control,
        })
    }

    fn build_fonts(self) -> Result<Arc<fontdb::Database>, OgImageError> {
        let mut fonts = Arc::new(fontdb::Database::new());
        #[cfg(feature = "bundled-fonts")]
        if self.use_bundled_fonts {
            fonts = Arc::clone(bundled_fonts());
            if !self.use_system_fonts
                && self.font_data.is_empty()
                && self.sans_serif.is_none()
                && self.monospace.is_none()
                && self.serif.is_none()
            {
                return Ok(fonts);
            }
        }

        let db = Arc::make_mut(&mut fonts);
        for data in self.font_data {
            let ids = db.load_font_source(fontdb::Source::Binary(Arc::new(data)));
            if ids.is_empty() {
                return Err(OgImageError::InvalidFontData);
            }
        }
        if self.use_system_fonts {
            db.load_system_fonts();
        }

        let fallback = db
            .faces()
            .find_map(|face| face.families.first())
            .map(|(name, _)| name.clone());
        if let Some(family) = self.sans_serif.or_else(|| fallback.clone()) {
            db.set_sans_serif_family(family);
        }
        if let Some(family) = self.monospace.or_else(|| fallback.clone()) {
            db.set_monospace_family(family);
        }
        if let Some(family) = self.serif.or(fallback) {
            db.set_serif_family(family);
        }
        Ok(fonts)
    }
}

#[cfg(feature = "bundled-fonts")]
fn bundled_fonts() -> &'static Arc<fontdb::Database> {
    static FONTS: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    FONTS.get_or_init(|| {
        let mut db = fontdb::Database::new();
        for bytes in [
            include_bytes!("../assets/fonts/OpenSans-Regular.ttf").as_slice(),
            include_bytes!("../assets/fonts/OpenSans-Bold.ttf").as_slice(),
        ] {
            db.load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
        }
        db.set_sans_serif_family(BUNDLED_FAMILY);
        db.set_serif_family(BUNDLED_FAMILY);
        db.set_monospace_family(BUNDLED_FAMILY);
        Arc::new(db)
    })
}

#[cfg(feature = "laravel")]
fn default_cache_control() -> HeaderValue {
    HeaderValue::from_static("public, max-age=3600")
}

#[cfg(all(test, feature = "bundled-fonts"))]
mod tests {
    use super::*;

    #[test]
    fn default_renderers_share_the_same_regular_and_bold_faces_across_renders() {
        let first = OgRenderer::new();
        let second = OgRenderer::builder().build().unwrap();
        let independent = OgRenderer::default();
        assert!(Arc::ptr_eq(&first.fonts, &first.clone().fonts));
        assert!(Arc::ptr_eq(&first.fonts, &second.fonts));
        assert!(Arc::ptr_eq(&first.fonts, &independent.fonts));
        for weight in [fontdb::Weight::NORMAL, fontdb::Weight::BOLD] {
            let id = first.fonts.query(&fontdb::Query {
                families: &[fontdb::Family::SansSerif],
                weight,
                ..fontdb::Query::default()
            });
            assert_eq!(first.fonts.face(id.unwrap()).unwrap().weight, weight);
        }

        let card = OgCard::new("Cached text").dimensions(120, 63);
        assert_eq!(
            first.render_png(&card).unwrap(),
            second.render_png(&card).unwrap()
        );
        assert!(Arc::ptr_eq(&first.fonts, bundled_fonts()));
    }
}
