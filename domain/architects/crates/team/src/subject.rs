use anyhow::{Result, ensure};
use relative_path::{RelativePath, RelativePathBuf};
use store::{Directory, Store};

/// What stands for the subject in a text: what an architect changes, reads, must have there, and is to do.
const SUBJECT: &str = "{subject}";

/// What an architect judges: a directory of the code, or all of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Subject {
    /// The code in a directory, from the root.
    Directory(RelativePathBuf),
    /// All of the code.
    Whole,
}

impl Subject {
    /// The directory `path` is, from the root; all of the code for none, and for the root.
    ///
    /// # Errors
    ///
    /// When it is a directory with no code in it, as `store` knows the code, or the store cannot be read.
    pub(crate) fn of(path: Option<&str>, store: &Store) -> Result<Self> {
        let subject = match path.map(|path| RelativePath::new(path).normalize()) {
            Some(path) if !path.as_str().is_empty() => Self::Directory(path),
            _ => Self::Whole,
        };
        if let Self::Directory(path) = &subject {
            ensure!(!subject.code(store)?.is_empty(), "there is no code in `{path}`");
        }
        Ok(subject)
    }

    /// The paths of the files of code in it, tests aside, as `store` knows them.
    ///
    /// # Errors
    ///
    /// When the store cannot be read.
    pub(crate) fn code(&self, store: &Store) -> Result<Vec<String>> {
        let directory = match self {
            Self::Directory(path) => Directory::from(path.to_string()),
            Self::Whole => Directory::default(),
        };
        let files = store.files().find_under(&directory)?;
        let code = files.into_iter().filter(|file| !file.test && file.language.is_some());
        Ok(code.map(|file| file.path).collect())
    }

    /// `text`, with it where `{subject}` stands: `{subject}/` is nothing for all of the code, and `{subject}`
    /// alone the root.
    pub(crate) fn fill(&self, text: &str) -> String {
        match self {
            Self::Directory(path) => text.replace(SUBJECT, path.as_str()),
            Self::Whole => text.replace(&format!("{SUBJECT}/"), "").replace(SUBJECT, "."),
        }
    }
}
