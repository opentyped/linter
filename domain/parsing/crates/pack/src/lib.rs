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

pub mod json;
mod line;
mod manifest;
#[doc(hidden)]
pub mod module;
pub mod toml;
mod unsaid;

pub use line::line;
pub use module::bindings::opentyped::packages::aliases::{Alias, Aliasing, Covers, Other, Spot};
pub use module::bindings::opentyped::packages::manifests::{
    Dependency, Entry, Manifest, Offer, Parent, Place, Purpose, Reach, Replacement, Source,
    Version, Workspace,
};
#[doc(hidden)]
pub use module::bindings::{Guest, export};
#[doc(hidden)]
pub use unsaid::{none, nothing, unknown, unmarked, unread};
