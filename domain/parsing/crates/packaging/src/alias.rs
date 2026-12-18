//! Names for paths, and the files of a project that give them.

mod coverage;
mod file;
mod files;
mod kind;
mod path;

pub(crate) use coverage::Coverage;
pub(crate) use file::File;
pub use files::Files;
pub(crate) use kind::Kind;
pub(crate) use path::Path;
