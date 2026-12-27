use super::super::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources},
};
use axum::extract::State;
use serde::Serialize;
use std::sync::Arc;
use store::docs::{self, Template};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list))
}

#[derive(Serialize, ToSchema)]
#[schema(as = TemplatesListResponse)]
struct ListResponse(Vec<Template>);

/// Document templates in project display order.
#[utoipa::path(
    get, path = "/api/templates", operation_id = "listTemplates",
    responses((status = 200, body = ListResponse), Error)
)]
async fn list(State(state): State<Arc<AppState>>) -> Reply<ListResponse> {
    json(state, |state| docs::all_templates(&workflow::root(&state.directory)?).map(ListResponse))
        .await
}
