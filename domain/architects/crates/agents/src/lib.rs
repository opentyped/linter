//! Architects: agents that each judge one thing of a codebase. One is a file that says what it is to
//! do, what it may see and use, and when it is done. None is run here: an agent starts each as one of its
//! own, as the plan says, with the tools of this server.

mod architect;
mod judge;
mod order;
mod parts;
mod plan;
mod team;

pub use architect::{Architect, Definition, Done, Looks, Skill};
pub use judge::Judge;
pub use order::ordered;
pub use team::Team;
