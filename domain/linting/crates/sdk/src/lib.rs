//! What a rule is written with. A rule is a check and one line:
//!
//! ```ignore
//! use sdk::{Context, Finding, Verdict};
//!
//! fn check(ctx: &Context) -> Verdict {
//!     let max: u32 = ctx.setting.property("max")?;
//!     let mut found = Vec::new();
//!     for path in &ctx.area.sources {
//!         let long = ctx.repository.code(path).declarations().into_iter().filter(|it| it.span.lines > max);
//!         found.extend(long.map(|it| Finding::at(path, it.span.first, "is too long")));
//!     }
//!     Ok(found)
//! }
//!
//! sdk::rule!(check);
//! ```
//!
//! The [`Area`] is where the line is in the spec, and the files there. The [`Repository`] tells of any path
//! what [`File`] is there, what its [`Code`] declares and names, and what its [`Manifest`] needs. The
//! [`Programs`] run what the spec lets the rule run. What is wrong is a [`Finding`]; a line that cannot be
//! checked is a [`Refusal`], said once and not per file. A [`Filter`] takes the files a line's paths name, and a
//! [`name::Pattern`] the names, packages and calls its words name. What the rule's file says of itself, its inner doc, is what
//! `stopslop describe` says of it: its name, what it is for, and a block of `kdl` with how a spec says it.

mod area;
pub mod code;
#[doc(hidden)]
pub mod contract;
pub mod declaration;
pub mod dependency;
pub mod file;
mod filter;
mod finding;
mod languages;
pub mod layer;
pub mod manifest;
mod modules;
pub mod name;
mod offer;
mod path;
pub mod programs;
pub mod reference;
mod refusal;
pub mod repository;
mod rule;
mod symbol;
mod verdict;

pub use area::Area;
pub use code::Code;
pub use declaration::Declaration;
pub use dependency::Dependency;
pub use file::File;
pub use filter::Filter;
pub use finding::{Finding, FindingGroups};
pub use languages::Languages;
pub use layer::Layer;
pub use manifest::Manifest;
pub use modules::Modules;
pub use name::Name;
pub use offer::Offer;
pub use path::Path;
pub use position::Line;
pub use programs::Programs;
pub use reference::Reference;
pub use refusal::Refusal;
pub use repository::Repository;
pub use rule::{Context, about};
#[doc(hidden)]
pub use rule::{serve, serve_with_targets};
pub use setting::{Setting, Value};
pub use symbol::Symbol;
pub use verdict::Verdict;
