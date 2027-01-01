use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, change, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::{
    extract::State,
    http::{Method, Uri},
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::{
    ToSchema,
    openapi::{ObjectBuilder, RefOr, Schema, schema::AdditionalProperties},
};
use utoipa_axum::{router::UtoipaMethodRouterExt as _, routes};
use workflow::{Definition, Origin, Project};

pub(super) fn routes() -> Resources {
    let resource = Resources::new()
        .routes(routes!(list).map(|methods| methods.fallback(missing)))
        .routes(routes!(read, put, delete).map(|methods| methods.fallback(missing)))
        .fallback(missing);
    Resources::new()
        .nest("/api/catalog", resource)
        .route("/api/catalog/", get(list).fallback(missing))
}

#[derive(Serialize, ToSchema)]
struct ListResponse {
    #[serde(flatten)]
    catalog: workflow::Catalog,
    bindings: workflow::CatalogBindings,
}

#[utoipa::path(
    get, path = "/",
    operation_id = "getCatalog",
    responses((status = 200, body = ListResponse), Error)
)]
async fn list(State(state): State<Arc<AppState>>) -> Reply<ListResponse> {
    json(state, Work::Serial, |state| {
        Ok(ListResponse {
            catalog: Project::open(&state.directory)?.library().catalog()?,
            bindings: workflow::CatalogBindings::load()?,
        })
    })
    .await
}

#[derive(Default, Serialize)]
#[serde(transparent)]
struct DeleteResponse(serde_json::Map<String, serde_json::Value>);

impl utoipa::PartialSchema for DeleteResponse {
    fn schema() -> RefOr<Schema> {
        ObjectBuilder::new()
            .additional_properties(Some(AdditionalProperties::FreeForm(false)))
            .into()
    }
}

impl ToSchema for DeleteResponse {}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Skill,
    Task,
    Workflow,
}

fn key(uri: &Uri) -> Result<(&str, String), Failure> {
    let (kind, id) = uri.path()[1..].split_once('/').ok_or_else(invalid_path)?;
    Ok((kind, id.replace("%2F", "/").replace("%2f", "/")))
}

#[derive(Deserialize, Serialize, ToSchema)]
#[schema(as = CatalogComparison)]
struct ReadResponse {
    origin: Origin,
    current: Definition,
    /// Null for definitions that exist only in the project.
    #[schema(required)]
    builtin: Option<Definition>,
}

/// Compare the effective definition with its built-in version.
#[utoipa::path(
    get, path = "/{kind}/{*id}",
    operation_id = "getCatalogComparison",
    params(("kind" = inline(Kind), Path), ("id" = String, Path)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>, uri: Uri) -> Reply<ReadResponse> {
    json(state, Work::Serial, move |state| {
        let project = Project::open(&state.directory)?;
        let (kind, id) = key(&uri)?;
        Ok(serde_json::from_value(project.library().compare(kind, &id)?)?)
    })
    .await
}

#[derive(Deserialize, ToSchema)]
#[schema(as = CatalogPutRequest)]
struct PutRequest(Definition);

impl PutRequest {
    fn validate(self, uri: &Uri) -> Result<Definition, Failure> {
        let (kind, id) = key(uri)?;
        let (actual, name) = self.0.key();
        if actual != kind {
            return Err(Failure::invalid_argument("definition kind does not match path")
                .field("kind", "must match definition"));
        }
        if name != id {
            return Err(Failure::invalid_argument("definition id does not match path")
                .field("id", "must match definition"));
        }
        toolbox::validate_task_prose(&self.0)?;
        Ok(self.0)
    }
}

#[derive(Serialize, ToSchema)]
#[schema(as = CatalogPutResponse)]
struct PutResponse(Definition);

/// Create or replace one complete definition. Kind and ID must match the path.
/// Existing runs retain their original definitions.
#[utoipa::path(
    put, path = "/{kind}/{*id}",
    operation_id = "putCatalogItem",
    params(("kind" = inline(Kind), Path), ("id" = String, Path)),
    request_body = PutRequest,
    responses((status = 200, body = PutResponse), Error)
)]
async fn put(State(state): State<Arc<AppState>>, uri: Uri, body: Payload) -> Reply<PutResponse> {
    change(state, "catalog_save", move |state, _| {
        let project = Project::open(&state.directory)?;
        let item = body.decode::<PutRequest>()?.validate(&uri)?;
        project.library().save(&item)?;
        Ok(PutResponse(item))
    })
    .await
}

/// Delete a project definition or reset an override to the built-in version.
/// Grouped IDs accept raw or encoded slashes.
/// An optional body must parse as JSON and is otherwise ignored. Repeating may fail if missing.
#[utoipa::path(
    delete, path = "/{kind}/{*id}",
    operation_id = "deleteCatalogItem",
    params(("kind" = inline(Kind), Path), ("id" = String, Path)),
    request_body = Option<serde_json::Value>,
    responses((status = 200, body = inline(DeleteResponse)), Error)
)]
async fn delete(State(state): State<Arc<AppState>>, uri: Uri, _: Payload) -> Reply<DeleteResponse> {
    change(state, "catalog_delete", move |state, _| {
        let project = Project::open(&state.directory)?;
        let (kind, id) = key(&uri)?;
        project.library().delete(kind, &id)?;
        Ok(DeleteResponse::default())
    })
    .await
}

async fn missing(
    State(state): State<Arc<AppState>>,
    method: Method,
    _: Payload,
) -> Result<(), Error> {
    state
        .blocking(Work::Serial, move |state| -> anyhow::Result<()> {
            Project::open(&state.directory)?;
            if matches!(method, Method::DELETE | Method::PUT) {
                anyhow::bail!(invalid_path());
            }
            anyhow::bail!(Failure::not_found("unknown catalog request"))
        })
        .await
}

fn invalid_path() -> Failure {
    Failure::invalid_argument("expected kind/id").field("path", "expected kind/id")
}

#[cfg(test)]
mod tests {
    use super::DeleteResponse;
    use serde_json::json;
    use utoipa::PartialSchema as _;

    #[test]
    fn deletion_returns_a_closed_empty_object() {
        assert_eq!(json!(DeleteResponse::default()), json!({}));
        assert_eq!(
            json!(DeleteResponse::schema()),
            json!({"type": "object", "additionalProperties": false})
        );
    }
}
