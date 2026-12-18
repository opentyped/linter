//! `arch.spec`, read: the modules a codebase is checked with, its layers, and the checks that
//! apply in them. `about.rs` says how one is written.

mod about;
mod format;
mod kdl;
mod layer;
mod lock;
mod named;
mod node;
mod parse;
mod spec;
mod text;

pub use self::kdl::Quoted;
pub use about::{about, word};
pub use config::Level;
pub use layer::{Layer, Located, Place, empty, inside, overlap, place};
pub use lock::Lock;
pub use named::Named;
pub use spec::{Check, Paths, Rule, Spec, Spoken};
pub use text::Line;
