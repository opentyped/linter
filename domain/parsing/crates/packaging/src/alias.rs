//! Names for paths, and the files of a project that give them.

mod aliases;
mod coverage;
mod file;
mod files;
mod kind;
mod relative;

pub(crate) use aliases::{Alias, Aliases};
pub(crate) use coverage::Coverage;
pub(crate) use file::File;
pub use files::Files;
pub(crate) use kind::Kind;
pub(crate) use relative::Relative;
