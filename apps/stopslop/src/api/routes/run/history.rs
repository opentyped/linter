use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::extract::{Path, State, rejection::PathRejection};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Project, Run, RunSummary, Start};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list, create)).routes(routes!(read, delete))
}

pub(super) type Id = Result<Path<i64>, PathRejection>;

pub(super) fn run_id(path: &Id) -> Result<i64, Error> {
    match path {
        Ok(Path(id @ 1..)) => Ok(*id),
        _ => Err(Error(workflow::invalid_run_id("id"))),
    }
}

// The shared commands carry their own IDs. Never act on a different resource than the URL names.
pub(super) fn check_id<T: Copy + PartialEq>(field: &str, path: T, body: T) -> Result<(), Failure> {
    if path != body {
        return Err(Failure::invalid_argument(format!("{field} does not match path"))
            .field(field, "must match the path"));
    }
    Ok(())
}

#[derive(Serialize, ToSchema)]
#[schema(as = RunsListResponse)]
struct ListResponse(Vec<RunSummary>);

/// List run history, newest first.
#[utoipa::path(
    get, path = "/api/runs", operation_id = "listRuns",
    responses((status = 200, body = ListResponse), Error)
)]
async fn list(State(state): State<Arc<AppState>>) -> Reply<ListResponse> {
    json(state, Work::Serial, |state| Project::open(&state.directory)?.runs().map(ListResponse))
        .await
}

/// Each request starts a new run with frozen definitions.
#[utoipa::path(
    post, path = "/api/runs", operation_id = "startRun",
    request_body = Start, responses((status = 200, body = Run), Error)
)]
async fn create(State(state): State<Arc<AppState>>, body: Payload) -> Reply<Run> {
    change(state, "workflow_start", move |state, link| {
        let project = Project::open(&state.directory)?;
        let run = body.decode::<Start>()?.execute(&project)?;
        link.run = Some(run.header.id);
        Ok(run)
    })
    .await
}

/// Read the run's stages, assignments and submissions.
#[utoipa::path(
    get, path = "/api/runs/{id}", operation_id = "getRun",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, body = Run), Error)
)]
async fn read(State(state): State<Arc<AppState>>, path: Id) -> Reply<Run> {
    let id = run_id(&path)?;
    json(state, Work::Serial, move |state| Project::open(&state.directory)?.status(Some(id))).await
}

/// Cancel execution while retaining run history.
#[utoipa::path(
    delete, path = "/api/runs/{id}", operation_id = "cancelRun",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, body = Run), Error)
)]
async fn delete(State(state): State<Arc<AppState>>, path: Id, _: Payload) -> Reply<Run> {
    let id = run_id(&path)?;
    change(state, "workflow_cancel", move |state, link| {
        link.run = Some(id);
        workflow::cancel(&Project::open(&state.directory)?, id)
    })
    .await
}
