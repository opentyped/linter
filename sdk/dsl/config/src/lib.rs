//! A node of a spec, the same for who reads the spec and for the rule it configures. A rule is
//! compiled with it, so it knows nothing of the rest of the language.

mod config;

pub use config::{Config, Result};
