use crate::api::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use arch::{Arch, Linter};
use axum::extract::State;
use host::{Report, Trust};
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
async fn read(State(state): State<Arc<AppState>>) -> Reply<Report> {
    json(state, Work::Serial, |state| {
        let arch = Arch::open(&state.directory, &state.cache)?;
        Linter::locked(&arch)?.check(Trust::Nothing)
    })
    .await
}
