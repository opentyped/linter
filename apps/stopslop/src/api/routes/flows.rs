//! Application flows are pure simulations, separate from automation workflow runs.
use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::{Path, State, rejection::PathRejection};
use knowledge::{Simulation, Trace};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[schema(as = FlowRunRequest)]
struct CreateRequest(Simulation);

#[derive(Serialize, ToSchema)]
#[schema(as = FlowRunResponse)]
struct CreateResponse(Trace);

/// Simulate a saved application flow. No project code or handlers are executed.
#[utoipa::path(
    post, path = "/api/flows/{name}/runs", operation_id = "runFlow",
    params(("name" = String, Path)), request_body = CreateRequest,
    responses((status = 200, body = CreateResponse), Error)
)]
async fn create(
    State(state): State<Arc<AppState>>,
    name: Result<Path<String>, PathRejection>,
    body: Payload,
) -> Reply<CreateResponse> {
    let Path(name) = name.map_err(|reason| {
        Error(::error::Error::invalid_argument("invalid flow name").caused_by(reason))
    })?;
    let CreateRequest(request) = body.decode().map_err(Error)?;
    json(state, Work::Read, move |state| {
        request.run(&workflow::root(&state.directory)?, &name).map(CreateResponse)
    })
    .await
}
