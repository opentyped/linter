//! What the manifests of a project say together: its packages, which of them are worked on as one,
//! what one takes from another, and the names there are for its own files.

mod answer;
mod config;
mod coverage;
mod ecosystem;
mod exports;
mod glob;
mod lead;
mod location;
mod mapping;
mod mappings;
mod members;
mod pack;
mod package;
mod packages;
mod pattern;
mod project;
mod settings;
mod settle;
mod workspace;

pub use ecosystem::Ecosystem;
pub use pack::Pack;
pub use pack::{
    aliaser::opentyped::packages::aliases::{Alias as Said, Aliasing, Covers, Other, Spot},
    opentyped::packages::manifests::{
        Dependency, Entry, Manifest, Offer, Parent, Place, Purpose, Reach, Replacement, Source,
        Version,
    },
};
pub use package::Package;
pub use packages::Packages;
pub use project::Project;
pub use settings::Settings;
pub use workspace::Workspace;
