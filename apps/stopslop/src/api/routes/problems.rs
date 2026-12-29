use crate::api::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use arch::Arch;
use axum::{
    extract::State,
    http::{HeaderMap, header::CACHE_CONTROL},
};
use host::Report;
use std::sync::Arc;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read))
}

#[utoipa::path(
    get, path = "/problems.json",
    operation_id = "getProblems",
    responses((status = 200, body = Report), Error)
)]
async fn read(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Reply<Report> {
    let reuse = headers.get(CACHE_CONTROL).is_some_and(|value| value == "max-age=60");
    json(state, Work::Check, move |state| {
        let arch = Arch::open(&state.directory, &state.cache)?;
        state.checks.run(&arch, reuse)
    })
    .await
}
