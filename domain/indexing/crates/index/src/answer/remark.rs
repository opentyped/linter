use std::fmt::{self, Display, Formatter};

use serde::Serialize;

/// A note, as it is shown with what it is on: `ada on save: rounds down`, or `ada: …` on a file.
#[derive(Clone, Debug, Serialize)]
#[serde(transparent)]
pub struct Remark(String);

impl From<String> for Remark {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl Display for Remark {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "note: {}", self.0)
    }
}
