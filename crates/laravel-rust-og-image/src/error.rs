use resvg::usvg;

/// An error while configuring a renderer, generating SVG, or encoding PNG.
///
/// ```
/// use laravel_rust_og_image::{OgCard, OgImageError};
///
/// let result = OgCard::new("Title").dimensions(0, 630).render_svg();
/// assert!(matches!(result, Err(OgImageError::InvalidDimensions)));
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum OgImageError {
    /// A dimension or configured dimension limit was zero, or the SVG had no valid size.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgImageError, OgRenderer};
    /// assert!(matches!(
    ///     OgRenderer::builder().with_max_dimensions(0, 1).build(),
    ///     Err(OgImageError::InvalidDimensions)
    /// ));
    /// ```
    #[error("image dimensions and dimension limits must be positive")]
    InvalidDimensions,

    /// The dimensions exceeded a configured axis limit or the 16,777,216-pixel limit.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgCard, OgImageError};
    /// assert!(matches!(
    ///     OgCard::new("Title").dimensions(4097, 630).render_svg(),
    ///     Err(OgImageError::DimensionsTooLarge)
    /// ));
    /// ```
    #[error("image exceeds the configured dimensions or the 16,777,216-pixel limit")]
    DimensionsTooLarge,

    /// A color was outside the supported `#RGB` and `#RRGGBB` formats.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgImageError, OgTheme};
    /// assert!(matches!(OgTheme::dark().accent("blue"), Err(OgImageError::InvalidColor(_))));
    /// ```
    #[error("expected a #RGB or #RRGGBB color, got {0:?}")]
    InvalidColor(String),

    /// A supplied font byte buffer contained no readable font faces.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgImageError, OgRenderer};
    /// assert!(matches!(OgRenderer::builder().with_font_data(vec![]).build(),
    ///     Err(OgImageError::InvalidFontData)));
    /// ```
    #[error("font data contains no readable faces")]
    InvalidFontData,

    /// The requested Cache-Control contained invalid HTTP header bytes.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgImageError, OgRenderer};
    /// assert!(matches!(OgRenderer::builder().with_cache_control("public\nprivate"),
    ///     Err(OgImageError::InvalidCacheControl)));
    /// ```
    #[cfg(feature = "laravel")]
    #[error("invalid Cache-Control header value")]
    InvalidCacheControl,

    /// The SVG parser rejected the input.
    ///
    /// ```
    /// use laravel_rust_og_image::{OgImageError, OgRenderer};
    /// assert!(matches!(OgRenderer::default().rasterize_svg("<svg"),
    ///     Err(OgImageError::SvgParse(_))));
    /// ```
    #[error("could not parse SVG: {0}")]
    SvgParse(#[source] usvg::Error),

    /// The renderer could not allocate or construct the output pixmap.
    ///
    /// ```
    /// use laravel_rust_og_image::OgImageError;
    /// assert_eq!(OgImageError::PixmapAllocation.to_string(), "could not allocate the output pixmap");
    /// ```
    #[error("could not allocate the output pixmap")]
    PixmapAllocation,

    /// The PNG encoder failed.
    ///
    /// ```
    /// use laravel_rust_og_image::OgImageError;
    /// let error = OgImageError::PngEncode(Box::new(std::io::Error::other("encoder failed")));
    /// assert!(error.to_string().contains("encoder failed"));
    /// ```
    #[error("could not encode PNG: {0}")]
    PngEncode(#[source] Box<dyn std::error::Error + Send + Sync>),
}
