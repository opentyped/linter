//! A line of the spec as its rule reads it, which refuses what was written and never read; and what a file says
//! of itself. A rule is compiled with it, so it knows nothing else of the spec.

mod about;
mod arguments;
mod fault;
mod float;
mod properties;
mod property;
mod refusal;
mod setting;
mod tick;
mod value;

pub use about::about;
pub use float::Float;
pub use refusal::Refusal;
pub use setting::Setting;
pub use value::Value;
