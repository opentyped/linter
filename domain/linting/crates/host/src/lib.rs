//! Runs rules. A rule is a WASM component that reads the repository and the graph, runs
//! the programs the spec names, and answers findings. It can do nothing else: no writing,
//! no network, no environment.

mod allows;
mod bindings;
mod code;
mod excepts;
mod fault;
mod finding;
mod guest;
mod layout;
mod line;
mod lint;
mod located;
mod module;
mod modules;
mod outcome;
mod packages;
mod permission;
mod program;
mod refusal;
mod rejection;
mod report;
mod repository;
mod scope;
mod shell;
mod trust;

pub use finding::Finding;
pub use line::Line;
pub use lint::lint;
pub use located::located;
pub use module::describe;
pub use modules::ModuleMap;
pub use report::Report;
pub use repository::Repository;
pub use trust::Trust;
