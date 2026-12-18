//! What search is made of: the text of each declaration, the words of a text, and the names
//! written where no reference says what they are.

mod document;
mod mention;
mod read;
mod terms;

pub use document::Document;
pub use mention::Mention;
pub use terms::Terms;
