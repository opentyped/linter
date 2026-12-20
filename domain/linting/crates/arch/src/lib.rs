//! What is kept of a repository in `arch/`: its spec, what that is locked to and what was
//! accepted; the linter that holds the repository to it; and the catalog of the release, by which
//! a spec begins and grows.

mod accepted;
mod arch;
pub mod catalog;
mod linter;
mod upgrade;

pub use accepted::Accepted;
pub use arch::{Arch, NoLock};
pub use linter::Linter;
pub use upgrade::upgrade;
