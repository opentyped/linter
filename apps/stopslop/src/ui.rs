//! Serve the embedded React build.
use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use include_dir::{Dir, include_dir};
static PAGE: Dir = include_dir!("$CARGO_MANIFEST_DIR/ui/dist");

pub(super) fn asset(url: &str) -> Response {
    let path = url.trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };
    match PAGE.get_file(path) {
        Some(file) => ([(header::CONTENT_TYPE, kind(path))], file.contents()).into_response(),
        None if path == "index.html" => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "the page is not built: run `npm run build` in apps/stopslop/ui",
        )
            .into_response(),
        None => (StatusCode::NOT_FOUND, "not here").into_response(),
    }
}

/// The media type of the file at `path`, as its extension says: of text, in UTF-8, as the page is written.
fn kind(path: &str) -> String {
    let kind = mime_guess::from_path(path).first_or_octet_stream();
    if kind.type_() == mime_guess::mime::TEXT {
        format!("{kind}; charset=utf-8")
    } else {
        kind.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::kind;

    #[test]
    fn each_file_is_sent_as_what_it_is() {
        assert_eq!(kind("index.html"), "text/html; charset=utf-8");
        assert_eq!(kind("assets/index.js"), "text/javascript; charset=utf-8");
        assert_eq!(kind("assets/icon.svg"), "image/svg+xml");
        assert_eq!(kind("assets/font.woff2"), "font/woff2");
        assert_eq!(kind("assets/unknown.zzz"), "application/octet-stream");
    }
}
