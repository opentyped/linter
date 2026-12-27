use super::super::error::Error;
use super::super::state::{AppState, Resources};
use axum::{extract::State, http::header, response::IntoResponse};
use mime_guess::mime::APPLICATION_JSON;
use std::sync::Arc;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read))
}

#[utoipa::path(
    get, path = "/openapi.json",
    operation_id = "getOpenApi",
    responses((status = 200, body = Object), Error)
)]
async fn read(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ([(header::CONTENT_TYPE, APPLICATION_JSON.as_ref())], state.document.clone())
}
