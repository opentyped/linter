//! What a question is about: the words of each declaration, and the rankings of its words and of its meaning
//! made one.

mod document;
mod fusion;
mod postings;
mod terms;

pub use document::Document;
pub(crate) use fusion::Fusion;
pub(crate) use postings::Postings;
use terms::Terms;
