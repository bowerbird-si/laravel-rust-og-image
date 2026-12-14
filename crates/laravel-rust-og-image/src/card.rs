#[cfg(feature = "bundled-fonts")]
use crate::OgRenderer;
use crate::renderer::Dimensions;
use crate::{DefaultTemplate, OgImageError, OgTemplate};

/// The content, colors, and output dimensions of an Open Graph card.
///
/// ```
/// use laravel_rust_og_image::OgCard;
/// let card = OgCard::new("Release notes").eyebrow("Updates");
/// assert_eq!((card.width, card.height), (1200, 630));
/// ```
#[derive(Clone, Debug)]
pub struct OgCard {
    /// Main heading.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgCard::new("Update").title, "Update");
    /// ```
    pub title: String,

    /// Short label above the heading.
    ///
    /// ```
    /// let card = laravel_rust_og_image::OgCard::new("Update").eyebrow("News");
    /// assert_eq!(card.eyebrow.as_deref(), Some("News"));
    /// ```
    pub eyebrow: Option<String>,

    /// Supporting copy below the heading.
    ///
    /// ```
    /// let card = laravel_rust_og_image::OgCard::new("Update").subtitle("This week");
    /// assert_eq!(card.subtitle.as_deref(), Some("This week"));
    /// ```
    pub subtitle: Option<String>,

    /// Short line near the bottom of the card.
    ///
    /// ```
    /// let card = laravel_rust_og_image::OgCard::new("Update").footer("Documentation");
    /// assert_eq!(card.footer.as_deref(), Some("Documentation"));
    /// ```
    pub footer: Option<String>,

    /// Output width in pixels.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgCard::new("Update").width, 1200);
    /// ```
    pub width: u32,

    /// Output height in pixels.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgCard::new("Update").height, 630);
    /// ```
    pub height: u32,

    /// The palette available to SVG templates.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgCard::new("Update").theme.accent_hex(), "#38bdf8");
    /// ```
    pub theme: OgTheme,
}

impl OgCard {
    /// Create a 1200 × 630 card with the dark theme and no optional text.
    ///
    /// ```
    /// assert!(laravel_rust_og_image::OgCard::new("Update").eyebrow.is_none());
    /// ```
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            eyebrow: None,
            subtitle: None,
            footer: None,
            width: 1200,
            height: 630,
            theme: OgTheme::default(),
        }
    }

    /// Set the label above the title.
    ///
    /// ```
    /// let card = laravel_rust_og_image::OgCard::new("Update").eyebrow("News");
    /// assert_eq!(card.eyebrow.as_deref(), Some("News"));
    /// ```
    pub fn eyebrow(mut self, value: impl Into<String>) -> Self {
        self.eyebrow = Some(value.into());
        self
    }

    /// Set the text below the title.
    ///
    /// ```
    /// let card = laravel_rust_og_image::OgCard::new("Update").subtitle("This week");
    /// assert_eq!(card.subtitle.as_deref(), Some("This week"));
    /// ```
    pub fn subtitle(mut self, value: impl Into<String>) -> Self {
        self.subtitle = Some(value.into());
        self
    }

    /// Set the footer text.
    ///
    /// ```
    /// let card = laravel_rust_og_image::OgCard::new("Update").footer("Documentation");
    /// assert_eq!(card.footer.as_deref(), Some("Documentation"));
    /// ```
    pub fn footer(mut self, value: impl Into<String>) -> Self {
        self.footer = Some(value.into());
        self
    }

    /// Set output dimensions. The renderer validates these when used.
    ///
    /// ```
    /// let card = laravel_rust_og_image::OgCard::new("Update").dimensions(600, 315);
    /// assert_eq!((card.width, card.height), (600, 315));
    /// ```
    pub fn dimensions(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Set the card's palette.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgCard, OgTheme};
    /// let card = OgCard::new("Update").theme(OgTheme::light());
    /// assert_eq!(card.theme.background_start_hex(), "#f8fafc");
    /// ```
    pub fn theme(mut self, theme: OgTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Generate SVG with the default template and dimension limits.
    ///
    /// ```
    /// let svg = laravel_rust_og_image::OgCard::new("Update").render_svg()?;
    /// assert!(svg.contains("Update"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn render_svg(&self) -> Result<String, OgImageError> {
        Dimensions::default().validate(self.width, self.height)?;
        DefaultTemplate.render_svg(self)
    }

    /// Render PNG using the cached bundled font database and default template.
    ///
    /// ```
    /// let png = laravel_rust_og_image::OgCard::new("Update").dimensions(120, 63).render_png()?;
    /// assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    #[cfg(feature = "bundled-fonts")]
    pub fn render_png(&self) -> Result<Vec<u8>, OgImageError> {
        OgRenderer::new().render_png(self)
    }
}

/// A five-color palette for the default template. The default is the dark palette.
///
/// ```
/// use laravel_rust_og_image::OgTheme;
/// let theme = OgTheme::light().accent("#268")?;
/// assert_eq!(theme.accent_hex(), "#268");
/// # Ok::<(), laravel_rust_og_image::OgImageError>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OgTheme {
    background_start: String,
    background_end: String,
    title: String,
    muted: String,
    accent: String,
}

impl Default for OgTheme {
    fn default() -> Self {
        Self::dark()
    }
}

impl OgTheme {
    /// Slate gradient with a light foreground and sky-blue accent.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgTheme::dark().accent_hex(), "#38bdf8");
    /// ```
    pub fn dark() -> Self {
        Self::from_palette(["#0f172a", "#1e293b", "#f8fafc", "#cbd5e1", "#38bdf8"])
    }

    /// Pale slate gradient with a dark foreground and indigo accent.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgTheme::light().accent_hex(), "#4338ca");
    /// ```
    pub fn light() -> Self {
        Self::from_palette(["#f8fafc", "#e2e8f0", "#0f172a", "#475569", "#4338ca"])
    }

    fn from_palette([start, end, title, muted, accent]: [&str; 5]) -> Self {
        Self {
            background_start: start.to_owned(),
            background_end: end.to_owned(),
            title: title.to_owned(),
            muted: muted.to_owned(),
            accent: accent.to_owned(),
        }
    }

    /// Set the start of the background gradient using `#RGB` or `#RRGGBB`.
    ///
    /// ```
    /// let theme = laravel_rust_og_image::OgTheme::dark().background_start("#123")?;
    /// assert_eq!(theme.background_start_hex(), "#123");
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn background_start(mut self, hex: impl Into<String>) -> Result<Self, OgImageError> {
        self.background_start = validate_hex(hex.into())?;
        Ok(self)
    }

    /// Set the end of the background gradient using `#RGB` or `#RRGGBB`.
    ///
    /// ```
    /// let theme = laravel_rust_og_image::OgTheme::dark().background_end("#234567")?;
    /// assert_eq!(theme.background_end_hex(), "#234567");
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn background_end(mut self, hex: impl Into<String>) -> Result<Self, OgImageError> {
        self.background_end = validate_hex(hex.into())?;
        Ok(self)
    }

    /// Set the title color using `#RGB` or `#RRGGBB`.
    ///
    /// ```
    /// let theme = laravel_rust_og_image::OgTheme::dark().title_color("#FFF")?;
    /// assert_eq!(theme.title_hex(), "#FFF");
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn title_color(mut self, hex: impl Into<String>) -> Result<Self, OgImageError> {
        self.title = validate_hex(hex.into())?;
        Ok(self)
    }

    /// Set the subtitle and footer color using `#RGB` or `#RRGGBB`.
    ///
    /// ```
    /// let theme = laravel_rust_og_image::OgTheme::dark().muted_color("#ddd")?;
    /// assert_eq!(theme.muted_hex(), "#ddd");
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn muted_color(mut self, hex: impl Into<String>) -> Result<Self, OgImageError> {
        self.muted = validate_hex(hex.into())?;
        Ok(self)
    }

    /// Set the accent color using `#RGB` or `#RRGGBB`.
    ///
    /// ```
    /// let theme = laravel_rust_og_image::OgTheme::dark().accent("#abc123")?;
    /// assert_eq!(theme.accent_hex(), "#abc123");
    /// # Ok::<(), laravel_rust_og_image::OgImageError>(())
    /// ```
    pub fn accent(mut self, hex: impl Into<String>) -> Result<Self, OgImageError> {
        self.accent = validate_hex(hex.into())?;
        Ok(self)
    }

    /// Return the starting background color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgTheme::dark().background_start_hex(), "#0f172a");
    /// ```
    pub fn background_start_hex(&self) -> &str {
        &self.background_start
    }

    /// Return the ending background color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgTheme::dark().background_end_hex(), "#1e293b");
    /// ```
    pub fn background_end_hex(&self) -> &str {
        &self.background_end
    }

    /// Return the heading color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgTheme::dark().title_hex(), "#f8fafc");
    /// ```
    pub fn title_hex(&self) -> &str {
        &self.title
    }

    /// Return the secondary text color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgTheme::dark().muted_hex(), "#cbd5e1");
    /// ```
    pub fn muted_hex(&self) -> &str {
        &self.muted
    }

    /// Return the accent color.
    ///
    /// ```
    /// assert_eq!(laravel_rust_og_image::OgTheme::dark().accent_hex(), "#38bdf8");
    /// ```
    pub fn accent_hex(&self) -> &str {
        &self.accent
    }
}

fn validate_hex(hex: String) -> Result<String, OgImageError> {
    if let Some(digits) = hex.strip_prefix('#')
        && matches!(digits.len(), 3 | 6)
        && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Ok(hex);
    }

    Err(OgImageError::InvalidColor(hex))
}
