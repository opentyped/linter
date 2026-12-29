//! The overview reads completed operations without scheduling project checks.
use crate::api::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::{Path, State, rejection::PathRejection};
use serde::Serialize;
use std::sync::Arc;
use store::logs::{self, Entry};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list)).routes(routes!(read))
}

#[derive(Serialize, ToSchema)]
#[schema(as = LogsListResponse)]
struct ListResponse(Vec<Entry>);

#[derive(Serialize, ToSchema)]
#[schema(as = LogsReadResponse)]
struct ReadResponse(Vec<Entry>);

/// Newest 50 project operations. Reading activity generates no new events.
#[utoipa::path(
    get, path = "/api/logs", operation_id = "listLogs",
    responses((status = 200, body = ListResponse), Error)
)]
async fn list(State(state): State<Arc<AppState>>) -> Reply<ListResponse> {
    json(state, Work::Read, |state| logs::list(&state.directory, None).map(ListResponse)).await
}

/// Continue with operations older than the last visible cursor.
#[utoipa::path(
    get, path = "/api/logs/before/{id}", operation_id = "listOlderLogs",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(
    State(state): State<Arc<AppState>>,
    cursor: Result<Path<i64>, PathRejection>,
) -> Reply<ReadResponse> {
    let Ok(Path(id @ 1..)) = cursor else {
        return Err(Error(
            ::error::Error::invalid_argument("Expected a positive log cursor").at("id"),
        ));
    };
    json(state, Work::Read, move |state| logs::list(&state.directory, Some(id)).map(ReadResponse))
        .await
}
