//! What the manifests of a project say together: its packages, which of them are worked on as one,
//! what one takes from another, and the names there are for its own files.

mod ancestry;
mod answer;
mod config;
mod contract;
mod coverage;
mod exports;
mod glob;
mod lead;
mod location;
mod manifests;
mod mapping;
mod mappings;
mod members;
mod membership;
mod name;
mod offers;
mod pack;
mod package;
mod packages;
mod pattern;
mod project;
mod resolve;
mod settings;
mod workspace;

pub use pack::{
    Pack,
    aliaser::opentyped::packages::aliases::{Alias as Said, Aliasing, Covers, Other, Spot},
    opentyped::packages::manifests::{
        Dependency, Entry, Fit, Linking, Manifest, Name, Offer, Offers, Parent, Place, Purpose,
        Reach, Replacement, Requirement, Source, Version, Visibility,
    },
};
pub use package::Package;
pub use packages::Packages;
pub use project::Project;
pub use settings::Settings;
pub use workspace::Workspace;
