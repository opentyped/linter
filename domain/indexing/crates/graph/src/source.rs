//! What reading found: all the code there is, what is declared in it, and what its imports give.

mod arity;
mod code;
mod declaration;
mod declarations;
mod parts;

pub(crate) use arity::Arity;
pub(crate) use code::Code;
pub(crate) use declaration::Declaration;
pub(crate) use declarations::{Declarations, Globals, Namespace, Wholes};
pub(crate) use parts::Parts;
