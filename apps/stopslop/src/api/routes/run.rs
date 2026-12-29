use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::{
    extract::{Path, State, rejection::PathRejection},
    http::Method,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Apply, Progress, Project, Start, Update};

/// A frozen checklist and the ordinary updates allowed for its current task.
#[derive(Serialize, ToSchema)]
struct Run {
    #[serde(flatten)]
    checklist: workflow::Run,
    /// Human approval is separate from ordinary progress.
    marks: Vec<Progress>,
    /// Suggested next workflow, based on changes since the last package review.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    next_workflow: Option<String>,
}

impl From<workflow::Run> for Run {
    fn from(mut checklist: workflow::Run) -> Self {
        Self { marks: checklist.marks(), next_workflow: checklist.next_workflow.take(), checklist }
    }
}

pub(super) fn routes() -> Resources {
    let commands = Resources::new()
        .routes(routes!(start))
        .routes(routes!(mark))
        .routes(routes!(apply))
        .fallback(missing);
    Resources::new().nest("/api/run", commands).routes(routes!(list)).routes(routes!(read))
}

#[derive(Serialize, ToSchema)]
#[schema(as = RunSummary)]
struct ListResponse {
    id: i64,
    name: String,
    /// First unfinished assignment status, or complete.
    status: String,
}

/// Newest runs first, without requests, notes or frozen instructions.
#[utoipa::path(
    get, path = "/api/runs",
    operation_id = "listRuns",
    responses((status = 200, body = [ListResponse]), Error)
)]
async fn list(State(state): State<Arc<AppState>>) -> Reply<Vec<ListResponse>> {
    json(state, Work::Serial, |state| {
        let summaries = Project::open(&state.directory)?.runs()?;
        Ok(summaries
            .into_iter()
            .map(|workflow::RunSummary { id, name, status }| ListResponse { id, name, status })
            .collect::<Vec<_>>())
    })
    .await
}

/// Read the saved checklist, including its original task and skill definitions.
#[utoipa::path(
    get, path = "/api/runs/{id}", params(("id" = i64, Path, minimum = 1)),
    operation_id = "getRun",
    responses((status = 200, body = Run), Error)
)]
async fn read(
    State(state): State<Arc<AppState>>,
    path: Result<Path<i64>, PathRejection>,
) -> Reply<Run> {
    let Ok(Path(id @ 1..)) = path else {
        return Err(Error(workflow::invalid_run_id("id")));
    };
    json(state, Work::Serial, move |state| {
        Project::open(&state.directory)?.status(Some(id)).map(Run::from)
    })
    .await
}

async fn missing(
    State(state): State<Arc<AppState>>,
    method: Method,
    _: Payload,
) -> Result<(), Error> {
    if method != Method::POST {
        return Err(Error::unknown());
    }
    state
        .blocking(Work::Serial, |state| -> anyhow::Result<()> {
            Project::open(&state.directory)?;
            anyhow::bail!(Failure::not_found("unknown run command"))
        })
        .await
}

/// Creates a new run each time. Mode defaults to full.
#[utoipa::path(
    post, path = "/start",
    operation_id = "startRun",
    request_body = Start,
    responses((status = 200, body = Run), Error)
)]
async fn start(State(state): State<Arc<AppState>>, body: Payload) -> Reply<Run> {
    change(state, "workflow_start", move |state, link| {
        let mut project = Project::open(&state.directory)?;
        let run = body.decode::<Start>()?.execute(&mut project)?;
        link.run = Some(run.id);
        Ok(Run::from(run))
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = Mark)]
#[serde(deny_unknown_fields)]
struct MarkRequest {
    #[schema(minimum = 1)]
    run: i64,
    /// One-based position from the ready assignments.
    #[schema(minimum = 1)]
    position: usize,
    #[schema(value_type = Progress)]
    status: String,
    /// Required even when setting the status to active.
    note: String,
}

/// Trusted local human channel, including approval. No identity check. Only ready positions can change.
#[utoipa::path(
    post, path = "/mark",
    operation_id = "markRun",
    request_body = MarkRequest,
    responses((status = 200, body = Run), Error)
)]
async fn mark(State(state): State<Arc<AppState>>, body: Payload) -> Reply<Run> {
    change(state, "workflow_mark", move |state, link| {
        let mut project = Project::open(&state.directory)?;
        let MarkRequest { run, position, status, note } = body.decode()?;
        link.run = Some(run);
        link.position = i64::try_from(position).ok();
        project.mark((run, position), Update::LocalMark(&status), note).map(Run::from)
    })
    .await
}

/// Installs an approved specification. Check status before retrying.
#[utoipa::path(
    post, path = "/apply",
    operation_id = "applyRun",
    request_body = Apply,
    responses((status = 200, body = Run), Error)
)]
async fn apply(State(state): State<Arc<AppState>>, body: Payload) -> Reply<Run> {
    change(state, "workflow_apply", move |state, link| {
        let project = Project::open(&state.directory)?;
        let apply = body.decode::<Apply>()?;
        link.run = Some(apply.run);
        let run = apply.execute(&project)?;
        project.status(Some(run)).map(Run::from)
    })
    .await
}
