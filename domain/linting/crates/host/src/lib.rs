//! Lints a repository: runs each check of its arch.spec with its rule, a WASM module, and
//! judges what they find into one report. A rule reads the repository, asks what it may of its
//! code, runs the programs the spec lets it, and answers findings. It can do nothing else: no
//! writing, no network, no environment.

mod allows;
mod bindings;
mod codebase;
mod excepts;
mod fault;
mod finding;
mod guest;
mod layout;
mod line;
mod lint;
mod module;
mod modules;
mod outcome;
mod permission;
mod program;
mod refusal;
mod rejection;
mod report;
mod repository;
mod request;
mod shell;
mod trust;

pub use finding::Finding;
pub use layout::locate;
pub use line::Line;
pub use lint::lint;
pub use module::describe;
pub use modules::ModuleMap;
pub use report::Report;
pub use repository::Repository;
pub use trust::Trust;
