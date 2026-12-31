//! Commit design edits on the same writer as other project changes.
use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Work},
};
use axum::extract::State;
use knowledge::{Edit, KnowledgeEdit, Receipt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[schema(as = KnowledgeApplyResponse)]
pub(super) struct ApplyResponse(pub(super) Receipt);

pub(crate) async fn save<T: Serialize + 'static>(
    state: Arc<AppState>,
    persist: impl FnOnce(&std::path::Path) -> anyhow::Result<Receipt> + Send + 'static,
    response: fn(Receipt) -> T,
) -> Reply<T> {
    json(state, Work::Serial, move |state| {
        let root = workflow::root(&state.directory)?;
        workflow::writer_run(&root)?;
        persist(&root).map(response)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = KnowledgePatchRequest)]
struct PatchRequest(KnowledgeEdit);

#[derive(Serialize, ToSchema)]
#[schema(as = KnowledgePatchResponse)]
pub(super) struct PatchResponse(Receipt);

/// Apply reviewed graph edits to a specific revision. Stale changes fail together.
#[utoipa::path(
    patch, path = "/api/knowledge", operation_id = "updateKnowledge",
    request_body = PatchRequest, responses((status = 200, body = PatchResponse), Error)
)]
pub(super) async fn patch(
    State(state): State<Arc<AppState>>,
    body: Payload,
) -> Reply<PatchResponse> {
    let PatchRequest(edit) = body.decode().map_err(Error)?;
    save(state, move |root| Edit::Graph(edit).save(root), PatchResponse).await
}
