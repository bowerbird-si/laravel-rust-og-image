# laravel-rust-og-image

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-og-image/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-og-image/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-og-image?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-og-image) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-og-image?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-og-image) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT AND Apache-2.0](https://img.shields.io/badge/licence-MIT%20AND%20Apache--2.0-blue?style=flat)](#status-and-licence) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-og-image/blob/main/crates/laravel-rust-og-image/src/lib.rs) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

Pure-Rust Open Graph SVG and PNG card generator with cached fonts and pluggable templates for Laravel for Rust. Render 1200 × 630 social preview cards in memory without Node.js or headless browsers.

## Quick start

```shellscript
cargo add laravel-rust-og-image
```

```rust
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
```

See the [compiled example](https://github.com/bowerbird-si/laravel-rust-og-image/blob/main/crates/laravel-rust-og-image/examples/quickstart.rs).

## Installation and configuration

The default features are `laravel` (Laravel for Rust 0.5 HTTP response helpers) and `bundled-fonts` (embeds Apache-2.0 Open Sans Regular and Bold in a shared process-wide font cache). Disable default features and pick only what you need, such as `--no-default-features --features bundled-fonts` for framework-free PNG rendering.

Read [Getting started](https://oss.bowerbird.si/og-image/docs/getting-started/) for Laravel routes, themes, custom fonts, and pluggable SVG templates.

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-og-image` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
14 tests (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-go-og-image`](https://github.com/bowerbird-si/laravel-go-og-image): the Go version of this package.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](https://github.com/bowerbird-si/laravel-rust-og-image/blob/main/CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Rasterizes SVG cards in pure Rust with [resvg](https://github.com/linebender/resvg) and [tiny-skia](https://github.com/linebender/tiny-skia). Default bundled fonts are Open Sans Regular and Bold (Apache-2.0); see [NOTICE](NOTICE) and [LICENSES/Apache-2.0.txt](https://github.com/bowerbird-si/laravel-rust-og-image/blob/main/crates/laravel-rust-og-image/LICENSES/Apache-2.0.txt).

## Status and licence

<!-- kit:licence -->
Licence: `MIT AND Apache-2.0`. The [MIT licence](LICENSE) covers the code. See [NOTICE](https://github.com/bowerbird-si/laravel-rust-og-image/blob/main/crates/laravel-rust-og-image/NOTICE) and [LICENSES/](https://github.com/bowerbird-si/laravel-rust-og-image/tree/main/crates/laravel-rust-og-image/LICENSES/) for bundled data.
<!-- /kit:licence -->

Maintenance status: active. Library code is MIT licensed (see [LICENSE](LICENSE)); bundled Open Sans fonts are licensed under Apache-2.0 (see [NOTICE](NOTICE) and [LICENSES/Apache-2.0.txt](https://github.com/bowerbird-si/laravel-rust-og-image/blob/main/crates/laravel-rust-og-image/LICENSES/Apache-2.0.txt)).

Community package, not affiliated with Laravel.
