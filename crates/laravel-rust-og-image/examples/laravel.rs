//! Serve a PNG card at GET /og/{title}.
use std::process::ExitCode;

use laravel::{Application, axum::extract::Path};
use laravel_rust_og_image::OgCard;

fn main() -> ExitCode {
    Application::configure()
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/og/{title}", |Path(title): Path<String>| async move {
                    OgCard::new(title).eyebrow("Documentation").to_png_response()
                });
            });
        })
        .run()
}
