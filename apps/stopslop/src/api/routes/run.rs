mod approvals;
mod assignments;
mod claims;
mod consolidations;
mod diffs;
mod history;
mod instructions;
mod outputs;
mod submissions;

use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change},
    state::{AppState, Resources},
};
use axum::extract::State;
use history::{Id, check_id, run_id};
use std::sync::Arc;
use utoipa_axum::routes;
use workflow::{Apply, Project, Run};

pub(super) use assignments::ASSIGNMENT;

pub(super) fn routes() -> Resources {
    Resources::new()
        .merge(history::routes())
        .routes(routes!(apply))
        .merge(approvals::routes())
        .merge(assignments::routes())
        .merge(instructions::routes())
        .merge(claims::routes())
        .merge(consolidations::routes())
        .merge(diffs::routes())
        .merge(outputs::routes())
        .merge(submissions::routes())
}

/// Apply the reviewed snapshot without staging. Check run status before retrying.
#[utoipa::path(
    post, path = "/api/runs/{id}/applications", operation_id = "applyRun",
    params(("id" = i64, Path, minimum = 1)),
    request_body = Apply, responses((status = 200, body = Run), Error)
)]
async fn apply(State(state): State<Arc<AppState>>, path: Id, body: Payload) -> Reply<Run> {
    let id = run_id(&path)?;
    change(state, "workflow_apply", move |state, link| {
        let project = Project::open(&state.directory)?;
        let command = body.decode::<Apply>()?;
        check_id("run", id, command.run)?;
        link.run = Some(id);
        command.execute(&project)
    })
    .await
}
