use super::history::{Id, check_id};
use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Page, Project, ReadOutput};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[schema(as = ReadOutput)]
struct CreateRequest(#[schema(inline)] ReadOutput);

#[derive(Serialize, ToSchema)]
#[schema(as = OutputsCreateResponse)]
struct CreateResponse(Page);

/// Read one output page. Use the returned next byte offset to continue.
#[utoipa::path(
    post, path = "/api/outputs/{id}/pages", operation_id = "runOutput",
    params(("id" = i64, Path, minimum = 1)),
    request_body = CreateRequest, responses((status = 200, body = CreateResponse), Error)
)]
async fn create(
    State(state): State<Arc<AppState>>,
    path: Id,
    body: Payload,
) -> Reply<CreateResponse> {
    let Ok(Path(id @ 1..)) = path else {
        return Err(Error(Failure::invalid_argument("expected a positive output ID").at("id")));
    };
    json(state, Work::Read, move |state| {
        let project = Project::open(&state.directory)?;
        let CreateRequest(request) = body.decode()?;
        check_id("output", id, request.output)?;
        request.execute(&project).map(CreateResponse)
    })
    .await
}
