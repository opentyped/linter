use anyhow::Result;

use crate::{
    Index,
    answer::{Split, Test},
};

/// The files with tests that a change of `files` may break: those that use them, and those that may, by calls
/// of a name alone.
pub(crate) fn answer(index: &Index, files: &[String]) -> Result<Split<Test>> {
    let paths = files.iter().map(|file| index.folder.existing(file)).collect::<Result<Vec<_>>>()?;
    let reach = index.store.reach();
    let tests = |paths: Vec<String>| paths.into_iter().map(Test::from).collect();
    Ok(Split::new(tests(reach.find_tests(&paths)?), tests(reach.find_tests_calling(&paths)?)))
}
