//! A node of a spec, the same for who reads the spec and for the rule it configures. A rule is
//! compiled with it, so it knows nothing of the rest of the language.

mod config;
mod doc;
mod level;
mod value;

pub use config::{Config, Result};
pub use doc::doc;
pub use level::{Level, NoLevel};
pub use value::Value;
