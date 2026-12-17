//! Architects: agents that each judge one thing of a codebase. One is a file that says what it is to
//! do, what it may see and use, and when it is done. None is run here: that is for an agent.

mod architect;
mod judge;
mod order;
mod team;
mod tool;
mod toolbox;

pub use architect::{Architect, Definition, Done, Skill};
pub use order::ordered;
pub use team::Team;
pub use tool::Tool;
pub use toolbox::{Toolbox, fitting};
