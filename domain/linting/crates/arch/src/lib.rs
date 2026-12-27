//! What is kept of a repository in `arch/`: its spec, what that is locked to and what was
//! accepted; the linter that holds the repository to it; and the catalog of the release, by which
//! a spec begins and grows.

mod accepted;
mod arch;
pub mod catalog;
mod database;
mod errors;
mod linter;
mod upgrade;

pub use accepted::{Accepted, Problem};
pub use arch::{Arch, finished};
pub use database::DATABASE;
pub use errors::{MISSING_SPEC, NoLock, invalid_spec};
pub use linter::Linter;
pub use upgrade::upgrade;
