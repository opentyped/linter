use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::{Consumer, Consumers};
use crate::Index;
use anyhow::Result;

/// A file of tests, by its path: what reaches the files a change is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Suite(String);

impl From<String> for Suite {
    fn from(path: String) -> Self {
        Self(path)
    }
}

impl Consumer for Suite {
    const NONE: &str = "no test that is known";
    const MAYBE: &str = "maybe, by the name of what they call alone:";
    const HIDES_NO_MAYBE: bool = false;
}

impl Display for Suite {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Classify affected test files by resolved references and name-only matches.
pub(super) fn affected(index: &Index, files: &[String]) -> Result<Consumers<Suite>> {
    let paths = files.iter().map(|file| index.root.existing(file)).collect::<Result<Vec<_>>>()?;
    let dependents = index.store.dependents();
    let suites = |paths: Vec<String>| paths.into_iter().map(Suite::from).collect();
    Ok(Consumers::new(
        suites(dependents.find_tests(&paths)?),
        suites(dependents.find_tests_mentioning(&paths)?),
    ))
}
