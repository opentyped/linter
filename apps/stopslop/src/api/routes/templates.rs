use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change, json},
    state::{AppState, Resources, Work},
};
use axum::extract::State;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use store::docs::{self, CreateTemplate, Template};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list, create))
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
    json(state, Work::Read, |state| {
        docs::all_templates(&workflow::root(&state.directory)?).map(ListResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = TemplatesCreateRequest)]
struct CreateRequest(CreateTemplate);

#[derive(Serialize, ToSchema)]
#[schema(as = TemplatesCreateResponse)]
struct CreateResponse(Template);

/// Add a project document template without replacing an existing one.
#[utoipa::path(
    post, path = "/api/templates", operation_id = "createTemplate",
    request_body = CreateRequest,
    responses((status = 200, body = CreateResponse), Error)
)]
async fn create(State(state): State<Arc<AppState>>, body: Payload) -> Reply<CreateResponse> {
    change(state, "docs_templates_create", move |state, _| {
        docs::create_template(&workflow::root(&state.directory)?, body.decode::<CreateRequest>()?.0)
            .map(CreateResponse)
    })
    .await
}
