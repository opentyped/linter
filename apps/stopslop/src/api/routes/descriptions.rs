//! Read one configured rule without parsing terminal output.
use crate::api::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use arch::{Arch, catalog::Catalog};
use axum::extract::{Path, State, rejection::PathRejection};
use command::Description;
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read))
}

#[derive(Serialize, ToSchema)]
#[schema(as = DescriptionsReadResponse)]
struct ReadResponse(Description);

/// Read a rule, language or spec term with any matching bundled example.
#[utoipa::path(
    get, path = "/api/descriptions/{name}", operation_id = "getDescription",
    params(("name" = String, Path)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(
    State(state): State<Arc<AppState>>,
    path: Result<Path<String>, PathRejection>,
) -> Reply<ReadResponse> {
    let Path(name) = path.map_err(|cause| {
        Error(
            ::error::Error::invalid_argument("invalid description name")
                .at("name")
                .caused_by(cause),
        )
    })?;
    json(state, Work::Read, move |state| {
        let project = Arch::find(&state.directory, &state.cache)?;
        let catalog = Catalog::own()?;
        Description::of(project.as_ref(), catalog.as_ref(), &name).map(ReadResponse)
    })
    .await
}
