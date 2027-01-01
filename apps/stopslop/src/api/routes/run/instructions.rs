use super::assignments::{Assignment, assignment_id};
use crate::api::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::State;
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::Project;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read))
}

/// Markdown shared with the agent, identified by its exact task occurrence.
#[derive(Serialize, ToSchema)]
#[schema(as = AgentInstructions)]
struct ReadResponse {
    position: usize,
    task: String,
    markdown: String,
}

/// Preview the current agent instructions without claiming or modifying the assignment.
#[utoipa::path(
    get, path = "/api/assignments/{assignment}/instructions", operation_id = "assignmentInstructions",
    params(("assignment" = String, Path)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>, path: Assignment) -> Reply<ReadResponse> {
    let id = assignment_id(path)?;
    json(state, Work::Serial, move |state| {
        let brief = Project::open(&state.directory)?.brief(&id)?;
        Ok(ReadResponse {
            position: brief.current.position,
            task: brief.current.task.id.clone(),
            markdown: toolbox::reply::instructions(&serde_json::to_value(brief.for_delegate())?),
        })
    })
    .await
}
