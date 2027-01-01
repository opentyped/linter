use crate::api::{
    error::Error,
    extract::Payload,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use axum::extract::{Path, State, rejection::PathRejection};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Project, StagePreview, Workflow};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(create)).routes(routes!(read))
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
    json(state, Work::Read, move |state| {
        let project = Project::open(&state.directory)?;
        let request = body.decode::<CreateRequest>()?;
        let catalog = project.library().catalog()?;
        StagePreview::preview(&catalog, &request.workflow, &request.stage, &request.mode)
            .and_then(toolbox::reply::preview)
            .map(CreateResponse)
    })
    .await
}

#[derive(Serialize, ToSchema)]
#[schema(as = RunPreviewResponse)]
struct ReadResponse(StagePreview);

/// Preview a stage with the definitions and mode frozen when this run started.
#[utoipa::path(
    get, path = "/api/runs/{id}/previews/{stage}", operation_id = "previewRun",
    params(("id" = i64, Path, minimum = 1), ("stage" = String, Path)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(
    State(state): State<Arc<AppState>>,
    path: Result<Path<(i64, String)>, PathRejection>,
) -> Reply<ReadResponse> {
    let Ok(Path((id @ 1.., name))) = path else {
        return Err(Error(workflow::invalid_run_id("id")));
    };
    json(state, Work::Read, move |state| {
        Project::open(&state.directory)?
            .preview_run(id, &name)
            .and_then(toolbox::reply::preview)
            .map(ReadResponse)
    })
    .await
}
