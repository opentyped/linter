//! What the manifests of a project say together: its packages, which of them are worked on as one,
//! what one takes from another, and the names there are for its own files.

pub mod alias;
mod contract;
mod inheritance;
mod listing;
mod manifests;
mod membership;
mod pack;
mod package;
mod packages;
mod project;
mod resolution;
mod wildcard;
mod workspace;
mod workspaces;

pub use contract::manifests::{
    Dependency, Entry, Linking, Name, Offer, Offers, Parent, Place, Purpose, Reach, Replacement,
    Requirement, Source, Version, Visibility,
};
pub use listing::Listing;
pub use pack::Pack;
pub use package::Package;
pub use packages::Packages;
pub use project::Project;
pub use workspace::Workspace;
pub use workspaces::{WorkspaceId, Workspaces};
