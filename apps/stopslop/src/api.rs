//! Register each operation once for both the local server and the CLI export.
mod assets;
mod error;
mod extract;
mod middleware;
mod reply;
#[cfg(test)]
mod requests;
mod routes;
mod state;

use anyhow::Result;
use axum::{Router, http::Uri, middleware::from_fn_with_state, response::Response};
use download::Cache;
use error::Error;
use extract::Payload;
use state::AppState;
use std::{path::PathBuf, sync::Arc};
use utoipa::openapi::{Info, OpenApi};

fn assemble() -> (Router<Arc<AppState>>, OpenApi) {
    let (router, mut document) = routes::all().split_for_parts();
    document.merge(<Error as utoipa::OpenApi>::openapi());
    document
        .extensions
        .get_or_insert_default()
        .insert("x-error-statuses".into(), Error::statuses());
    document.info = Info::new("Stopslop", clap::crate_version!());
    document.info.description = Some(
        concat!(
            "Local project only. Host must match the loopback server and Origin, if present, ",
            "must match Host. Writes require application/json (maximum 2 MiB)."
        )
        .into(),
    );
    // Axum denotes a raw multi-segment parameter with a star; OpenAPI uses the bare name.
    document.paths.paths = document
        .paths
        .paths
        .into_iter()
        .map(|(path, item)| (path.replace("{*", "{"), item))
        .collect();
    (router, document)
}

pub(crate) fn openapi() -> OpenApi {
    assemble().1
}

pub(super) fn router(directory: PathBuf, cache: Cache, port: u16) -> Result<Router> {
    let (router, document) = assemble();
    let state = Arc::new(AppState::new(directory, cache, serde_json::to_string(&document)?));
    let inner = router.fallback(missing).method_not_allowed_fallback(missing).with_state(state);
    Ok(Router::new().fallback_service(inner).layer(from_fn_with_state(port, middleware::local)))
}

async fn missing(uri: Uri, _: Payload) -> Result<Response, Error> {
    if uri.path().starts_with("/api/") {
        Err(Error::unknown())
    } else {
        Ok(assets::asset(uri.path()))
    }
}
