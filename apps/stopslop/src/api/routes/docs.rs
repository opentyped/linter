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
use store::docs::{DocumentList, Input, Markdown};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list)).routes(routes!(read, put))
}

#[derive(Serialize, ToSchema)]
#[schema(as = DocsListResponse)]
struct ListResponse(DocumentList);

/// All summaries with current file changes, plus available folders.
#[utoipa::path(
    get, path = "/api/docs", operation_id = "listDocs",
    responses((status = 200, body = ListResponse), Error)
)]
async fn list(State(state): State<Arc<AppState>>) -> Reply<ListResponse> {
    json(state, Work::Read, |state| {
        DocumentList::load(&workflow::root(&state.directory)?).map(ListResponse)
    })
    .await
}

type Id = Result<Path<String>, PathRejection>;

fn id(path: Id) -> Result<String, Error> {
    path.map(|Path(value)| value).map_err(|cause| {
        Error(
            Failure::invalid_argument("invalid document path")
                .field("id", "invalid path encoding")
                .caused_by(cause),
        )
    })
}

#[derive(Serialize, ToSchema)]
#[schema(as = DocsReadResponse)]
struct ReadResponse(Markdown);

/// Read Markdown with the current revision. IDs may contain encoded slashes.
#[utoipa::path(
    get, path = "/api/docs/{*id}", operation_id = "getDoc",
    params(("id" = String, Path)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>, path: Id) -> Reply<ReadResponse> {
    let key = id(path)?;
    json(state, Work::Read, move |state| {
        Markdown::read(&workflow::root(&state.directory)?, &key).map(ReadResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = DocsPutRequest)]
struct PutRequest(Input);

impl PutRequest {
    fn validate(self, key: &str) -> Result<Input, Failure> {
        if self.0.id != key {
            return Err(Failure::invalid_argument("document id does not match path")
                .field("id", "must match the document path"));
        }
        Ok(self.0)
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = DocsPutResponse)]
struct PutResponse(Markdown);

/// Create without a revision. To replace, supply the last reviewed revision.
#[utoipa::path(
    put, path = "/api/docs/{*id}", operation_id = "putDoc",
    params(("id" = String, Path)), request_body = PutRequest,
    responses((status = 200, body = PutResponse), Error)
)]
async fn put(State(state): State<Arc<AppState>>, path: Id, body: Payload) -> Reply<PutResponse> {
    let key = id(path)?;
    change(state, "docs_save", move |state, _| {
        let input = body.decode::<PutRequest>()?.validate(&key)?;
        toolbox::Docs::write(&workflow::root(&state.directory)?, None, input).map(PutResponse)
    })
    .await
}
