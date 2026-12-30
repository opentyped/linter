use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::extract::{Path, State, rejection::PathRejection};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use store::docs::{self, CreateTemplate, EditTemplate, Template, TemplateComparison};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list, create)).routes(routes!(read, put, delete))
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

type Id = Result<Path<String>, PathRejection>;

fn id(path: Id) -> Result<String, Error> {
    path.map(|Path(value)| value).map_err(|cause| {
        Error(
            Failure::invalid_argument("invalid template path")
                .field("id", "expected a UTF-8 template id")
                .caused_by(cause),
        )
    })
}

#[derive(Serialize, ToSchema)]
#[schema(as = TemplatesReadResponse)]
struct ReadResponse(TemplateComparison);

/// Compare the effective template with the original built-in and get its revision.
#[utoipa::path(
    get, path = "/api/templates/{id}", operation_id = "getTemplateComparison",
    params(("id" = String, Path)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>, path: Id) -> Reply<ReadResponse> {
    let key = id(path)?;
    json(state, Work::Read, move |state| {
        TemplateComparison::read(&workflow::root(&state.directory)?, &key).map(ReadResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = EditTemplate)]
struct PutRequest(#[schema(inline)] EditTemplate);

#[derive(Serialize, ToSchema)]
#[schema(as = TemplatesPutResponse)]
struct PutResponse(TemplateComparison);

/// Replace the reviewed template with a complete project definition.
#[utoipa::path(
    put, path = "/api/templates/{id}", operation_id = "putTemplate",
    params(("id" = String, Path)), request_body = PutRequest,
    responses((status = 200, body = PutResponse), Error)
)]
async fn put(State(state): State<Arc<AppState>>, path: Id, body: Payload) -> Reply<PutResponse> {
    let key = id(path)?;
    change(state, "docs_templates_edit", move |state, _| {
        docs::edit_template(
            &workflow::root(&state.directory)?,
            &key,
            body.decode::<PutRequest>()?.0,
        )
        .map(PutResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = TemplatesDeleteRequest)]
struct DeleteRequest {
    revision: String,
}

#[derive(Serialize, ToSchema)]
#[schema(as = TemplatesDeleteResponse)]
struct DeleteResponse {
    id: String,
}

/// Reset an override to the built-in version or remove an unused project template.
#[utoipa::path(
    delete, path = "/api/templates/{id}", operation_id = "deleteTemplate",
    params(("id" = String, Path)), request_body = DeleteRequest,
    responses((status = 200, body = DeleteResponse), Error)
)]
async fn delete(
    State(state): State<Arc<AppState>>,
    path: Id,
    body: Payload,
) -> Reply<DeleteResponse> {
    let key = id(path)?;
    change(state, "docs_templates_delete", move |state, _| {
        let input = body.decode::<DeleteRequest>()?;
        workflow::Project::open(&state.directory)?
            .library()
            .delete_template(&key, &input.revision)?;
        Ok(DeleteResponse { id: key })
    })
    .await
}
