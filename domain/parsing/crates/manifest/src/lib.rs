//! What the manifests of a project say together: its packages, which of them are worked on as one,
//! what one takes from another, and the names there are for its own files.

mod alias;
mod ecosystem;
mod package;
mod packages;
mod pattern;
mod settings;
mod settle;
mod tree;
mod workspace;

pub use ecosystem::Ecosystem;
pub use package::Package;
pub use packages::Packages;
pub use settings::Settings;
pub use tree::Tree;
pub use workspace::Workspace;
