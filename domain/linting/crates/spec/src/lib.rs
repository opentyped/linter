//! `stopslop.spec`, read: the modules a codebase is checked with, its layers, and the checks that
//! apply in them. `glossary.rs` says how one is written.

mod add;
mod address;
mod document;
mod form;
mod globs;
mod glossary;
mod keyword;
pub mod layer;
mod layers;
mod line;
mod literal;
mod lock;
mod mistake;
mod module;
mod name;
mod node;
mod path;
pub mod rule;
mod rules;
mod scope;
mod section;
mod spec;
mod stored;

pub use add::{Added, add};
pub use address::Address;
pub use document::syntax;
pub use form::format;
pub use globs::Globs;
pub use glossary::Glossary;
pub use layer::Layer;
pub use layers::Layers;
pub use line::Line;
pub use literal::Literal;
pub use lock::{DigestMap, Lock};
pub use mistake::Mistake;
pub use module::Module;
pub use name::Name;
pub use node::Statement;
pub use path::Path;
pub use rule::Rule;
pub use rules::Rules;
pub use scope::Scope;
pub use spec::Spec;
pub use stored::Stored;
