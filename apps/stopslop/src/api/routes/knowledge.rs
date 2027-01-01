//! View a graph, edit its relationships or revise a reusable ontology.
mod notes;
mod ontologies;

use crate::api::{
    design,
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::{Query, State, rejection::QueryRejection};
use knowledge::{
    Edit, GraphEntry, GraphRequest, GraphResult, KnowledgeEdit, KnowledgeView, Receipt,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new()
        .routes(routes!(read, patch, create))
        .routes(routes!(notes::apply))
        .routes(routes!(ontologies::apply))
}

#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
struct ReadRequest {
    /// Working graph name. Omit for the first available graph.
    graph: Option<String>,
    /// Request just the catalog with no active graph.
    #[serde(default)]
    catalog: bool,
    /// Saved, read-only version. Omit to open the working graph.
    version: Option<String>,
    /// Word sense depth. Omit for individual meanings.
    depth: Option<usize>,
}

#[derive(Serialize, ToSchema)]
#[schema(as = KnowledgeReadResponse)]
struct ReadResponse {
    #[serde(flatten)]
    view: KnowledgeView,
    graph_name: String,
    version: Option<String>,
    head_revision: String,
    graphs: Vec<GraphEntry>,
}

/// Read individual claims, citations, code links, flows and their projected relationships.
#[utoipa::path(
    get, path = "/api/knowledge", operation_id = "getKnowledge",
    params(ReadRequest),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(
    State(state): State<Arc<AppState>>,
    params: Result<Query<ReadRequest>, QueryRejection>,
) -> Reply<ReadResponse> {
    let Query(ReadRequest { graph, version, depth, catalog }) = params.map_err(|cause| {
        Error(
            ::error::Error::invalid_argument(
                "Expected a graph name, optional version and nonnegative depth",
            )
            .caused_by(cause),
        )
    })?;
    json(state, Work::Read, move |state| {
        let root = workflow::root(&state.directory)?;
        let graphs = knowledge::list(&root)?;
        let graph_name = match (catalog, graph) {
            (true, None) if version.is_none() => String::new(),
            (false, None) => graphs.first().map(|g| g.name.clone()).unwrap_or_default(),
            (false, Some(name)) if !name.is_empty() => name,
            _ => {
                return Err(::error::Error::invalid_argument(
                    "select a graph or the ontology catalog",
                )
                .into());
            }
        };
        let view = KnowledgeView::read(
            &root,
            &graph_name,
            version.as_deref(),
            depth,
            &std::collections::BTreeMap::new(),
        )?;
        let head_revision = if version.is_some() {
            knowledge::head_revision(&root, &graph_name)?
        } else {
            view.revision.clone()
        };
        Ok(ReadResponse { view, graph_name, version, head_revision, graphs })
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = KnowledgeCreateRequest)]
struct CreateRequest(GraphRequest);

#[derive(Serialize, ToSchema)]
#[schema(as = KnowledgeCreateResponse)]
struct CreateResponse(GraphResult);

/// Create or copy a graph, save a compressed revision, or restore a reviewed revision.
#[utoipa::path(
    post, path = "/api/knowledge", operation_id = "manageGraph",
    request_body = CreateRequest, responses((status = 200, body = CreateResponse), Error)
)]
async fn create(State(state): State<Arc<AppState>>, body: Payload) -> Reply<CreateResponse> {
    let CreateRequest(request) = body.decode().map_err(Error)?;
    design::write(state, move |checkout| {
        request.apply(&checkout.root, checkout.in_workflow).map(CreateResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = KnowledgePatchRequest)]
struct PatchRequest(KnowledgeEdit);

#[derive(Serialize, ToSchema)]
#[schema(as = KnowledgePatchResponse)]
struct PatchResponse(Receipt);

/// Apply reviewed graph edits to a specific revision. Stale changes fail together.
#[utoipa::path(
    patch, path = "/api/knowledge", operation_id = "updateKnowledge",
    request_body = PatchRequest, responses((status = 200, body = PatchResponse), Error)
)]
async fn patch(State(state): State<Arc<AppState>>, body: Payload) -> Reply<PatchResponse> {
    let PatchRequest(edit) = body.decode().map_err(Error)?;
    design::write(state, move |checkout| Edit::Graph(edit).save(&checkout.root).map(PatchResponse))
        .await
}
