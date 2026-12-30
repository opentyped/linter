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
use workflow::{Run, Submit};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[schema(as = Submit)]
struct CreateRequest(#[schema(inline)] Submit);

/// Submit evidence for one task position or record a blocker.
#[utoipa::path(
    post, path = "/api/assignments/{assignment}/submissions", operation_id = "submitRun",
    params(("assignment" = String, Path)),
    request_body = CreateRequest, responses((status = 200, body = Run), Error)
)]
async fn create(State(state): State<Arc<AppState>>, path: Assignment, body: Payload) -> Reply<Run> {
    update(state, path, "workflow_submit", move |project, id, link| {
        let CreateRequest(command) = body.decode()?;
        identify(id, &command.assignment, link)?;
        link.position = i64::try_from(command.position).ok();
        command.execute(project)
    })
    .await
}
