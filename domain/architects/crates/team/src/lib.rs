//! The architects of a repository: agents that each judge one thing of a codebase. One is a file that says what
//! it is to do, what it may see and use, and when it is done. Their team is asked three `Question`s, as tools of
//! the MCP server and as commands: who they are and whose work holds, in which order to start them, and what one
//! is told. None is run here: an agent starts each as one of its own, as the plan says.

mod architect;
mod brief;
mod builtin;
mod code;
mod done;
mod plan;
mod question;
mod refusal;
mod repository;
mod roster;
mod spec;
mod subject;
mod team;
mod template;

pub use architect::{Architect, Name};
pub(crate) use brief::Brief;
pub(crate) use plan::Plan;
pub use question::Question;
pub(crate) use refusal::Refusal;
pub(crate) use roster::Roster;
pub(crate) use subject::Subject;
pub use team::Team;
pub(crate) use template::Template;
