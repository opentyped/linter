//! Apply local access policy before routing, including static files and unknown paths.
use super::error::Error;
use ::error::Error as Failure;
use axum::{
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, Method, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use mime_guess::mime::APPLICATION_JSON;

#[derive(Clone)]
pub(super) struct Local {
    pub(super) port: u16,
    pub(super) queries: std::sync::Arc<std::collections::BTreeSet<String>>,
}

pub(super) async fn local(State(policy): State<Local>, request: Request, next: Next) -> Response {
    let uri = request.uri();
    let mut response = if !local_origin(request.headers(), policy.port) || !allowed(&request) {
        Error(Failure::permission_denied("this page is for this machine")).into_response()
    } else if uri.query().is_some()
        && (request.method() != Method::GET || !policy.queries.contains(uri.path()))
    {
        Error::unknown().into_response()
    } else {
        next.run(request).await
    };
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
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
            && matches!(
                *request.method(),
                Method::POST | Method::PUT | Method::PATCH | Method::DELETE
            )
            && value(headers, header::CONTENT_TYPE).and_then(|v| v.split(';').next())
                == Some(APPLICATION_JSON.as_ref()))
}

fn value(headers: &HeaderMap, name: header::HeaderName) -> Option<&str> {
    headers.get(name)?.to_str().ok()
}
