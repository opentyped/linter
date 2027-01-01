use crate::api::{
    design::{self, ApplyResponse},
    error::Error,
    extract::Payload,
    reply::Reply,
    state::AppState,
};
use axum::extract::State;
use knowledge::{Author, Edit, NoteEdit};
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
#[schema(as = KnowledgeApplyRequest)]
struct ApplyRequest(NoteEdit);

/// Add, edit or remove a note on a graph node, relationship or flow step.
#[utoipa::path(
    post, path = "/api/knowledge/notes", operation_id = "saveDesignNote",
    request_body = ApplyRequest, responses((status = 200, body = ApplyResponse), Error)
)]
pub(super) async fn apply(
    State(state): State<Arc<AppState>>,
    body: Payload,
) -> Reply<ApplyResponse> {
    let ApplyRequest(edit) = body.decode().map_err(Error)?;
    design::write(state, move |checkout| {
        Edit::Note(Author::User, edit).save(&checkout.root).map(ApplyResponse)
    })
    .await
}
