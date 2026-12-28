//! Bounded reads beneath a directory and writes to a reader that may go away.

mod line;
mod rooted;

pub use line::{line, written};
pub use rooted::{RootedError, read_rooted};
