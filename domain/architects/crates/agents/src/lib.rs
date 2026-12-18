//! Architects: agents that each judge one thing of a codebase. One is a file that says what it is to
//! do, what it may see and use, and when it is done. None is run here: an agent starts each as one of its
//! own, as the plan says, with the tools of this server.

mod architect;
mod brief;
mod builtin;
mod condition;
mod defect;
mod lack;
mod name;
mod order;
mod outside;
mod path;
mod plan;
mod question;
mod refusal;
mod roster;
mod rule;
mod skill;
mod status;
mod subject;
mod team;
mod template;

pub(crate) use architect::Architect;
pub(crate) use brief::Brief;
pub(crate) use condition::Condition;
pub(crate) use defect::Defect;
pub(crate) use lack::Lack;
pub use name::Name;
pub(crate) use order::ordered;
pub(crate) use path::Path;
pub(crate) use plan::Plan;
pub use question::{Question, order};
pub(crate) use refusal::Refusal;
pub(crate) use roster::Roster;
pub(crate) use rule::Rule;
pub(crate) use skill::Skill;
pub(crate) use status::Status;
pub(crate) use subject::Subject;
pub(crate) use team::Team;
pub(crate) use template::Template;
