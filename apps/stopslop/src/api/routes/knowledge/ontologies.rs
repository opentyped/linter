use crate::api::{
    design::{self, ApplyResponse},
    error::Error,
    extract::Payload,
    reply::Reply,
    state::AppState,
};
use axum::extract::State;
use knowledge::OntologyEdit;
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
#[schema(as = OntologyApplyRequest)]
struct ApplyRequest(OntologyEdit);

/// Define or revise a vocabulary. Existing graphs must still fit.
#[utoipa::path(
    post, path = "/api/knowledge/ontologies", operation_id = "saveOntology",
    request_body = ApplyRequest, responses((status = 200, body = ApplyResponse), Error)
)]
pub(super) async fn apply(
    State(state): State<Arc<AppState>>,
    body: Payload,
) -> Reply<ApplyResponse> {
    let ApplyRequest(edit) = body.decode().map_err(Error)?;
    design::write(state, move |checkout| edit.save(&checkout.root).map(ApplyResponse)).await
}
