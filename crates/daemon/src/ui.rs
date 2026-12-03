//! The web UI: the built Svelte app (`ui/dist`). Debug builds read it from disk on each request,
//! so `bun run build` shows up without rebuilding the daemon; release builds embed it.

use axum::http::{StatusCode, Uri, header};
use axum::response::{Html, IntoResponse, Response};

#[derive(rust_embed::Embed)]
#[folder = "../../ui/dist"]
#[allow_missing = true]
struct Assets;

const NOT_BUILT: &str = "<!doctype html><meta charset=utf-8><title>monism</title>\
<body style=\"background:#111318;color:#d6d8de;font:14px ui-monospace,monospace;padding:32px\">\
<p>The web UI isn't built. Run <code>bun install &amp;&amp; bun run build</code> in <code>ui/</code>.</p>";

pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    if path.starts_with("v1/") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let path = if path.is_empty() { "index.html" } else { path };
    // Paths without an extension are the app's own routes: serve the app.
    let app_route = path == "index.html" || !path.rsplit('/').next().unwrap_or_default().contains('.');
    let file = Assets::get(path)
        .map(|f| (path, f))
        .or_else(|| app_route.then(|| Assets::get("index.html").map(|f| ("index.html", f))).flatten());
    match file {
        Some((served, file)) => {
            let mime = mime_guess::from_path(served).first_or_octet_stream();
            // Vite puts a content hash in every asset's name; only the page itself may change.
            let cache = if served.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
            ([(header::CONTENT_TYPE, mime.as_ref()), (header::CACHE_CONTROL, cache)], file.data).into_response()
        }
        None if app_route => (StatusCode::NOT_FOUND, Html(NOT_BUILT)).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
