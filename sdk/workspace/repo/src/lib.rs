//! A repository under a spec: opened with the modules its spec names, checked, locked.

mod files;
mod repo;
mod start;

pub use host::{Finding, Findings, Project, located};
pub use repo::{Checked, Repo, cache};
pub use spec::Lock;
pub use start::start;
