//! Verify image responses from a Laravel 0.3 application router.
#![cfg(feature = "laravel")]

use laravel::axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
    response::Response,
};
use laravel::config::Env;
use laravel::http::StatusCode;
use laravel_rust_og_image::{OgCard, OgImageError, OgRenderer};
use tower::ServiceExt as _;

async fn get(router: &Router, path: &str) -> Result<Response, Box<dyn std::error::Error>> {
    let request = Request::builder().uri(path).body(Body::empty())?;
    Ok(router.clone().oneshot(request).await?)
}

#[tokio::test]
async fn laravel_routes_serve_png_and_svg_with_security_and_cache_headers() {
    let renderer = OgRenderer::builder()
        .with_cache_control("private, max-age=60")
        .unwrap()
        .build()
        .unwrap();
    let router = laravel::Application::configure()
        .replace_env(Env::from_iter([("APP_ENV", "testing")]))
        .with_routing(move |routing, _| {
            routing.routes(move |routes| {
                routes.get("/og.png", || async {
                    OgRenderer::default()
                        .png_response(&OgCard::new("Router test").dimensions(300, 158))
                        .unwrap()
                });
                let svg_renderer = renderer.clone();
                routes.get("/og.svg", move || {
                    let renderer = svg_renderer.clone();
                    async move { renderer.svg_response(&OgCard::new("SVG & routing")).unwrap() }
                });
                routes.get("/custom.png", move || {
                    let renderer = renderer.clone();
                    async move {
                        let template = |_: &OgCard| {
                            Ok(
                                r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="8"/>"#
                                    .to_owned(),
                            )
                        };
                        renderer
                            .png_response_with_template(&OgCard::new("Custom"), &template)
                            .unwrap()
                    }
                });
            });
        })
        .try_create()
        .unwrap()
        .into_router();

    for (path, dimensions, cache) in [
        ("/og.png", (300u32, 158u32), "public, max-age=3600"),
        ("/custom.png", (16, 8), "private, max-age=60"),
    ] {
        let response = get(&router, path).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()["content-type"], "image/png");
        assert_eq!(response.headers()["cache-control"], cache);
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
        let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
        assert_eq!(&body[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&body[12..16], b"IHDR");
        assert_eq!(&body[16..20], &dimensions.0.to_be_bytes());
        assert_eq!(&body[20..24], &dimensions.1.to_be_bytes());
        assert!(tiny_skia::Pixmap::decode_png(&body).is_ok());
    }

    let response = get(&router, "/og.svg").await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "image/svg+xml; charset=utf-8");
    assert_eq!(response.headers()["cache-control"], "private, max-age=60");
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    assert!(std::str::from_utf8(&body).unwrap().contains("SVG &amp; routing"));
}

#[test]
fn invalid_cache_control_is_rejected() {
    assert!(matches!(
        OgRenderer::builder().with_cache_control("private\r\ncontent-type: text/html"),
        Err(OgImageError::InvalidCacheControl)
    ));
}

#[cfg(feature = "bundled-fonts")]
#[test]
fn card_response_maps_render_errors_to_500() {
    assert_eq!(
        OgCard::new("Invalid").dimensions(0, 1).to_png_response().status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );
}
