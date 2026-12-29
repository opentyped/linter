//! A repository's spec, its lock, the linter that checks it, and the release catalog
//! used to create and extend the spec.

mod arch;
pub mod catalog;
mod checks;
mod database;
mod draft;
mod errors;
mod files;
pub mod levels;
mod linter;
mod pinning;
mod publication;
mod upgrade;

pub use arch::{Arch, extend, lock, relock};
pub use checks::Checks;
pub use database::DATABASE;
pub use errors::{MISSING_SPEC, NoLock, invalid_spec};
pub use files::existing;
pub use linter::{Linter, ModuleDescription};
pub use pinning::{PinPolicy, finished, pinned};
pub use publication::{SpecWriter, export_lock};
pub use upgrade::upgrade;
