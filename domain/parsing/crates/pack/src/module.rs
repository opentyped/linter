//! The sandboxed module the linter runs: the only part that knows it is run, and how what it
//! answers is sent.

#[doc(hidden)]
pub mod bindings;
mod names;

use bindings::{Guest, opentyped::packages::aliases};

use crate::{Fit, Pack, Package, Text, Workspace};

impl<T: Pack> Guest for T {
    fn manifest(text: String, above: Vec<String>) -> Result<Package, String> {
        let above: Vec<Text> = above.iter().map(|one| Text::from(one.as_str())).collect();
        let package = <T as Pack>::manifest(&Text::from(text.as_str()), &above);
        package.map_err(|error| format!("{error:#}"))
    }

    fn workspace(text: String) -> Result<Workspace, String> {
        let workspace = <T as Pack>::workspace(&Text::from(text.as_str()));
        workspace.map_err(|error| format!("{error:#}"))
    }

    fn aliases(name: String, text: String) -> Result<aliases::Aliasing, String> {
        let names = T::names(&name, &Text::from(text.as_str()));
        names.map(Into::into).map_err(|error| format!("{error:#}"))
    }

    fn fits(version: Option<String>, range: String) -> Fit {
        <T as Pack>::fits(version.as_deref(), &range)
    }
}

/// Makes a [`Pack`] the module the linter runs.
#[macro_export]
macro_rules! module {
    ($pack:ident) => {
        $crate::export!($pack with_types_in $crate::module::bindings);
    };
}
