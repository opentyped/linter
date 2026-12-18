//! The sandboxed module the linter runs: the only part that knows it is run, and how what it
//! answers is sent.

#[doc(hidden)]
pub mod bindings;

use bindings::{
    Guest,
    opentyped::packages::{
        aliases::Aliasing,
        manifests::{Manifest, Workspace},
    },
};

use crate::{Fit, Pack};

impl<T: Pack> Guest for T {
    fn describe(text: String, above: Vec<String>) -> Result<Manifest, String> {
        T::manifest(unmarked(&text), &above).map_err(|error| format!("{error:#}"))
    }

    fn gather(text: String) -> Result<Workspace, String> {
        T::workspace(unmarked(&text)).map_err(|error| format!("{error:#}"))
    }

    fn aliases(name: String, text: String) -> Result<Aliasing, String> {
        T::names(&name, unmarked(&text)).map_err(|error| format!("{error:#}"))
    }

    fn fits(version: Option<String>, needed: String) -> Option<bool> {
        match T::fits(version.as_deref(), &needed) {
            Fit::Yes => Some(true),
            Fit::No => Some(false),
            Fit::Unknown => None,
        }
    }
}

/// `text` without the mark some editors start a file with: it is no part of what is said, and
/// would put every line in the wrong place.
fn unmarked(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// Makes a [`Pack`] the module the linter runs.
#[macro_export]
macro_rules! module {
    ($pack:ident) => {
        $crate::export!($pack with_types_in $crate::module::bindings);
    };
}
