//! JSON, as managers read it: strictly, or as JSON with comments, which allows comments and
//! trailing commas.

mod document;
mod value;

pub use document::Document;
pub use value::Value;
