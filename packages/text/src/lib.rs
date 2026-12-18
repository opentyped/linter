//! Text as code writes it, beside the standard library's `str`: the words of a name and its case,
//! the names in a text, a term said by itself, a name inside another, and the parts of a text
//! outside its groups.

mod case;
mod names;
mod parts;
mod says;
mod starts;
mod words;

pub use case::{Case, UnknownCase};
pub use names::{is_letter, names};
pub use parts::parts;
pub use says::says;
pub use starts::starts;
pub use words::words;
