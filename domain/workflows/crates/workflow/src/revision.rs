//! A changed requirement starts a new design. The old run keeps its evidence and permissions.
use crate::Run;
use anyhow::{Result, ensure};
use error::Error;

pub(super) fn mode(earlier: &Run, name: &str, requested: Option<&str>) -> Result<String> {
    ensure!(
        earlier.name == name && requested.is_none_or(|m| m == earlier.mode),
        Error::invalid_argument("revised requirements must keep the original workflow and mode")
            .at("previous_run")
    );
    ensure!(
        earlier.links.superseded_by.is_none(),
        Error::failed_precondition("this run was already replaced").at("previous_run")
    );
    ensure!(
        earlier.current().is_none_or(|item| item.status == "blocked"),
        Error::failed_precondition(
            "block the current task with the changed requirement before restarting"
        )
        .at("previous_run")
    );
    Ok(earlier.mode.clone())
}
