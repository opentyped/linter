use std::fmt;

/// A question a pack has no answer to, because the linter should not have asked it.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// What a manifest says, of a pack that knows names of paths and no manifest.
    Manifest,
    /// What a workspace file says, of a manager that has no such file.
    Workspace,
    /// Which names a file gives to paths, where nothing of the manager gives such names.
    Names,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Manifest => "there is no manifest to read",
            Self::Workspace => "this manager has no such file",
            Self::Names => "nothing here has such names",
        })
    }
}

impl std::error::Error for Refusal {}
