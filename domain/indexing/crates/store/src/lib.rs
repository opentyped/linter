//! What is known of a codebase, kept in one file beside it: what is declared, what uses what, what each
//! is about, and notes on it. Several programs may have it open at once.
//!
//! `code` is the code as last read, `search` what finds a question in it, and `db` the file it is all kept in.

mod code;
mod db;
mod models;
mod reading;
mod search;
mod store;
mod tables;

pub use code::{
    Declaration, Declarations, Dependent, File, Files, Id, Line, Mention, Mentions, Reach, Span,
    Target, Usage, Usages,
};
pub use models::note::{self, Note};
pub use reading::Reading;
pub use search::Encoder;
pub use store::Store;
