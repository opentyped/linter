//! What is known of a codebase, kept in one file beside it: what is declared, what uses what, what each
//! is about, notes on it, and work to be done. Several programs may have it open at once.
//!
//! Each model is a file in `models`: what one is, what several are, and in `db` how they are kept.

mod code;
mod db;
mod keep;
mod models;
mod search;
mod store;
mod tables;

pub use code::{
    Declaration, Declarations, Dependent, File, Files, Id, Line, Mention, Mentions, Reach, Span,
    Target, Usage, Usages,
};
pub use keep::{Code, Encoder};
pub use models::note::{self, Note};
pub use search::about;
pub use store::Store;
