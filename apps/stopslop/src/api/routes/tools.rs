use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::{extract::State, http::Uri, routing::get};
use serde::Serialize;
use std::sync::Arc;
use toolbox::Tool;
use utoipa::ToSchema;
use utoipa_axum::{router::UtoipaMethodRouterExt as _, routes};

pub(super) fn routes() -> Resources {
    let missing =
        |_: Payload| async { Error(Failure::not_found("expected GET tools or POST tools/name")) };
    let resource = Resources::new()
        .routes(routes!(list).map(|methods| methods.fallback(missing)))
        .routes(routes!(call).map(|methods| methods.fallback(missing)))
        .fallback(missing);
    Resources::new().nest("/api/tools", resource).route("/api/tools/", get(list).fallback(missing))
}

#[utoipa::path(
    get, path = "/",
    operation_id = "listTools",
    responses((status = 200, body = [Tool]), Error)
)]
async fn list(State(state): State<Arc<AppState>>) -> Reply<Vec<Tool>> {
    json(state, Work::Read, |state| Ok(state.tools.tools())).await
}

#[derive(Serialize, ToSchema)]
#[schema(as = ToolResult)]
struct CallResponse {
    result: String,
}

/// Read inputSchema from listTools for required arguments. Tools cannot grant human approval.
/// Writes may have side effects on retry.
#[utoipa::path(
    post, path = "/{*name}",
    operation_id = "callTool",
    params(("name" = String, Path)),
    request_body = std::collections::HashMap<String, serde_json::Value>,
    responses((status = 200, body = CallResponse), Error)
)]
async fn call(State(state): State<Arc<AppState>>, uri: Uri, body: Payload) -> Reply<CallResponse> {
    json(state, Work::Serial, move |state| {
        let call = state
            .tools
            .lookup(&uri.path()[1..])
            .ok_or_else(|| Failure::not_found("tool unavailable"))?;
        Ok(CallResponse { result: call(body.arguments()?)? })
    })
    .await
}
