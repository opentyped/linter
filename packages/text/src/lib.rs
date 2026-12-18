//! Text as code writes it, beside the standard library's `str`: the words of a name and its case,
//! the names in a text, a term said by itself, a name inside another, the parts of a text
//! outside its groups, and which line of it something is on.

mod case;
mod line;
mod names;
mod parts;
mod says;
mod starts;
mod words;

pub use case::{Case, UnknownCase};
pub use line::Line;
pub use names::{is_letter, names};
pub use parts::parts;
pub use says::says;
pub use starts::starts;
pub use words::words;
