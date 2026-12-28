//! A repository's spec, its lock, the linter that checks it, and the release catalog
//! used to create and extend the spec.

mod arch;
pub mod catalog;
mod database;
mod errors;
mod linter;
mod upgrade;

pub use arch::{Arch, export_lock, finished};
pub use database::DATABASE;
pub use errors::{MISSING_SPEC, NoLock, invalid_spec};
pub use linter::Linter;
pub use upgrade::upgrade;
