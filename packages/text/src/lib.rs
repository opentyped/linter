//! Text as code writes it, beside the standard library's `str`: the words of a name and its case,
//! the names in a text, a term said by itself, a name inside another, the parts of a text outside
//! its groups, a text on one line, and a text shortened to whole lines.

mod case;
mod flat;
mod names;
mod parts;
mod says;
mod shorten;
mod starts;
mod words;

pub use case::{Case, UnknownCase};
pub use flat::{flat, same_ignoring_whitespace};
pub use names::{is_letter, names};
pub use parts::parts;
pub use says::says;
pub use shorten::shorten;
pub use starts::starts;
pub use words::words;
