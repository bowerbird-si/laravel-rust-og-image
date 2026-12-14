//! Generate a PNG card and print its dimensions and size.
use laravel_rust_og_image::{OgCard, OgImageError, OgRenderer};

fn main() -> Result<(), OgImageError> {
    let card = OgCard::new("Release notes")
        .eyebrow("Product updates")
        .subtitle("See what changed this week")
        .footer("Documentation");
    let png = OgRenderer::new().render_png(&card)?;
    println!("{} × {} pixels, {} bytes", card.width, card.height, png.len());
    Ok(())
}
