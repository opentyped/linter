//! What is kept of a repository in `arch/`: its spec, what that is locked to and what was
//! accepted; and the repository held to it.

mod accepted;
mod add;
mod arch;
mod catalog;
mod definitions;
mod describe;
mod entry;
mod init;
mod lock;
mod place;
mod problem;
mod read;
mod readdress;
mod upgrade;

pub use accepted::Accepted;
pub use add::add;
pub use arch::Arch;
pub use catalog::Catalog;
pub use describe::describe;
pub use entry::{Entry, Example, Kind, Subject};
pub use host::{Finding, Line, Report, Repository, Trust, locate};
pub use init::init;
pub use lock::lock;
pub use place::place;
pub use problem::Problem;
pub use readdress::readdress;
pub use spec::{DigestMap, Lock, Stored};
pub use upgrade::upgrade;
