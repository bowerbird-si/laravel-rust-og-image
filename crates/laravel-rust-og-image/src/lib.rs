//! Generate Open Graph cards as SVG or PNG.
//!
//! ```
//! use laravel_rust_og_image::OgCard;
//!
//! let card = OgCard::new("Release notes").subtitle("What changed this week");
//! assert!(card.render_svg()?.contains("Release notes"));
//! # Ok::<(), laravel_rust_og_image::OgImageError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod card;
mod error;
#[cfg(feature = "laravel")]
mod laravel;
mod renderer;
mod template;

pub use card::{OgCard, OgTheme};
pub use error::OgImageError;
pub use renderer::{OgRenderer, OgRendererBuilder};
pub use template::{DefaultTemplate, OgTemplate, escape_xml};

/// The version of this crate.
///
/// ```
/// assert_eq!(laravel_rust_og_image::version(), env!("CARGO_PKG_VERSION"));
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
