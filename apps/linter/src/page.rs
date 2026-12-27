//! A page on this machine that shows a codebase: its files, how they depend and cluster, and what is
//! wrong with them. Each load looks at the code anew. The same operations serve JSON and describe the UI contract.

mod api;
mod assets;

use anyhow::Result;
pub(crate) use api::openapi;
use download::Cache;
use error::Error;
use std::{
    io::{Error as IoError, ErrorKind, stdout},
    net::Ipv4Addr,
    path::Path,
};
use tokio::net::TcpListener;

pub(crate) fn serve(directory: &Path, cache: &Cache, port: u16) -> Result<()> {
    let root = workflow::root(directory)?;
    tokio::runtime::Builder::new_current_thread().enable_all().build()?.block_on(async {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|cause| bind_error(port, cause))?;
        let port = listener.local_addr()?.port();
        let router = api::router(root, cache.clone(), port)?;
        io::line(&mut stdout(), &format!("http://localhost:{port}"))?;
        axum::serve(listener, router).await?;
        Ok(())
    })
}

fn bind_error(port: u16, cause: IoError) -> Error {
    match cause.kind() {
        ErrorKind::AddrInUse if port != 0 => Error::unavailable(format!(
            "port {port} is in use. Run `linter ui --port 0` to choose a free port"
        )),
        ErrorKind::PermissionDenied => {
            Error::permission_denied(format!("permission denied opening UI port {port}"))
        }
        _ => Error::unavailable(format!("cannot start the local UI on port {port}")),
    }
    .caused_by(cause)
}

#[cfg(test)]
mod requests {
    use super::api;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use http_body_util::BodyExt as _;
    use tower::ServiceExt as _;

    #[tokio::test]
    async fn body_read_errors_keep_private_causes_out_of_the_response() -> anyhow::Result<()> {
        let app = api::router(".".into(), download::Cache::locate()?, 4600)?;
        let body = Body::from("{}")
            .with_trailers(async { Some(Err(axum::Error::new("private transport failure"))) });
        let request = Request::post("/api/tools/missing")
            .header("host", "localhost:4600")
            .header("content-type", "application/json")
            .body(Body::new(body))?;
        let response = app.oneshot(request).await?;
        assert_eq!(response.status(), 500);
        let bytes = to_bytes(response.into_body(), 1024).await?;
        let error: serde_json::Value = serde_json::from_slice(&bytes)?;
        assert_eq!(error, serde_json::json!({"kind":"internal","message":"internal error"}));
        Ok(())
    }

    #[tokio::test]
    async fn writes_require_json_and_limit_bytes_before_lookup() -> anyhow::Result<()> {
        let app = api::router(".".into(), download::Cache::locate()?, 4600)?;
        let post = || Request::post("/api/tools/missing").header("host", "localhost:4600");
        let denied = app.clone().oneshot(post().body(Body::empty())?).await?;
        assert_eq!(denied.status(), 403);
        assert_eq!(denied.headers()["cache-control"], "no-store");
        let limit = 2 * 1024 * 1024;
        let data = format!("{{}}{}", " ".repeat(limit - 1));
        for (body, status, expected) in
            [(&data[..limit], 404, "tool unavailable"), (&data[..], 400, "request exceeds 2 MiB")]
        {
            let request = post()
                .header("content-type", "application/json")
                .body(Body::from(body.to_owned()))?;
            let response = app.clone().oneshot(request).await?;
            assert_eq!(response.status(), status);
            let bytes = to_bytes(response.into_body(), 1024).await?;
            let error: serde_json::Value = serde_json::from_slice(&bytes)?;
            assert_eq!(error["kind"], if status == 400 { "invalid_argument" } else { "not_found" });
            assert_eq!(error["message"], expected);
        }
        Ok(())
    }

    #[tokio::test]
    async fn rejection_precedes_body_parsing_and_unknown_routes() -> anyhow::Result<()> {
        let app = api::router(".".into(), download::Cache::locate()?, 4600)?;
        for (method, path, body, status, expected) in [
            ("HEAD", "/api/tools", "", 403, ""),
            ("GET", "/api/run/start", "", 404, "unknown API route"),
            ("POST", "/api/missing", "{", 400, "EOF while parsing an object"),
            ("POST", "/api//api/tools/absent", "{}", 404, "tool unavailable"),
            ("POST", "/api/tools/missing", "", 400, "EOF while parsing a value"),
            ("GET", "/api/tools?other", "", 404, "unknown API route"),
            ("GET", "/missing", "", 404, "not here"),
        ] {
            let request = Request::builder()
                .method(method)
                .uri(path)
                .header("host", "127.0.0.1:4600")
                .header("content-type", "application/json; charset=utf-8")
                .body(Body::from(body))?;
            let response = app.clone().oneshot(request).await?;
            assert_eq!(response.status(), status, "{method} {path}");
            assert_eq!(response.headers()["x-frame-options"], "DENY");
            assert_eq!(response.headers()["x-content-type-options"], "nosniff");
            let bytes = to_bytes(response.into_body(), 1024).await?;
            if path.starts_with("/api/") && method != "HEAD" {
                let value: serde_json::Value = serde_json::from_slice(&bytes)?;
                assert!(
                    value["message"].as_str().is_some_and(|s| s.starts_with(expected)),
                    "{value}"
                );
            } else if method != "HEAD" {
                assert!(bytes.starts_with(expected.as_bytes()), "{method} {path}: {bytes:?}");
            }
        }
        Ok(())
    }
}
