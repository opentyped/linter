use super::history::{Id, check_id, run_id};
use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::State;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Changes, Page, Project};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[schema(as = Changes)]
struct CreateRequest(#[schema(inline)] Changes);

#[derive(Serialize, ToSchema)]
#[schema(as = DiffsCreateResponse)]
struct CreateResponse(Page);

/// Read a page of changes for a run, stage or assignment.
#[utoipa::path(
    post, path = "/api/runs/{id}/diffs", operation_id = "runDiff",
    params(("id" = i64, Path, minimum = 1)),
    request_body = CreateRequest, responses((status = 200, body = CreateResponse), Error)
)]
async fn create(
    State(state): State<Arc<AppState>>,
    path: Id,
    body: Payload,
) -> Reply<CreateResponse> {
    let id = run_id(&path)?;
    json(state, Work::Read, move |state| {
        let project = Project::open(&state.directory)?;
        let CreateRequest(request) = body.decode()?;
        check_id("run", id, request.run)?;
        request.execute(&project).map(CreateResponse)
    })
    .await
}
