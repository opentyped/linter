//! Slash-separated paths, beside the standard library's `path`: the same on every system, as a
//! repository writes them: the directory one is in, and the glob that matches them.

mod directory;
mod glob;

pub use directory::directory;
pub use glob::Glob;
