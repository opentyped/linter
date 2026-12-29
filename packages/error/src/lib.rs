//! One public error for CLI, HTTP and MCP. Classify at the domain boundary.
//! Only kind, message, reason and details are serialized. Causes stay local.
//! Use `Error::find::<T>()` to inspect a cause and `error::is(&error, &value)` for exact equality.
//! Converting an unclassified `anyhow::Error` keeps its cause available locally and
//! returns `internal` with the message `internal error` to clients.
//!
//! ```
//! use error::{Kind, Wrap};
//!
//! let port = "https".parse::<u16>().wrap(Kind::InvalidArgument);
//! let error = port.unwrap_err();
//! assert_eq!(error.kind.http_status(), 400);
//! assert_eq!(error.to_string(), "invalid argument");
//! assert!(error.find::<std::num::ParseIntError>().is_some());
//! ```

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
