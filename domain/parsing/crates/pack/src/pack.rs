use anyhow::Result;

use crate::{
    Fit, Text,
    module::bindings::opentyped::packages::{
        aliases::Aliasing,
        manifests::{Manifest, Workspace},
    },
    refusal::Refusal,
};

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
        Err(Refusal::Manifest.into())
    }

    /// What the file that is `text`, and only says what a workspace is, says.
    ///
    /// # Errors
    ///
    /// When it cannot be read, or the manager has no such file.
    fn workspace(_: &Text) -> Result<Workspace> {
        Err(Refusal::Workspace.into())
    }

    /// The names the file called `name`, that is `text`, gives to paths.
    ///
    /// # Errors
    ///
    /// When it cannot be read, or nothing of the manager gives such names.
    fn names(_: &str, _: &Text) -> Result<Aliasing> {
        Err(Refusal::Names.into())
    }

    /// Whether a package of `version`, if it says one, is what `range` asks for.
    #[must_use]
    fn fits(_: Option<&str>, _: &str) -> Fit {
        Fit::Unknown
    }
}
