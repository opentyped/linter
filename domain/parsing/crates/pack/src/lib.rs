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
mod fit;
pub mod json;
mod key;
mod line;
mod mapping;
#[doc(hidden)]
pub mod module;
mod pack;
mod package;
mod path;
mod pattern;
mod range;
mod refusal;
mod replacement;
mod stated;
mod text;
pub mod toml;
mod version;
mod workspace;

pub use dependency::{Called, Dependency, Purpose, Source};
pub use fit::Fit;
pub use key::Key;
pub use line::Line;
pub use mapping::{Alias, Coverage, Location, Mapping, Reference};
#[doc(hidden)]
pub use module::bindings::export;
pub use pack::Pack;
pub use package::{Entry, Layout, Package, Parent, Visibility};
pub use path::Path;
pub use pattern::Pattern;
pub use range::Range;
pub use replacement::Replacement;
pub use stated::Stated;
pub use text::Text;
pub use version::Version;
pub use workspace::{Linking, Members, Offer, Offers, Reach, Workspace};
