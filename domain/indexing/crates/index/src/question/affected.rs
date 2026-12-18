use anyhow::Result;

use crate::{
    Index,
    answer::{Suite, Users},
};

/// The files with tests that a change of `files` may break: those that use them, and those that may, by calls
/// of a name alone.
pub(crate) fn answer(index: &Index, files: &[String]) -> Result<Users<Suite>> {
    let paths = files.iter().map(|file| index.root.existing(file)).collect::<Result<Vec<_>>>()?;
    let dependents = index.store.dependents();
    let suites = |paths: Vec<String>| paths.into_iter().map(Suite::from).collect();
    Ok(Users::new(
        suites(dependents.find_tests(&paths)?),
        suites(dependents.find_tests_mentioning(&paths)?),
    ))
}
