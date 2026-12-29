//! What can be done with a spec, and what comes of it: the same for who types it and for an agent.

mod add;
mod catalog;
mod check;
mod command;
mod dependencies;
mod describe;
mod format;
mod gaps;
mod output;
mod overview;
mod place;
mod upgrade;

pub use arch::MISSING_SPEC;
pub use command::Command;
pub use describe::Description;
pub use output::Output;
