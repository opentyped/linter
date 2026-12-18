//! `arch.spec`, read: the modules a codebase is checked with, its layers, and the checks that
//! apply in them. `glossary.rs` says how one is written.

mod add;
mod address;
mod check;
mod document;
mod form;
mod glob;
mod globs;
mod glossary;
mod keyword;
pub mod layer;
mod layers;
mod line;
mod lock;
mod module;
mod name;
mod path;
mod quoted;
mod refusal;
pub mod rule;
mod rules;
mod scope;
mod section;
mod spec;
mod stored;

pub use add::{Added, add};
pub use address::Address;
pub use check::Check;
pub use form::format;
pub use glob::Glob;
pub use globs::Globs;
pub use glossary::Glossary;
pub use layer::Layer;
pub use layers::Layers;
pub use line::Line;
pub use lock::{Digest, DigestMap, Lock};
pub use module::Module;
pub use name::Name;
pub use path::Path;
pub use quoted::Quoted;
pub use refusal::Refusal;
pub use rule::Rule;
pub use rules::Rules;
pub use scope::Scope;
pub use spec::Spec;
pub use stored::Stored;
