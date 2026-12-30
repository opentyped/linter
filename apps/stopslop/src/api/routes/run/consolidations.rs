use super::assignments::{Assignment, identify, update};
use crate::api::{
    error::Error,
    extract::Payload,
    reply::Reply,
    state::{AppState, Resources},
};
use axum::extract::State;
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Consolidate, Run};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[schema(as = Consolidate)]
struct CreateRequest(#[schema(inline)] Consolidate);

/// Record the coordinator's reviews and handoff for a stage.
#[utoipa::path(
    post, path = "/api/assignments/{assignment}/consolidations", operation_id = "consolidateRun",
    params(("assignment" = String, Path)),
    request_body = CreateRequest, responses((status = 200, body = Run), Error)
)]
async fn create(State(state): State<Arc<AppState>>, path: Assignment, body: Payload) -> Reply<Run> {
    update(state, path, "workflow_consolidate", move |project, id, link| {
        let CreateRequest(command) = body.decode()?;
        identify(id, &command.assignment, link)?;
        command.execute(project)
    })
    .await
}
