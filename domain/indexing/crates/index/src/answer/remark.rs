use std::fmt::{self, Display, Formatter};

use serde::Serialize;
use store::Note;

/// A note, as it is shown with what it is on: `ada on save: rounds down`, or `ada: …` on a file.
#[derive(Clone, Debug, Serialize)]
#[serde(transparent)]
pub struct Remark(String);

impl From<&Note> for Remark {
    fn from(note: &Note) -> Self {
        let Note { qualified, author, text, .. } = note;
        Self(match qualified.as_str() {
            "" => format!("{author}: {text}"),
            _ => format!("{author} on {qualified}: {text}"),
        })
    }
}

impl Display for Remark {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "note: {}", self.0)
    }
}
