// Integration tests for `@font-face` with `data:` URIs.
//
// These are smoke tests confirming that `DataUrlNetProvider` is wired into
// the render pipeline: HTML containing a `<style>@font-face { src: url(data:...) }</style>`
// declaration must render successfully and produce a valid PNG. The embedded
// font payload is intentionally a minimal OpenType preamble — blitz falls
// back to system fonts when the data is not a usable font, so rendering must
// still succeed.

#![cfg(feature = "png")]

use hyper_render::{render, Config};

/// PNG header magic bytes.
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Base64-encoded OpenType (`OTTO`) header preamble. The exact bytes are
/// not load-bearing for the smoke test — blitz must accept the `data:` URL,
/// hand the decoded bytes off to the font stack, and fall back gracefully
/// when the font is not actually loadable, still emitting a valid PNG.
const OTF_BASE64: &str = "AAEAAAAKAIAAAwAgT1RUTw==";

#[test]
fn test_font_face_data_url_renders_to_png() {
    let html = format!(
        r#"
        <html>
        <head>
            <style>
                @font-face {{
                    font-family: 'Embedded';
                    src: url(data:font/otf;base64,{OTF_BASE64}) format('opentype');
                }}
                body {{ font-family: 'Embedded', sans-serif; }}
            </style>
        </head>
        <body>
            <h1>Hello with @font-face</h1>
        </body>
        </html>
        "#
    );

    let config = Config::new().width(400).height(300);
    let result = render(&html, config);

    assert!(
        result.is_ok(),
        "render with @font-face data: URI should succeed: {:?}",
        result.err()
    );

    let bytes = result.unwrap();
    assert!(!bytes.is_empty(), "output should not be empty");
    assert!(
        bytes.starts_with(&PNG_SIGNATURE),
        "output should be valid PNG"
    );
}

#[test]
fn test_no_font_face_renders_to_png() {
    // Control: identical HTML minus the @font-face block must also render.
    // If this test fails alongside the @font-face one, the regression is
    // elsewhere in the render pipeline — not in the data: URL plumbing.
    let html = r#"
        <html>
        <head>
            <style>
                body { font-family: sans-serif; }
            </style>
        </head>
        <body>
            <h1>Hello without @font-face</h1>
        </body>
        </html>
    "#;

    let config = Config::new().width(400).height(300);
    let result = render(html, config);

    assert!(result.is_ok(), "render without @font-face should succeed");

    let bytes = result.unwrap();
    assert!(!bytes.is_empty(), "output should not be empty");
    assert!(
        bytes.starts_with(&PNG_SIGNATURE),
        "output should be valid PNG"
    );
}
