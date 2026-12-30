//! Code and semantic indexes, versioned project knowledge and disposable local storage.

pub mod annotations;
mod code;
mod database;
pub mod docs;
mod document;
pub mod embedding;
mod folders;
pub mod local;
pub mod logs;
pub mod resources;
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
    ProjectAccess, RUN_TABLE, WORKFLOW_ID, check_database, database_error, open_existing_project,
};
pub use document::Document;
pub use embedding::Encoder;
pub use local::init;
pub use schema::Schema;
pub use snapshot::Snapshot;
pub use store::Store;

/// Rank records and maintain their shared passage cache.
pub mod ranking {
    pub(crate) mod cache;
    mod corpus;
    mod digest;
    pub(crate) mod digests;
    pub(crate) mod encoder;
    mod query;
    mod record;
    pub(crate) mod vectors;

    // Project refresh reads documents and annotations. Keep it above the ranker they use.
    pub use crate::embedding::knowledge::refresh;
    pub(crate) use corpus::Reviewed;
    pub use corpus::{Matches, Ranker};
    pub(crate) use digests::SOURCE_REVISION;
    pub use query::Query;
    pub use record::Record;
    pub(crate) use record::{ANNOTATION, CATALOG, DOCUMENT};
}
