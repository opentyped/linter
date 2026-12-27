//! One public error for CLI, HTTP and MCP. Classify at the domain boundary.
//! Only kind, message, reason and details are serialized. Causes stay local.
//! Use `Error::find::<T>()` to inspect a cause and `error::is(&error, &value)` for exact equality.
//! Converting an unclassified `anyhow::Error` keeps its cause available locally and
//! returns `internal` with the message `internal error` to clients.
mod chain;
mod details;
mod macros;
mod report;
mod result;

pub use chain::{chain, find, is};
pub use details::{Details, Field};
#[doc(hidden)]
pub use macros::__bail;
pub use report::{Classify, Kind, ProjectError as Error};
pub use result::{Context, Result, ResultExt, Wrap};

#[cfg(test)]
mod tests;
