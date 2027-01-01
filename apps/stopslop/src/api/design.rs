//! HTTP writes to graphs, flows, notes and ontologies.
use super::{
    reply::{Reply, json},
    state::{AppState, Work},
};
use knowledge::Receipt;
use serde::Serialize;
use std::{path::PathBuf, sync::Arc};
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
#[schema(as = KnowledgeApplyResponse)]
pub(super) struct ApplyResponse(pub(super) Receipt);

pub(super) struct Checkout {
    pub(super) root: PathBuf,
    pub(super) in_workflow: bool,
}

/// Check the assignment after waiting for the writer. It can finish while a request waits.
pub(super) async fn write<T: Serialize + 'static>(
    state: Arc<AppState>,
    operation: impl FnOnce(Checkout) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    json(state, Work::Serial, move |state| {
        let root = workflow::root(&state.directory)?;
        let in_workflow = workflow::writer_run(&root)?.is_some();
        operation(Checkout { root, in_workflow })
    })
    .await
}
