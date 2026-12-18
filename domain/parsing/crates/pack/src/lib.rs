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
//! pack::module!(Shelf);
//! ```
//!
//! What it does not answer is answered for it: `workspace`, `names` and `fits` as much as
//! `manifest`.

mod dependency;
pub mod json;
mod key;
mod line;
mod mapping;
#[doc(hidden)]
pub mod module;
mod pack;
mod package;
mod path;
mod replacement;
mod text;
pub mod toml;
mod version;
mod workspace;

pub use key::Key;
pub use line::Line;
pub use mapping::{Alias, Coverage, Location, Mapping, Reference};
#[doc(hidden)]
pub use module::bindings::export;
pub use module::bindings::opentyped::packages::manifests::{
    Dependency, Fit, Linking, Members, Name, Offer, Offers, Pattern, Purpose, Reach, Replacement,
    Requirement, Source, Version, Visibility, Workspace,
};
pub use pack::Pack;
pub use package::{Entry, Layout, Package, Parent};
pub use path::Path;
pub use text::Text;
