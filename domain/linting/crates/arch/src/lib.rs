//! What is kept of a repository in `arch/`: its spec, what that is locked to and what was
//! accepted; and the repository held to it.

mod accepted;
mod add;
mod arch;
pub mod catalog;
mod init;
mod lock;
mod readdress;
mod setup;
mod unlocked;
mod upgrade;

pub use accepted::Accepted;
pub use add::add;
pub use arch::Arch;
pub use catalog::Catalog;
pub use host::{Finding, Line, Report, Repository, Trust, locate};
pub use init::init;
pub use lock::lock;
pub use readdress::readdress;
pub use setup::Setup;
pub use spec::{DigestMap, Lock, Stored};
pub use unlocked::Unlocked;
pub use upgrade::upgrade;
