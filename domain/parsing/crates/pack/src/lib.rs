//! What every pack is written with: one package manager taught to the linter. A pack is a type
//! that answers the questions its manager has, and one line:
//!
//! ```ignore
//! struct Shelf;
//!
//! impl pack::Pack for Shelf {
//!     fn manifest(text: &pack::Text, above: &[pack::Text]) -> anyhow::Result<pack::Package> {
//!         …
//!     }
//! }
//!
//! pack::guest!(Shelf);
//! ```
//!
//! What it does not answer is answered for it: `workspace`, `mapping` and `fits` as much as
//! `manifest`.

mod dependency;
#[doc(hidden)]
pub mod guest;
pub mod json;
mod key;
mod line;
pub mod mapping;
mod pack;
mod package;
mod replacement;
mod text;
pub mod toml;
mod version;
mod workspace;

#[doc(hidden)]
pub use guest::bindings::export;
pub use guest::bindings::opentyped::packages::manifests::{
    Dependency, Entry, Fit, Layout, Linking, Members, Name, Offer, Offers, Package, Parent,
    Pattern, Place, Purpose, Reach, Replacement, Requirement, Source, Version, Visibility,
    Workspace,
};
pub use key::Key;
pub use line::Line;
pub use pack::Pack;
pub use text::Text;
