//! In-process `NetProvider` implementations.
//!
//! blitz-dom routes every external resource (fonts, images, stylesheets,
//! `<img>` sources, `@font-face` URLs) through a `NetProvider`. The default
//! `DummyNetProvider` is a no-op, which silently drops every embedded asset.
//!
//! `DataUrlNetProvider` resolves `data:` URIs in-process — no real network
//! I/O — so HTML documents that embed assets inline (base64 fonts, base64
//! images) render correctly.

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
