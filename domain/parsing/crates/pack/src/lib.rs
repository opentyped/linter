//! What every pack is written with: one package manager taught to the linter. A pack is a type
//! that answers the questions its manager has, and one line:
//!
//! ```ignore
//! struct Shelf;
//!
//! impl pack::Pack for Shelf {
//!     fn manifest(text: &pack::Text, above: &[pack::Text]) -> anyhow::Result<pack::Manifest> {
//!         …
//!     }
//! }
//!
//! pack::guest!(Shelf);
//! ```
//!
//! What it does not answer is answered for it: `workspace`, `alias_file` and `fits` as much as
//! `manifest`.

pub mod contract;
mod guest;
pub mod json;
mod key;
mod pack;
mod text;
pub mod toml;

#[doc(hidden)]
pub use contract::export;
pub use contract::manifests::{
    Dependency, Entry, Fit, Layout, Linking, Manifest, Members, Name, Offer, Offers, Parent,
    Pattern, Place, Purpose, Reach, Replacement, Requirement, Source, Version, Visibility,
    Workspace,
};
pub use key::Key;
pub use pack::Pack;
pub use position::Line;

pub use self::text::Text;
