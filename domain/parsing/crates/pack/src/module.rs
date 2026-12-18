//! The sandboxed module the linter runs: the only part that knows it is run, and how what it
//! answers is sent.

#[doc(hidden)]
pub mod bindings;
mod manifest;
mod names;

use bindings::{
    Guest,
    opentyped::packages::{aliases, manifests},
};

use crate::{Fit, Pack, Range, Text, Version};

impl<T: Pack> Guest for T {
    fn describe(text: String, above: Vec<String>) -> Result<manifests::Manifest, String> {
        let above: Vec<Text> = above.iter().map(|one| Text::from(one.as_str())).collect();
        let package = T::manifest(&Text::from(text.as_str()), &above);
        package.map(Into::into).map_err(|error| format!("{error:#}"))
    }

    fn gather(text: String) -> Result<manifests::Workspace, String> {
        let workspace = T::workspace(&Text::from(text.as_str()));
        workspace.map(Into::into).map_err(|error| format!("{error:#}"))
    }

    fn aliases(name: String, text: String) -> Result<aliases::Aliasing, String> {
        let names = T::names(&name, &Text::from(text.as_str()));
        names.map(Into::into).map_err(|error| format!("{error:#}"))
    }

    fn fits(version: Option<String>, needed: String) -> Option<bool> {
        // The linter asks only of a range a pack said, which is never empty.
        let range = Range::written(Some(&needed))?;
        match T::fits(Version::written(version.as_deref()).as_ref(), &range) {
            Fit::Yes => Some(true),
            Fit::No => Some(false),
            Fit::Unknown => None,
        }
    }
}

/// Makes a [`Pack`] the module the linter runs.
#[macro_export]
macro_rules! module {
    ($pack:ident) => {
        $crate::export!($pack with_types_in $crate::module::bindings);
    };
}
