//! Names for paths, and the files of a project that give them.

mod aliases;
mod coverage;
mod file;
mod files;
mod map;
mod relative;

pub(crate) use aliases::{Alias, Aliases};
pub(crate) use coverage::Coverage;
pub(crate) use file::File;
pub use files::Files;
pub(crate) use map::FileMap;
pub(crate) use relative::Relative;
