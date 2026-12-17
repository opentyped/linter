//! Has architects work: each is an agent with tools, which is told when it is done by the linter. Several work at
//! once.

mod endpoint;
mod hands;
mod parts;
mod run;
mod watch;
mod work;

pub use endpoint::Endpoint;
pub use run::Run;
pub use work::{Limits, Outcome};
