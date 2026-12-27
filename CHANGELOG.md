# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-og-image = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-og-image = "0.4"
```

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The requirement lines in the README and the getting-started guide name the current framework version.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-og-image = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-og-image = "0.3"
```

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-og-image = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-og-image = "0.2"
```


## [0.1.0] - 2026-12-14

### Added

- Pure-Rust Open Graph SVG and PNG card generator (`OgCard`, `OgTheme`, `OgRenderer`, `OgRendererBuilder`, `OgImageError`) with neutral dark and light palettes and hex color validation.
- Process-wide cached font database with bundled Apache-2.0 Open Sans Regular and Bold fonts (`bundled-fonts` default feature) plus custom font bytes and opt-in system font loading.
- Pluggable SVG template trait (`OgTemplate`, closure support, `DefaultTemplate` with word wrapping, `escape_xml`) and bounded SVG rasterization that ignores external image `href` references.
- Laravel for Rust 0.3 HTTP response helpers (`png_response`, `png_response_with_template`, `svg_response`, `OgCard::to_png_response`) behind the default `laravel` feature.
