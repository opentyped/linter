//! Split and format identifiers, match terms, and shorten text to whole lines.
//!
//! ```
//! use text::Case;
//!
//! let name = "parseHTTPResponse";
//! assert!(!Case::Snake.holds(name));
//! assert_eq!(Case::Snake.write(name), "parse_http_response");
//! ```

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
