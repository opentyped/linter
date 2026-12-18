//! A node of a spec, the same for who reads the spec and for the rule it configures. A rule is
//! compiled with it, so it knows nothing of the rest of the language.

mod arguments;
mod config;
mod doc;
mod fault;
mod level;
mod mark;
mod properties;
mod property;
mod refusal;
mod value;

pub use config::Config;
pub use doc::doc;
pub use level::{Level, NoLevel};
pub use refusal::Refusal;
pub use value::Value;
