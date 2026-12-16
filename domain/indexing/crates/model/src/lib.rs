//! How alike texts are in what they mean, by a model that is a file: a vector for each piece of a
//! word, and no more to run than their mean. It is a ranking, and nothing is judged by it.

mod definition;
mod model;

pub use definition::{Definition, Part};
pub use model::Model;
