//! A node of a spec, the same for who reads the spec and for the rule it configures. A rule is
//! compiled with it, so it knows nothing of the rest of the language.

mod about;
mod config;
mod level;

pub use about::about;
pub use config::{Config, Result};
pub use level::{Level, NoLevel};
