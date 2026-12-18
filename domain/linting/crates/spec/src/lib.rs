//! `arch.spec`, read: the modules a codebase is checked with, its layers, and the checks that
//! apply in them. `about.rs` says how one is written.

mod about;
mod chain;
mod description;
mod file;
mod files;
mod format;
mod instance;
mod layer;
mod layers;
mod line;
mod lock;
mod name;
mod named;
mod node;
mod overlap;
mod parse;
mod path;
mod pattern;
mod patterns;
mod place;
mod quoted;
mod spec;
mod unmatched;

pub use about::{about, word};
pub use chain::Chain;
pub use config::Level;
pub use description::Description;
pub use file::File;
pub use files::Files;
pub use layer::Layer;
pub use layers::Layers;
pub use line::Line;
pub use lock::Lock;
pub use name::Name;
pub use named::Named;
pub use overlap::Overlap;
pub use path::Path;
pub use pattern::Pattern;
pub use patterns::Patterns;
pub use place::Place;
pub use quoted::Quoted;
pub use spec::{Check, Paths, Rule, Spec, Spoken};
pub use unmatched::Unmatched;
