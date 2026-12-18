//! The guest the linter runs in its sandbox: the only part that knows it is run, and how what it
//! answers is sent.

#[doc(hidden)]
pub mod bindings;

use bindings::Guest;

use crate::{Fit, Pack, Package, Text, Workspace, mapping::Mapping};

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

    fn mapping(name: String, text: String) -> Result<Mapping, String> {
        let mapping = <T as Pack>::mapping(&name, &Text::from(text.as_str()));
        mapping.map_err(|error| format!("{error:#}"))
    }

    fn fits(version: Option<String>, requirement: String) -> Fit {
        <T as Pack>::fits(version.as_deref(), &requirement)
    }
}

/// Makes a [`Pack`] the guest the linter runs.
#[macro_export]
macro_rules! guest {
    ($pack:ident) => {
        $crate::export!($pack with_types_in $crate::guest::bindings);
    };
}
