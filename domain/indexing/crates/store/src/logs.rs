//! Bounded project event history shared by CLI, MCP and UI processes.
mod capture;
mod entry;
mod query;
mod writer;

pub use capture::{ActivityField, project};
pub use entry::{Entry, append};
pub use query::{Filter, Page, find_page, list};
pub use writer::{Guard, init};
