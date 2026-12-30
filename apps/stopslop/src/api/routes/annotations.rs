use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::{
    extract::{Path, State, rejection::PathRejection},
    http::Uri,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use store::annotations::{self, Annotation, AnnotationFilter, Availability, Draft, List};
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(list, create)).routes(routes!(read, put, delete))
}

type Id = Result<Path<i64>, PathRejection>;

fn id(path: &Id) -> Result<i64, Error> {
    match path {
        Ok(Path(id @ 1..)) => Ok(*id),
        _ => Err(Error(
            Failure::invalid_argument("invalid annotation path")
                .field("id", "expected a positive integer"),
        )),
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = AnnotationsListResponse)]
struct ListResponse(List);

fn availability(uri: &Uri) -> Result<Availability, Error> {
    let Some(query) = uri.query() else { return Ok(Availability::default()) };
    query.strip_prefix("availability=").and_then(|value| value.parse().ok()).ok_or_else(|| {
        Error(
            Failure::invalid_argument("invalid annotation query")
                .field("availability", "expected active or unavailable"),
        )
    })
}

/// Review annotations in path, scope and line order.
#[utoipa::path(
    get, path = "/api/annotations", operation_id = "listAnnotations",
    params(("availability" = inline(Option<Availability>), Query,
        description = "Defaults to active. Select unavailable to recover notes outside the source tree.")),
    responses((status = 200, body = ListResponse), Error)
)]
async fn list(State(state): State<Arc<AppState>>, uri: Uri) -> Reply<ListResponse> {
    let filters = AnnotationFilter { availability: availability(&uri)?, ..Default::default() };
    json(state, Work::Read, move |state| {
        annotations::list(&workflow::root(&state.directory)?, &filters).map(ListResponse)
    })
    .await
}

#[derive(Serialize, ToSchema)]
#[schema(as = AnnotationsReadResponse)]
struct ReadResponse(Annotation);

/// Read the current review status and revision of one annotation.
#[utoipa::path(
    get, path = "/api/annotations/{id}", operation_id = "getAnnotation",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>, path: Id) -> Reply<ReadResponse> {
    let key = id(&path)?;
    json(state, Work::Read, move |state| {
        Annotation::read(&workflow::root(&state.directory)?, key).map(ReadResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = AnnotationsCreateRequest)]
struct CreateRequest(Draft);

impl CreateRequest {
    fn validate(self) -> Result<Draft, Failure> {
        if self.0.id.is_some() {
            return Err(Failure::invalid_argument("new annotations receive an id")
                .field("id", "omit on creation"));
        }
        Ok(self.0)
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = AnnotationsCreateResponse)]
struct CreateResponse(Annotation);

/// Attach a note to a line range, file or directory.
#[utoipa::path(
    post, path = "/api/annotations", operation_id = "createAnnotation",
    request_body = CreateRequest, responses((status = 200, body = CreateResponse), Error)
)]
async fn create(State(state): State<Arc<AppState>>, body: Payload) -> Reply<CreateResponse> {
    change(state, "annotations_create", move |state, _| {
        let input = body.decode::<CreateRequest>()?.validate()?;
        toolbox::Annotations::write(&workflow::root(&state.directory)?, None, input)
            .map(CreateResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = AnnotationsPutRequest)]
struct PutRequest(Draft);

impl PutRequest {
    fn validate(mut self, key: i64) -> Result<Draft, Failure> {
        if self.0.id.is_some_and(|id| id != key) {
            return Err(Failure::invalid_argument("annotation id does not match path")
                .field("id", "must match the annotation path"));
        }
        self.0.id = Some(key);
        Ok(self.0)
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = AnnotationsPutResponse)]
struct PutResponse(Annotation);

/// Update a note or review a changed selection against the current source revision.
#[utoipa::path(
    put, path = "/api/annotations/{id}", operation_id = "putAnnotation",
    params(("id" = i64, Path, minimum = 1)), request_body = PutRequest,
    responses((status = 200, body = PutResponse), Error)
)]
async fn put(State(state): State<Arc<AppState>>, path: Id, body: Payload) -> Reply<PutResponse> {
    let key = id(&path)?;
    change(state, "annotations_update", move |state, _| {
        let input = body.decode::<PutRequest>()?.validate(key)?;
        toolbox::Annotations::write(&workflow::root(&state.directory)?, None, input)
            .map(PutResponse)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = AnnotationsDeleteRequest)]
struct DeleteRequest {
    revision: String,
}

#[derive(Serialize, ToSchema)]
#[schema(as = AnnotationsDeleteResponse)]
struct DeleteResponse {
    id: i64,
}

/// Remove only the reviewed revision.
#[utoipa::path(
    delete, path = "/api/annotations/{id}", operation_id = "deleteAnnotation",
    params(("id" = i64, Path, minimum = 1)), request_body = DeleteRequest,
    responses((status = 200, body = DeleteResponse), Error)
)]
async fn delete(
    State(state): State<Arc<AppState>>,
    path: Id,
    body: Payload,
) -> Reply<DeleteResponse> {
    let key = id(&path)?;
    change(state, "annotations_delete", move |state, _| {
        let input = body.decode::<DeleteRequest>()?;
        annotations::delete(&workflow::root(&state.directory)?, key, &input.revision)
            .map(|()| DeleteResponse { id: key })
    })
    .await
}
