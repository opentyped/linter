//! Runs what reads a language's manifests: a WASM module that is given the text of one, says what
//! is in it, and can do nothing else.

mod bindings;
mod packager;

pub use bindings::aliaser::opentyped::packages::aliases::{Alias, Aliasing, Covers, Other, Spot};
#[doc(hidden)]
pub use bindings::opentyped::packages::manifests;
pub use bindings::opentyped::packages::manifests::{
    Dependency, Entry, Manifest, Offer, Parent, Place, Purpose, Reach, Replacement, Source,
    Version, Workspace,
};
pub use packager::Packager;
