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

#[doc(hidden)]
pub mod bindings;
mod declaration;
mod file;
mod finding;
mod known;
mod line;
mod package;
mod path;
mod place;
mod program;
mod project;
mod reference;
mod refusal;
mod verdict;

pub use bindings::opentyped::linter::{
    code::{Declaration, Declared, Kind, Name, Origin, Param, Piece, Reference, Shape, Target},
    files::{Level, Place},
    packages::{Dependency, Offer, Package, Purpose, Source, Version},
};
#[doc(hidden)]
pub use bindings::{Guest, Request, export};
pub use config::Config;
#[doc(hidden)]
pub use config::about;
pub use file::File;
pub use finding::{Finding, Location};
pub use line::Line;
pub use package::Manifest;
pub use path::Path;
pub use place::Allowed;
pub use program::Output;
#[doc(hidden)]
pub use project::run;
pub use project::{Layer, Project};
pub use refusal::Refusal;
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
