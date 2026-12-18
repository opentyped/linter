//! What a rule is written with. A rule is a function and one line:
//!
//! ```ignore
//! fn check(config: &Config, project: &Project) -> Result {
//!     let max: u32 = config.prop("max")?;
//!     let mut found = Vec::new();
//!     for file in project.code() {
//!         let long = file.declarations().into_iter().filter(|it| it.lines > max);
//!         found.extend(long.map(|it| file.finding(it.line, "is too long")));
//!     }
//!     Ok(found)
//! }
//!
//! sdk::rule!(check);
//! ```
//!
//! A [`Project`] has files, and a [`File`] tells what is in it: what it declares, the code of that, what
//! it uses, the layers and the package it is in. What is wrong is a [`Finding`].
//!
//! An error is a mistake in `config`: said once, not per file. What the rule's file starts with, in
//! `//!`, is what `linter describe` says of it: its name, what it is for, and a block of
//! `kdl` with how a spec says it.

mod allowed;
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
mod instance;
mod kind;
mod kinds;
mod known;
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
mod project;
mod reference;
mod refusal;
mod root;
mod span;
mod symbol;
mod verdict;

pub use allowed::Allowed;
pub use bindings::opentyped::linter::{
    code::{Kind, Shape},
    files::{Level, Place as Instance},
    packages::Package,
};
#[doc(hidden)]
pub use bindings::{Guest, Request, export};
pub use code::Code;
pub use command::Command;
pub use config::Config;
#[doc(hidden)]
pub use config::about;
pub use declaration::{Declaration, Id, Param, Signature};
pub use dependency::{Dependency, Need, Source, Version};
pub use exit::Exit;
pub use file::File;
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
pub use project::Project;
#[doc(hidden)]
pub use project::run;
pub use reference::{Name, Origin, Origins, Reference, Target};
pub use refusal::Refusal;
pub use root::Root;
pub use span::Span;
pub use symbol::Symbol;
pub use verdict::Verdict;

/// Makes a function the rule of its module. It is said in `lib.rs`.
#[macro_export]
macro_rules! rule {
    ($check:path) => {
        struct Module;

        impl $crate::Guest for Module {
            fn about() -> String {
                $crate::about(include_str!("lib.rs"))
            }

            fn check(request: $crate::Request) -> Result<Vec<$crate::bindings::Finding>, String> {
                $crate::run($check, request)
            }
        }

        $crate::export!(Module with_types_in $crate::bindings);
    };
}
