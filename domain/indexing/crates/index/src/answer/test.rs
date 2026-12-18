use std::fmt::{self, Display, Formatter};

use serde::Serialize;

use super::split::Item;

/// A file of tests, by its path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Test(String);

impl From<String> for Test {
    fn from(path: String) -> Self {
        Self(path)
    }
}

impl Item for Test {
    const NONE: &str = "no test that is known";
    const MAYBE: &str = "maybe, by the name of what they call alone:";
    const HIDES_NO_MAYBE: bool = false;
}

impl Display for Test {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.0.fmt(f)
    }
}
