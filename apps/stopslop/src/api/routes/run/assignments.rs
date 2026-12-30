use super::history::check_id;
use crate::api::{
    error::Error,
    reply::{Reply, change, json},
    state::{AppState, Resources, Work},
};
use ::error::Error as Failure;
use axum::extract::{Path, State, rejection::PathRejection};
use serde::Serialize;
use std::sync::Arc;
use toolbox::activity::Target;
use utoipa::ToSchema;
use utoipa_axum::routes;
use workflow::{Brief, Project, Run};

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read))
}

pub(crate) const ASSIGNMENT: &str = "assignment";

pub(super) type Assignment = Result<Path<String>, PathRejection>;

pub(super) fn assignment_id(path: Assignment) -> Result<String, Error> {
    path.map(|Path(id)| id).map_err(|cause| {
        Error(Failure::invalid_argument("invalid assignment path").at(ASSIGNMENT).caused_by(cause))
    })
}

pub(super) fn identify(id: &str, assignment: &str, link: &mut Target) -> Result<(), Failure> {
    check_id(ASSIGNMENT, id, assignment)?;
    link.assignment = id.parse().ok();
    Ok(())
}

pub(super) async fn update(
    state: Arc<AppState>,
    path: Assignment,
    operation: &'static str,
    perform: impl FnOnce(&Project, &str, &mut Target) -> anyhow::Result<Run> + Send + 'static,
) -> Reply<Run> {
    let id = assignment_id(path)?;
    change(state, operation, move |state, link| {
        let project = Project::open(&state.directory)?;
        let run = perform(&project, &id, link)?;
        link.run = Some(run.header.id);
        Ok(run)
    })
    .await
}

#[derive(Serialize, ToSchema)]
#[schema(as = AssignmentsReadResponse)]
struct ReadResponse(Brief);

/// Read the current task and inputs available to this assignment.
#[utoipa::path(
    get, path = "/api/assignments/{assignment}/brief", operation_id = "runBrief",
    params(("assignment" = String, Path)),
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>, path: Assignment) -> Reply<ReadResponse> {
    let id = assignment_id(path)?;
    json(state, Work::Serial, move |state| {
        Project::open(&state.directory)?.brief(&id).map(ReadResponse)
    })
    .await
}
