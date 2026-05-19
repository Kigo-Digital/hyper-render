// In-process `NetProvider` implementations.
//
// blitz-dom routes every external resource (fonts, images, stylesheets,
// `<img>` sources, `@font-face` URLs) through a `NetProvider`. The default
// `DummyNetProvider` is a no-op, which silently drops every embedded asset.
//
// `DataUrlNetProvider` resolves `data:` URIs in-process — no real network
// I/O — so HTML documents that embed assets inline (base64 fonts, base64
// images) render correctly.

use blitz_traits::net::{Bytes, NetHandler, NetProvider, Request};

/// A `NetProvider` that resolves `data:` URIs synchronously.
///
/// Any non-`data:` URL is ignored (the handler is never called), which means
/// the resource silently fails to load. This is intentional: hyper-render is
/// designed for self-contained HTML documents and does no real network I/O.
pub struct DataUrlNetProvider;

impl NetProvider for DataUrlNetProvider {
    fn fetch(&self, _doc_id: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url_str = request.url.as_str();
        if !url_str.starts_with("data:") {
            return;
        }
        let Ok(data_url) = data_url::DataUrl::process(url_str) else {
            return;
        };
        let Ok((bytes, _fragment)) = data_url.decode_to_vec() else {
            return;
        };
        handler.bytes(url_str.to_string(), Bytes::from(bytes));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_traits::net::Url;
    use std::sync::{Arc, Mutex};

    /// Test double for `NetHandler` that records the single `bytes(...)`
    /// invocation it receives, so tests can assert what the provider passed
    /// downstream (or that nothing was passed at all).
    struct CapturingHandler {
        captured: Arc<Mutex<Option<(String, Bytes)>>>,
    }

    impl NetHandler for CapturingHandler {
        fn bytes(self: Box<Self>, resolved_url: String, bytes: Bytes) {
            *self.captured.lock().unwrap() = Some((resolved_url, bytes));
        }
    }

    fn request_for(url: &str) -> Request {
        Request::get(Url::parse(url).expect("test URL must be valid"))
    }

    fn run(provider: &DataUrlNetProvider, url: &str) -> Option<(String, Bytes)> {
        let captured: Arc<Mutex<Option<(String, Bytes)>>> = Arc::new(Mutex::new(None));
        let handler = Box::new(CapturingHandler {
            captured: Arc::clone(&captured),
        });
        provider.fetch(0, request_for(url), handler);
        let result = captured.lock().unwrap().take();
        result
    }

    #[test]
    fn resolves_base64_data_url() {
        // base64 of "Hello" → SGVsbG8=
        let result = run(&DataUrlNetProvider, "data:text/plain;base64,SGVsbG8=");
        let (resolved_url, bytes) = result.expect("handler must be invoked for a valid data URL");
        assert!(resolved_url.starts_with("data:"));
        assert_eq!(bytes.as_ref(), b"Hello");
    }

    #[test]
    fn resolves_percent_encoded_data_url() {
        let result = run(&DataUrlNetProvider, "data:text/plain,Hello%20World");
        let (_, bytes) = result.expect("handler must be invoked for a valid data URL");
        assert_eq!(bytes.as_ref(), b"Hello World");
    }

    #[test]
    fn ignores_non_data_scheme() {
        // Any non-`data:` URL is a no-op: the handler is never called and
        // the resource silently fails to load. This is the documented
        // contract — hyper-render does no real network I/O.
        let result = run(&DataUrlNetProvider, "https://example.com/font.ttf");
        assert!(
            result.is_none(),
            "handler must not be invoked for non-data URLs"
        );
    }

    #[test]
    fn passes_binary_payload_through_unchanged() {
        // Regression guard: when the payload is base64-encoded arbitrary
        // bytes (the realistic `@font-face` case — a TTF as base64),
        // those bytes must reach the handler verbatim.
        //
        // The base64 below decodes to the 10 bytes shown in `expected` —
        // the first four are an OpenType (`OTTO`) header preamble, with
        // 0xff 0xfe before it to verify high-bit bytes survive the round
        // trip. Precomputed because `data-url` only exposes decoding.
        let url = "data:font/otf;base64,AAEAAP/+T1RUTw==";
        let expected: &[u8] = &[0x00, 0x01, 0x00, 0x00, 0xff, 0xfe, b'O', b'T', b'T', b'O'];

        let (_, bytes) = run(&DataUrlNetProvider, url).expect("handler must be invoked");
        assert_eq!(bytes.as_ref(), expected);
    }
}
