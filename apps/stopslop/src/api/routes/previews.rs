use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::State;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Project, StagePreview, Workflow};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create))
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as = WorkflowPreviewRequest)]
struct CreateRequest {
    /// Workflow as currently arranged in the editor, including unsaved changes.
    workflow: Workflow,
    /// Name of the selected stage.
    stage: String,
    /// The same run mode used when starting a workflow.
    mode: String,
}

#[derive(Serialize, ToSchema)]
#[schema(as = WorkflowPreviewResponse)]
struct CreateResponse(StagePreview);

/// Resolve the stage against current tasks and skills without saving or starting a run.
#[utoipa::path(
    post, path = "/api/workflow-previews", operation_id = "createWorkflowPreview",
    request_body = CreateRequest,
    responses((status = 200, body = CreateResponse), Error)
)]
async fn create(State(state): State<Arc<AppState>>, body: Payload) -> Reply<CreateResponse> {
    let request: CreateRequest = body.decode().map_err(Error)?;
    json(state, Work::Read, move |state| {
        let catalog = Project::open(&state.directory)?.catalog()?;
        catalog.preview(&request.workflow, &request.stage, &request.mode).map(CreateResponse)
    })
    .await
}
