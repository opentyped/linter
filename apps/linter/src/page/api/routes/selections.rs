use super::super::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources},
};
use axum::extract::State;
use index::{CodePage, Navigation};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[schema(as = SelectionRequest)]
struct CreateRequest(Navigation);

#[derive(Serialize, ToSchema)]
#[schema(as = SelectionResponse)]
struct CreateResponse(CodePage);

/// Select code with exactly one navigation query. Use next as offset for another page.
#[utoipa::path(
    post, path = "/api/selections", operation_id = "createSelection",
    request_body = CreateRequest,
    responses((status = 200, body = CreateResponse), Error)
)]
async fn create(State(state): State<Arc<AppState>>, body: Payload) -> Reply<CreateResponse> {
    json(state, move |state| {
        let CreateRequest(query) = body.decode()?;
        state.tools.navigate(query).map(CreateResponse)
    })
    .await
}
