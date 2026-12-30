//! Review all relationships and their source links at a selected lexical depth.
use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::{Query, State, rejection::QueryRejection};
use knowledge::{
    Author, Edit, GraphEntry, GraphRequest, GraphResult, KnowledgeEdit, KnowledgeView, MAIN,
    NoteEdit, Receipt,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read, patch, create)).routes(routes!(apply))
}

#[derive(Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
struct ReadRequest {
    /// Working graph name. Defaults to main.
    graph: Option<String>,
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
    let Query(ReadRequest { graph, version, depth }) = params.map_err(|cause| {
        Error(
            ::error::Error::invalid_argument(
                "Expected a graph name, optional version and nonnegative depth",
            )
            .caused_by(cause),
        )
    })?;
    let graph_name = graph.unwrap_or_else(|| MAIN.into());
    json(state, Work::Read, move |state| {
        let root = workflow::root(&state.directory)?;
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
        Ok(ReadResponse {
            view,
            graph_name,
            version,
            head_revision,
            graphs: knowledge::list(&root)?,
        })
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
    json(state, Work::Serial, move |state| {
        let root = workflow::root(&state.directory)?;
        let run = workflow::writer_run(&root)?;
        request.apply(&root, run.is_some()).map(CreateResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = KnowledgeApplyRequest)]
struct ApplyRequest(NoteEdit);

#[derive(Serialize, ToSchema)]
#[schema(as = KnowledgeApplyResponse)]
struct ApplyResponse(Receipt);

/// Add, edit or remove a note on a graph node, relationship or flow step.
#[utoipa::path(
    post, path = "/api/knowledge/notes", operation_id = "saveDesignNote",
    request_body = ApplyRequest, responses((status = 200, body = ApplyResponse), Error)
)]
async fn apply(State(state): State<Arc<AppState>>, body: Payload) -> Reply<ApplyResponse> {
    let ApplyRequest(edit) = body.decode().map_err(Error)?;
    json(state, Work::Serial, move |state| {
        let root = workflow::root(&state.directory)?;
        workflow::writer_run(&root)?;
        Edit::Note(Author::User, edit).save(&root).map(ApplyResponse)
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
    json(state, Work::Serial, move |state| {
        let root = workflow::root(&state.directory)?;
        workflow::writer_run(&root)?;
        Edit::Graph(edit).save(&root).map(PatchResponse)
    })
    .await
}
