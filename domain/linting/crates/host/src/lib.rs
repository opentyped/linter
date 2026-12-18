//! Lints a repository: runs each check of its arch.spec with its rule, a WASM module, and
//! judges what they find into one report. A rule reads the repository, asks what it may of its
//! code, runs the programs the spec lets it, and answers findings. It can do nothing else
//! itself: no writing, no network, no environment. A program it runs is the system's, run as
//! the person would run it.

mod bindings;
mod guest;
mod judge;
mod layout;
mod lint;
mod module;
mod report;
mod repository;
mod request;
mod trust;
mod verdict;

pub use layout::Layout;
pub use lint::lint;
pub use module::{describe, map::ModuleMap};
pub use report::{Report, finding::Finding, line::Line};
pub use repository::Repository;
pub use trust::Trust;
