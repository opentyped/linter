//! What is known of a codebase, kept in one file beside it: what is declared, what uses what, what each
//! is about, notes on it, and work to be done. Several programs may have it open at once.
//!
//! Each model is a file in `models`: what one is, what several are, and in `db` how they are kept.

mod hits;
mod keep;
mod models;
mod query;
mod search;
mod store;
mod tables;

pub use keep::Encoder;
pub use models::{
    call::{self, Call, Calls},
    file::{self, File, Files},
    job::{self, Job, Queue},
    note::{self, Note, Notes},
    reach::{self, Reach, Reached},
    symbol::{self, Symbol, Symbols},
    usage::{self, Usage, Usages},
};
pub use search::about;
pub use store::Store;
