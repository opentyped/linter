//! Lints a repository: runs each check of its arch.spec with its rule, a WASM module, and
//! judges what they find into one report. A rule reads the repository, asks what it may of its
//! code, runs the programs the spec lets it, and answers findings. It can do nothing else: no
//! writing, no network, no environment.

mod guest;
mod lint;
mod outcome;
mod report;
mod repository;
mod shell;
mod trust;

pub use guest::{layout::locate, module::describe, modules::ModuleMap};
pub use lint::lint;
pub use report::{Report, finding::Finding, line::Line};
pub use repository::Repository;
pub use trust::Trust;
