//! What can be done with a spec, and what comes of it: the same for who types it and for an agent.

mod accept;
mod add;
mod answer;
mod catalog;
mod check;
mod command;
mod describe;
mod fmt;
mod forget;
mod gaps;
mod lock;
mod overview;
mod place;
mod upgrade;

pub use answer::Answer;
pub use command::{Command, FOR_PEOPLE};
pub use gaps::Max;
