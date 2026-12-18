//! Text as code writes it, beside the standard library's `str`: the words of a name and its case,
//! a term said by itself, and a name inside another.

mod case;
mod says;
mod starts;
mod words;

pub use case::{Case, is_letter};
pub use says::says;
pub use starts::starts;
pub use words::words;
