//! What is known of a codebase, kept in one file beside it: what is declared, what uses what, what each
//! is about, and annotations on it. Several programs may have it open at once.
//!
//! The `Store` keeps a `Snapshot` of the code with the `Document` of each declaration, and gives what was read in
//! `code` and its source annotations; `search` finds what a question is about, by its words and by what `embedding`
//! keeps of what each document means; and `database` is the file all of it is kept in.

pub mod annotations;
mod code;
mod database;
pub mod docs;
mod document;
mod embedding;
mod folders;
pub mod local;
pub mod logs;
pub mod ranking;
mod schema;
mod search;
mod snapshot;
mod store;
mod tracked;
pub mod ui;

pub use code::{
    Declaration, Declarations, Dependents, Directory, File, Files, Fingerprint, Mention, Mentions,
    Reference, References, declaration, dependents, reference,
};
pub use database::{
    ProjectAccess, WORKFLOW_DEFINITION, WORKFLOW_ID, check_database, database_error,
    open_existing_project,
};
pub use document::Document;
pub use embedding::Encoder;
pub use local::init;
pub use schema::Schema;
pub use snapshot::Snapshot;
pub use store::Store;
