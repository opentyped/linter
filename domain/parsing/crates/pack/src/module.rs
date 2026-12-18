//! The sandboxed module the linter runs: the only part that knows it is run, and how what it
//! answers is sent.

#[doc(hidden)]
pub mod bindings;
mod names;

use bindings::{
    Guest,
    opentyped::packages::aliases as wit,
    opentyped::packages::manifests::{Manifest, Workspace},
};

use crate::{Fit, Pack, Text};

impl<T: Pack> Guest for T {
    fn describe(text: String, above: Vec<String>) -> Result<Manifest, String> {
        let above: Vec<Text> = above.iter().map(|one| Text::from(one.as_str())).collect();
        T::manifest(&Text::from(text.as_str()), &above).map_err(|error| format!("{error:#}"))
    }

    fn gather(text: String) -> Result<Workspace, String> {
        T::workspace(&Text::from(text.as_str())).map_err(|error| format!("{error:#}"))
    }

    fn aliases(name: String, text: String) -> Result<wit::Aliasing, String> {
        let names = T::names(&name, &Text::from(text.as_str()));
        names.map(Into::into).map_err(|error| format!("{error:#}"))
    }

    fn fits(version: Option<String>, needed: String) -> Option<bool> {
        match T::fits(version.as_deref(), &needed) {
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
