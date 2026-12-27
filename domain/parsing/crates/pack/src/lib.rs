//! Register the functions a package manager supports. Missing operations use [`Pack::DEFAULT`].
//!
//! ```ignore
//! fn manifest(text: &pack::Text, above: &[pack::Text]) -> anyhow::Result<pack::Manifest> {
//!     // Parse this manager’s manifest.
//! }
//! pack::guest!(manifest);
//! ```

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
#[doc(hidden)]
pub use guest::Registration;
pub use key::Key;
pub use pack::Pack;
pub use position::Line;
pub use text::Text;
