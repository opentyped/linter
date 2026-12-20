//! What a question is about: the words of each declaration, and the rankings of its words and of its meaning
//! made one.

mod fusion;
mod postings;
mod terms;

pub(crate) use fusion::Fusion;
pub(crate) use postings::Postings;
use terms::Terms;
