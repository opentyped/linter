//! What reading found: all the code there is, what is declared in it, and what its imports give.

mod arity;
mod code;
mod declaration;
mod declarations;
mod file;
mod files;
mod parts;

pub(crate) use arity::ArityMap;
pub(crate) use code::Code;
pub(crate) use declaration::Declaration;
pub(crate) use declarations::{Declarations, Globals, Namespace, Overloads, WholeMap};
pub use file::File;
pub(crate) use files::Files;
pub(crate) use parts::PartMap;
