# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-05-11

### Added

- `DataUrlNetProvider` — an in-process `NetProvider` that resolves `data:`
  URIs synchronously for fonts, images, and stylesheets routed through
  blitz-dom. Lifts the previously documented `@font-face` limitation: HTML
  embedding base64 fonts inline now renders correctly. No real network
  I/O is performed; non-`data:` URLs are still ignored.

### Changed

- Bumped `blitz-*` to `=0.3.0-alpha.2` (was `0.2`). Companion bumps:
  `anyrender 0.8`, `anyrender_vello_cpu 0.10`, and the PDF-feature deps
  `krilla 0.7`, `stylo 0.16`, `parley 0.9`. `stylo` MUST match blitz's
  pin: it uses `links = "servo_style_crate"` which enforces a single
  version per dependency graph.
- MSRV is now Rust 1.92, required by the new vello stack.

### Fixed

- `paint_scene` API drift in `src/render/png.rs`: added the `x_offset` /
  `y_offset` arguments introduced in `blitz-paint 0.3`.

### Known Limitations

- No JavaScript support (by design)
- External image loading not yet implemented
- HTML parser may emit warnings for non-standard CSS properties

## [0.1.0] - 2024-01-29

### Added

- Initial release of hyper-render
- PNG rendering via Vello CPU rasterizer
- PDF rendering via Krilla with vector graphics
- HTML/CSS parsing using Blitz (html5ever + Stylo)
- Flexbox and Grid layout support via Taffy
- Configuration options:
  - Viewport dimensions (width, height)
  - Scale factor for HiDPI displays
  - Output format selection (PNG/PDF)
  - Color scheme preference (light/dark)
  - Auto-height detection for content
  - Custom background colors with transparency support
- Feature flags for optional PNG and PDF support
- Comprehensive error handling with descriptive messages
- Configuration validation (dimensions, scale)
- Font embedding in PDF output
- Background color rendering for all elements

### Known Limitations

- No JavaScript support (by design)
- System fonts only (`@font-face` not yet supported)
- External image loading not yet implemented
- HTML parser may emit warnings for non-standard CSS properties
