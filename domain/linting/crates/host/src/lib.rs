//! Runs rules. A rule is a WASM component that reads the repository and the graph, runs
//! the programs the spec names, and answers findings. It can do nothing else: no writing,
//! no network, no environment.

mod bindings;
mod code;
mod finding;
mod layout;
mod located;
mod packages;
mod processes;
mod project;
mod runner;
mod state;

pub use finding::{Finding, Findings};
pub use located::located;
pub use project::Project;
pub use runner::{Programs, Runner, about, engine};
