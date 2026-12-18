//! What can be done with a spec, and what comes of it: the same for who types it and for an agent.

mod add;
mod answer;
mod catalog;
mod command;
mod describe;
mod gaps;
mod lock;
mod offer;
mod overview;
mod place;

pub use answer::Answer;
pub use command::{Command, FOR_PEOPLE};
pub use gaps::Max;
