//! Slash-separated paths, beside the standard library's `path`: the same on every system, as a
//! repository writes them, and the glob that matches them.

mod glob;

pub use glob::Glob;
