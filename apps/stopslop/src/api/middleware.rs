//! Apply local access policy before routing, including static files and unknown paths.
use super::error::Error;
use ::error::Error as Failure;
use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use mime_guess::mime::APPLICATION_JSON;

pub(super) async fn local(State(port): State<u16>, mut request: Request, next: Next) -> Response {
    let mut response = match target(&request, port) {
        Ok(uri) => {
            *request.uri_mut() = uri;
            next.run(request).await
        }
        Err(error) => error.into_response(),
    };
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
}

fn target(request: &Request, port: u16) -> Result<Uri, Error> {
    if !local_origin(request.headers(), port) || !allowed(request) {
        return Err(Error(Failure::permission_denied("this page is for this machine")));
    }
    let uri = request.uri();
    let mut path = uri.path();
    // Old clients sometimes repeated the prefix. Only the last one selects a resource.
    while let Some(rest) = path.strip_prefix("/api/").filter(|p| p.starts_with("/api/")) {
        path = rest;
    }
    // A query must never silently turn a miss into a write.
    let path = match uri.query() {
        Some(query) if request.method() == Method::GET && path == "/api/annotations" => {
            format!("{path}?{query}")
        }
        Some(query) => format!("{path}%3F{query}"),
        None => path.to_owned(),
    };
    path.parse().map_err(|cause| {
        Error(
            Failure::invalid_argument("invalid request target")
                .field("path", "invalid request target")
                .caused_by(cause),
        )
    })
}

fn local_origin(headers: &HeaderMap, port: u16) -> bool {
    let Some(host) = value(headers, header::HOST) else { return false };
    if host != format!("localhost:{port}") && host != format!("127.0.0.1:{port}") {
        return false;
    }
    let expected = format!("http://{host}");
    headers.get_all(header::ORIGIN).iter().all(|origin| origin == expected.as_str())
}

fn allowed(request: &Request) -> bool {
    let headers = request.headers();
    request.method() == Method::GET
        || (request.uri().path().starts_with("/api/")
            && matches!(*request.method(), Method::POST | Method::PUT | Method::DELETE)
            && value(headers, header::CONTENT_TYPE).and_then(|v| v.split(';').next())
                == Some(APPLICATION_JSON.as_ref()))
}

fn value(headers: &HeaderMap, name: header::HeaderName) -> Option<&str> {
    headers.get(name)?.to_str().ok()
}
