//! Runs rules. A rule is a WASM component that reads the repository and the graph, runs
//! the programs the spec names, and answers findings. It can do nothing else: no writing,
//! no network, no environment.

mod allows;
mod bindings;
mod code;
mod excepts;
mod fault;
mod finding;
mod layout;
mod line;
mod located;
mod packages;
mod processes;
mod project;
mod report;
mod runner;
mod state;

pub use finding::Finding;
pub use line::Line;
pub use located::located;
pub use project::Project;
pub use report::Report;
pub use runner::{Programs, Runner, about};
