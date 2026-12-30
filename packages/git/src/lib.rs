//! Private Git snapshots for workflows. Snapshot identifiers are full commit IDs.
//! Only detached worktrees allocated here may be captured or released. Serialize
//! operations on a given worktree, including user edits during final application.
//!
//! Use a fresh run name (ASCII letters, digits, hyphens, underscores or dots).
//! Snapshots live at `refs/stopslop/runs/<run>/<label>`. Labels must be valid Git
//! ref suffixes. Reserve `baseline` and `staged/` for snapshot storage. A staged tree
//! distinct from the visible files is retained under `staged/<label>`.
//!
//! See [`Repository::changes`] for a review with concurrent edits.

mod apply;
mod checkout;
mod command;
mod diff;
mod repository;
mod scratch;
mod snapshot;
mod update;
mod worktree;

pub use apply::Conflict;
pub use diff::{Changes, Diff};
pub use repository::Repository;
pub use scratch::Scratch;
pub use worktree::{Proposal, Worktree};
