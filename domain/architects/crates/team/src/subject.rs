use crate::repository::Path;

/// What stands for the subject in a text: what an architect changes, reads, must have there, and is to do.
const SUBJECT: &str = "{subject}";

/// What an architect judges: a directory of the code, or all of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Subject {
    /// The code in a directory, from the root.
    Directory(Path),
    /// All of the code.
    Whole,
}

impl Subject {
    /// The directory `path` is, from the root; all of the code for none, and for the root.
    pub(crate) fn of(path: Option<&str>) -> Self {
        match path.map(Path::from) {
            Some(path) if !path.is_root() => Self::Directory(path),
            _ => Self::Whole,
        }
    }

    /// `text`, with it where `{subject}` stands: `{subject}/` is nothing for all of the code, and `{subject}`
    /// alone the root.
    pub(crate) fn fill(&self, text: &str) -> String {
        match self {
            Self::Directory(path) => text.replace(SUBJECT, &path.to_string()),
            Self::Whole => text.replace(&format!("{SUBJECT}/"), "").replace(SUBJECT, "."),
        }
    }
}
