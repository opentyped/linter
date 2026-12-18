use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::User;

/// A file of tests, by its path: what reaches the files a change is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Suite(String);

impl From<String> for Suite {
    fn from(path: String) -> Self {
        Self(path)
    }
}

impl User for Suite {
    const NONE: &str = "no test that is known";
    const MAYBE: &str = "maybe, by the name of what they call alone:";
    const HIDES_NO_MAYBE: bool = false;
}

impl Display for Suite {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.fmt(f)
    }
}
