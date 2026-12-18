//! Architects: agents that each judge one thing of a codebase. One is a file that says what it is to
//! do, what it may see and use, and when it is done. None is run here: an agent starts each as one of its
//! own, as the plan says, with the tools of this server.

mod architect;
mod order;
mod plan;
mod question;
mod subject;
mod team;

pub(crate) use architect::{Architect, Definition, Done};
pub(crate) use order::ordered;
pub use question::{Question, order};
pub(crate) use team::Team;
