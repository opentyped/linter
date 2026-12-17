//! What a pack is written with. A pack is a function and one line:
//!
//! ```ignore
//! /// What the manifest that is `text`, and inherits from those `above`, says.
//! fn read(text: &str, above: &[String]) -> anyhow::Result<pack::Manifest> {
//!     …
//! }
//!
//! pack::packager!(read);
//! ```
//!
//! `packager!(read, fits = fits)` says which versions will do as well, and `gather = gather` what
//! a file that is only a workspace says. `aliases = aliases` is what one calls
//! files of the project: alone, where a language has no manifests.

#[doc(hidden)]
pub mod bindings;
pub mod json;
mod line;
mod manifest;
pub mod toml;
mod unsaid;

pub use bindings::opentyped::packages::aliases::{Alias, Aliasing, Covers, Other, Spot};
pub use bindings::opentyped::packages::manifests::{
    Dependency, Entry, Manifest, Offer, Parent, Place, Purpose, Reach, Replacement, Source,
    Version, Workspace,
};
#[doc(hidden)]
pub use bindings::{Guest, export};
pub use line::line;
#[doc(hidden)]
pub use unsaid::{none, nothing, unknown, unmarked, unread};

/// Makes a function the packager of its module.
#[macro_export]
macro_rules! packager {
    ($read:path $(, fits = $fits:path)? $(, gather = $gather:path)? $(, aliases = $aliases:path)?) => {
        struct Module;

        impl $crate::Guest for Module {
            fn describe(
                text: String,
                above: Vec<String>,
            ) -> Result<$crate::Manifest, String> {
                $read($crate::unmarked(&text), &above).map_err(|error| format!("{error:#}"))
            }

            fn gather(text: String) -> Result<$crate::Workspace, String> {
                $crate::packager!(@given $($gather,)? $crate::nothing)($crate::unmarked(&text))
                    .map_err(|error| format!("{error:#}"))
            }

            fn aliases(name: String, text: String) -> Result<$crate::Aliasing, String> {
                let text = $crate::unmarked(&text);
                $crate::packager!(@given $($aliases,)? $crate::none)(&name, text)
                    .map_err(|error| format!("{error:#}"))
            }

            fn fits(version: Option<String>, needed: String) -> Option<bool> {
                $crate::packager!(@given $($fits,)? $crate::unknown)(version.as_deref(), &needed)
            }
        }

        $crate::export!(Module with_types_in $crate::bindings);
    };
    (aliases = $aliases:path) => {
        $crate::packager!($crate::unread, aliases = $aliases);
    };
    (@given $given:path, $other:path) => { $given };
    (@given $other:path) => { $other };
}
