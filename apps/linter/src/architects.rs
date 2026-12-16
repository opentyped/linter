//! Architects, as this program knows them: those of its release, and of the repository.

use std::path::Path;

use anyhow::Result;
use architect::Team;

use crate::offer;

pub(crate) fn team(directory: &Path, cache: &Path) -> Result<Team> {
    Team::of(directory, cache, offer::offered()?.as_ref())
}

/// Each, whether its work holds, and else what is missing.
pub(crate) fn list(directory: &Path, cache: &Path) -> Result<String> {
    Ok(team(directory, cache)?.says()?.join("\n") + "\n")
}

/// All that the one called `name` is told.
pub(crate) fn told(directory: &Path, cache: &Path, name: &str) -> Result<String> {
    let team = team(directory, cache)?;
    Ok(team.told(team.ready(name)?))
}
