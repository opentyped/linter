//! What a rule is written with. A rule is a check and one line:
//!
//! ```ignore
//! fn check(setting: &Setting, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
//!     let max: u32 = setting.property("max")?;
//!     let mut found = Vec::new();
//!     for path in &place.sources {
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
//! checked is a [`Refusal`], said once and not per file. A [`Filter`] takes the files a line's paths name, and a
//! [`Pattern`] the names, packages and calls its words name. What the rule's file starts with, in `//!`, is what
//! `linter describe` says of it: its name, what it is for, and a block of `kdl` with how a spec says it.

#[doc(hidden)]
pub mod bindings;
pub mod code;
pub mod declaration;
pub mod dependency;
pub mod file;
mod filter;
mod finding;
mod instance;
mod instances;
pub mod layer;
mod line;
pub mod manifest;
mod path;
pub mod pattern;
mod place;
pub mod programs;
pub mod reference;
mod refusal;
mod repository;
mod rule;
mod verdict;

pub use code::Code;
pub use declaration::Declaration;
pub use dependency::Dependency;
pub use file::File;
pub use filter::Filter;
pub use finding::Finding;
pub use instance::Instance;
pub use instances::Instances;
pub use layer::Layer;
pub use line::Line;
pub use manifest::Manifest;
pub use path::Path;
pub use pattern::Pattern;
pub use place::Place;
pub use programs::Programs;
pub use reference::Reference;
pub use refusal::Refusal;
pub use repository::Repository;
#[doc(hidden)]
pub use rule::serve;
#[doc(hidden)]
pub use setting::about;
pub use setting::{Setting, Value};
pub use verdict::Verdict;
