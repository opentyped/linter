//! Slash-separated paths, beside the standard library's `path`: the same on every system, as a
//! repository writes them: the directory one is in, what it is below another, and the glob that
//! matches them.

mod below;
mod directory;
mod glob;

pub use below::below;
pub use directory::directory;
pub use glob::Glob;
