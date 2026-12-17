//! Has architects work: each is a conversation with a model, which has tools and is told when it is done by the
//! linter. Several are had at once.

mod hands;
mod parts;
mod run;
mod work;

pub use run::Run;
pub use work::{Limits, Outcome};
