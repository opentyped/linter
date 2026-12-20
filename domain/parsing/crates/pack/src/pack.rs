use anyhow::{Result, bail};

use crate::{Fit, Manifest, Text, Workspace, contract::aliases::Settings};

/// One package manager as the linter knows it: what it answers of the texts it is given. A
/// question its manager has no file for is answered for it.
pub trait Pack {
    /// What the manifest that is `text` says. `above` are the manifests it is under, the nearest
    /// first, as far as the linter found them.
    ///
    /// # Errors
    ///
    /// When it cannot be read, or the manager has no manifest.
    fn manifest(_: &Text, _: &[Text]) -> Result<Manifest> {
        bail!("there is no manifest to read")
    }

    /// What the workspace file that is `text` says: a file that says only what a workspace is.
    ///
    /// # Errors
    ///
    /// When it cannot be read, or the manager has no such file.
    fn workspace(_: &Text) -> Result<Workspace> {
        bail!("this manager has no such file")
    }

    /// What the alias file called `name`, that is `text`, says of names it gives to paths.
    ///
    /// # Errors
    ///
    /// When it cannot be read, or nothing of the manager gives such names.
    fn alias_file(_: &str, _: &Text) -> Result<Settings> {
        bail!("nothing here has such names")
    }

    /// Whether a package of `version`, if it says one, is one that `requirement` takes: both as
    /// written, without the blanks around them.
    #[must_use]
    fn fits(_: Option<&str>, _: &str) -> Fit {
        Fit::Unknown
    }
}
