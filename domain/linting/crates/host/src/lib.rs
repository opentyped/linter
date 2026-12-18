//! Lints a repository: runs each check of its arch.spec with its rule, a WASM module, and
//! judges what they find into one report. A rule reads the repository, asks what it may of its
//! code, runs the programs the spec lets it, and answers findings. It can do nothing else
//! itself: no writing, no network, no environment. A program it runs is the system's, run as
//! the person would run it.

mod contract;
mod finding;
mod guest;
mod judge;
mod lint;
mod module;
mod modules;
mod places;
mod process;
mod report;
mod repository;
mod trust;
mod verdict;

pub use finding::{Finding, line::Line};
pub use lint::lint;
pub use module::describe;
pub use modules::ModuleMap;
pub use places::Places;
pub use report::Report;
pub use repository::Repository;
pub use trust::Trust;
