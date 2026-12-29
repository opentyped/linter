//! Lints a repository: runs each check of its stopslop.spec with its rule, a WASM module, and
//! judges what they find into one report. A rule reads the repository, asks what it may of its
//! code, runs the programs the spec lets it, and answers findings. It can do nothing else
//! itself: no writing, no network, no environment. A program it runs is the system's, run as
//! the person would run it.

mod connections;
mod contract;
mod finding;
mod guest;
mod inspection;
mod judge;
mod lint;
mod module;
mod modules;
mod report;
mod repository;
mod trust;
mod verdict;

pub use connections::{Call, Connections};
pub use finding::Finding;
pub use inspection::Inspection;
pub use lint::{inspect_rules, lint, lint_rules};
pub use module::describe;
pub use modules::ModuleMap;
pub use report::Report;
pub use repository::Repository;
pub use trust::Trust;
