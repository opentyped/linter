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

pub mod alias;
mod dependency;
#[doc(hidden)]
pub mod guest;
pub mod json;
mod key;
mod manifest;
mod pack;
mod replacement;
mod text;
pub mod toml;
mod version;
mod workspace;

pub use dependency::{Dependency, Name, Purpose, Source};
#[doc(hidden)]
pub use guest::bindings::export;
pub use key::Key;
pub use manifest::{Entry, Layout, Manifest, Parent, Place, Visibility};
pub use pack::Pack;
pub use replacement::Replacement;
pub use text::{Line, Text};
pub use version::{Fit, Requirement, Version};
pub use workspace::{Linking, Members, Offer, Offers, Pattern, Reach, Workspace};
