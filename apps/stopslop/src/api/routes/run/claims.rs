use super::assignments::{Assignment, assignment_id, identify};
use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change},
    state::{AppState, Resources},
};
use axum::extract::State;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Brief, Claim, Project};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[schema(as = Claim)]
struct CreateRequest(#[schema(inline)] Claim);

#[derive(Serialize, ToSchema)]
#[schema(as = ClaimsCreateResponse)]
struct CreateResponse(Brief);

/// Claim or resume an assignment and return its current brief.
#[utoipa::path(
    post, path = "/api/assignments/{assignment}/claims", operation_id = "claimRun",
    params(("assignment" = String, Path)),
    request_body = CreateRequest, responses((status = 200, body = CreateResponse), Error)
)]
async fn create(
    State(state): State<Arc<AppState>>,
    path: Assignment,
    body: Payload,
) -> Reply<CreateResponse> {
    let id = assignment_id(path)?;
    change(state, "workflow_claim", move |state, link| {
        let project = Project::open(&state.directory)?;
        let CreateRequest(command) = body.decode()?;
        identify(&id, &command.assignment, link)?;
        let brief = command.execute(&project)?;
        link.run = Some(brief.run);
        Ok(CreateResponse(brief))
    })
    .await
}
