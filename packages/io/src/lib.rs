//! What is written and read, beside the standard library's `io`: a line said to a reader that may go
//! away.

mod line;

pub use line::{line, written};
