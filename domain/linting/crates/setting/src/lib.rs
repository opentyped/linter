//! A line of the spec as its reader reads it, a rule or the spec itself, which refuses what was written and never
//! read. A rule is compiled with it, so it knows nothing else of the spec.

mod arguments;
mod fault;
mod properties;
mod property;
mod read;
mod refusal;
mod setting;
mod value;

pub use refusal::Refusal;
pub use setting::Setting;
pub use value::{Float, Value};
