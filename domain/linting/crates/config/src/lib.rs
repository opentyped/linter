//! A line of the spec as its rule reads it, which refuses what was written and never read; the levels a layer
//! is described at; and what a file says of itself. A rule is compiled with it, so it knows nothing else of the
//! spec.

mod arguments;
mod config;
mod doc;
mod fault;
mod fraction;
mod level;
mod mark;
mod properties;
mod property;
mod refusal;
mod value;

pub use config::Config;
pub use doc::doc;
pub use fraction::Fraction;
pub use level::{Level, NoLevel};
pub use refusal::Refusal;
pub use value::Value;
