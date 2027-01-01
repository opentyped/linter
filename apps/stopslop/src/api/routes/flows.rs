//! Application flows are pure simulations, separate from automation workflow runs.
use crate::api::{
    design,
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::{
    Path, Query, State,
    rejection::{PathRejection, QueryRejection},
};
use knowledge::{FlowEdit, FlowLibrary, FlowQuery, Receipt, Simulation, Trace};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create)).routes(routes!(read, apply))
}

#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in=Query)]
struct ReadRequest {
    /// Select a flow to read its steps and source.
    name: Option<String>,
    /// Filter by graph.
    graph: Option<String>,
    /// Narrow the graph filter to one entity.
    entity: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[schema(as = FlowReadResponse)]
struct ReadResponse(FlowLibrary);

/// List independent application flows or read a named procedure.
#[utoipa::path(
    get, path = "/api/flows", operation_id = "getFlows", params(ReadRequest),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(
    State(state): State<Arc<AppState>>,
    params: Result<Query<ReadRequest>, QueryRejection>,
) -> Reply<ReadResponse> {
    let Query(ReadRequest { name, graph, entity }) = params.map_err(|cause| {
        Error(::error::Error::invalid_argument("invalid flow selection").caused_by(cause))
    })?;
    json(state, Work::Read, move |state| {
        FlowQuery { name, graph, entity }.read(&workflow::root(&state.directory)?).map(ReadResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = FlowApplyRequest)]
struct ApplyRequest(FlowEdit);

#[derive(Serialize, ToSchema)]
#[schema(as = FlowApplyResponse)]
struct ApplyResponse(Receipt);

/// Save or remove a named flow independently of the graphs it visits.
#[utoipa::path(
    post, path = "/api/flows", operation_id = "saveFlow", request_body = ApplyRequest,
    responses((status = 200, body = ApplyResponse), Error)
)]
async fn apply(State(state): State<Arc<AppState>>, body: Payload) -> Reply<ApplyResponse> {
    let ApplyRequest(edit) = body.decode().map_err(Error)?;
    design::write(state, move |checkout| edit.save(&checkout.root).map(ApplyResponse)).await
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
