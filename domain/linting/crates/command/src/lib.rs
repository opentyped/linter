//! What can be done with a spec, and what comes of it: the same for who types it and for an agent.

mod accept;
mod add;
mod catalog;
mod check;
mod command;
mod dependencies;
mod describe;
mod forget;
mod format;
mod gaps;
mod lock;
mod output;
mod overview;
mod place;
mod upgrade;

pub use command::Command;
pub use output::Output;
