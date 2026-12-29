use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::State;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use store::annotations::{AnnotationTarget, Scope};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = AnnotationTargetsCreateRequest)]
struct CreateRequest {
    path: String,
    scope: Scope,
}

#[derive(Serialize, ToSchema)]
#[schema(as = AnnotationTargetsCreateResponse)]
struct CreateResponse(AnnotationTarget);

/// Preview a destination for an annotation, even if it has no notes yet.
#[utoipa::path(
    post, path = "/api/annotation-targets", operation_id = "createAnnotationTarget",
    request_body = CreateRequest, responses((status = 200, body = CreateResponse), Error)
)]
async fn create(State(state): State<Arc<AppState>>, body: Payload) -> Reply<CreateResponse> {
    let CreateRequest { path, scope } = body.decode().map_err(Error)?;
    json(state, Work::Read, move |state| {
        AnnotationTarget::read(&workflow::root(&state.directory)?, path, scope).map(CreateResponse)
    })
    .await
}
