//! What is known of a codebase, kept in one file beside it: what is declared, what uses what, what each
//! is about, and notes on it. Several programs may have it open at once.
//!
//! The `Store` keeps a `Snapshot` of the code, and gives what was read in `code` and the `Notes` on it; `search`
//! finds what a question is about, by its words and by what `embedding` keeps of what each text means; and
//! `database` is the file all of it is kept in.

mod code;
mod database;
mod embedding;
mod note;
mod notes;
mod search;
mod snapshot;
mod store;

pub use code::{
    Declaration, Declarations, Dependents, Directory, File, Files, Fingerprint, Line, Mention,
    Mentions, Reference, References, Span, declaration, dependents, reference,
};
pub use embedding::Encoder;
pub use note::Note;
pub use notes::Notes;
pub use search::Document;
pub use snapshot::Snapshot;
pub use store::Store;
