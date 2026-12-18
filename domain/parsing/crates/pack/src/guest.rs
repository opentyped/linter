//! The guest the linter runs in its sandbox: the only part that knows it is run, and how what it
//! answers is sent.

#[doc(hidden)]
pub mod bindings;

use bindings::Guest;

use crate::{Fit, Manifest, Pack, Text, Workspace, alias::Settings};

impl<T: Pack> Guest for T {
    fn manifest(text: String, above: Vec<String>) -> Result<Manifest, String> {
        let above: Vec<Text> = above.iter().map(|one| Text::from(one.as_str())).collect();
        let package = <T as Pack>::manifest(&Text::from(text.as_str()), &above);
        package.map_err(|error| format!("{error:#}"))
    }

    fn workspace(text: String) -> Result<Workspace, String> {
        let workspace = <T as Pack>::workspace(&Text::from(text.as_str()));
        workspace.map_err(|error| format!("{error:#}"))
    }

    fn alias_file(name: String, text: String) -> Result<Settings, String> {
        let settings = <T as Pack>::alias_file(&name, &Text::from(text.as_str()));
        settings.map_err(|error| format!("{error:#}"))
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
