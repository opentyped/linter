//! `arch.spec`: the modules a codebase is checked with, its layers, the checks that apply
//! in them. And `arch.lock`, what the spec is locked to.
//!
//! The spec is KDL. Five nodes are its own (`language`, `rule`, `layer`, `ignore`,
//! `tests`); every other is a check, named after the rule that runs it, and may say where it
//! does not count: `except "<path>" reason="<why>"`.

mod layer;
mod lock;
mod node;
mod parse;
mod spec;

pub use layer::{Layer, Located, Place, empty, inside, overlap, place};
pub use lock::Lock;
pub use spec::{Check, Paths, Rule, Spec, Spoken};
