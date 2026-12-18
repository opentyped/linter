//! What the manifests of a project say together: its packages, which of them are worked on as one,
//! what one takes from another, and the names there are for its own files.

pub mod alias;
mod answer;
mod dependency;
mod exports;
mod glob;
mod manifest;
mod members;
mod name;
mod offers;
mod pack;
mod package;
mod packages;
mod pattern;
mod project;
mod source;
mod tree;
mod workspace;
mod workspaces;

pub use pack::{
    Pack,
    manifests::{
        Dependency, Entry, Fit, Linking, Name, Offer, Offers, Parent, Place, Purpose, Reach,
        Replacement, Requirement, Source, Version, Visibility,
    },
};
pub use package::Package;
pub use packages::Packages;
pub use project::Project;
pub use tree::Tree;
pub use workspace::Workspace;
pub use workspaces::{WorkspaceId, Workspaces};
