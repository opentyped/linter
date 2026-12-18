//! What every pack is written with: one package manager taught to the linter. A pack is a type
//! that answers the questions its manager has, and one line:
//!
//! ```ignore
//! struct Shelf;
//!
//! impl pack::Pack for Shelf {
//!     fn manifest(text: &str, above: &[String]) -> anyhow::Result<pack::Manifest> {
//!         …
//!     }
//! }
//!
//! pack::module!(Shelf);
//! ```
//!
//! What it does not answer is answered for it: `workspace`, `names` and `fits` as much as
//! `manifest`.

mod fit;
pub mod json;
mod line;
mod manifest;
#[doc(hidden)]
pub mod module;
mod pack;
mod refusal;
pub mod toml;

pub use fit::Fit;
pub use line::line;
#[doc(hidden)]
pub use module::bindings::export;
pub use module::bindings::opentyped::packages::aliases::{Alias, Aliasing, Covers, Other, Spot};
pub use module::bindings::opentyped::packages::manifests::{
    Dependency, Entry, Manifest, Offer, Parent, Place, Purpose, Reach, Replacement, Source,
    Version, Workspace,
};
pub use pack::Pack;
