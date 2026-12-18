//! What a rule is written with. A rule is a check and one line:
//!
//! ```ignore
//! fn check(config: &Config, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
//!     let max: u32 = config.prop("max")?;
//!     let mut found = Vec::new();
//!     for path in &place.code {
//!         let long = repository.code(path).declarations().into_iter().filter(|it| it.span.lines > max);
//!         found.extend(long.map(|it| Finding::at(path, it.span.first, "is too long")));
//!     }
//!     Ok(found)
//! }
//!
//! sdk::rule!(check);
//! ```
//!
//! The [`Place`] is where the line is in the spec, and the files there. The [`Repository`] tells of any path
//! what [`File`] is there, what its [`Code`] declares and names, and what its [`Manifest`] needs. The
//! [`Programs`] run what the spec lets the rule run. What is wrong is a [`Finding`]; a line that cannot be
//! checked is a [`Refusal`], said once and not per file. What the rule's file starts with, in `//!`, is what
//! `linter describe` says of it: its name, what it is for, and a block of `kdl` with how a spec says it.

#[doc(hidden)]
pub mod bindings;
mod code;
mod command;
mod declaration;
mod dependency;
mod exit;
mod file;
mod filter;
mod finding;
mod glob;
mod kind;
mod kinds;
mod languages;
mod layer;
mod line;
mod manifest;
mod node;
mod nodes;
mod offer;
mod path;
mod pattern;
mod place;
mod programs;
mod reference;
mod refusal;
mod repository;
mod root;
mod rule;
mod span;
mod symbol;
mod verdict;

pub use bindings::opentyped::linter::code::{Kind, Shape};
#[doc(hidden)]
pub use bindings::{Guest, Request, export};
pub use code::Code;
pub use command::Command;
pub use config::{Config, Level};
pub use declaration::{Declaration, Id, Param, Signature};
pub use dependency::{Dependency, Need, Source, Version};
pub use exit::Exit;
pub use file::{File, Instance, Instances, Package, Unit};
pub use filter::{Filter, Selection};
pub use finding::{Finding, Location};
pub use glob::Glob;
pub use kinds::Kinds;
pub use languages::Languages;
pub use layer::Layer;
pub use line::Line;
pub use manifest::Manifest;
pub use node::Node;
pub use nodes::Nodes;
pub use offer::Offer;
pub use path::Path;
pub use pattern::Pattern;
pub use place::Place;
pub use programs::Programs;
pub use reference::{Name, Origin, Origins, Reference, Target};
pub use refusal::Refusal;
pub use repository::Repository;
pub use root::Root;
pub use rule::{Check, Rule};
pub use span::Span;
pub use symbol::Symbol;
pub use verdict::Verdict;

/// Makes a function the rule of its module. It is said in `lib.rs`.
#[macro_export]
macro_rules! rule {
    ($check:path) => {
        struct Module;

        const RULE: $crate::Rule = $crate::Rule::new(include_str!("lib.rs"), $check);

        impl $crate::Guest for Module {
            fn about() -> String {
                RULE.describe()
            }

            fn check(request: $crate::Request) -> Result<Vec<$crate::bindings::Finding>, String> {
                RULE.serve(request)
            }
        }

        $crate::export!(Module with_types_in $crate::bindings);
    };
}
