//! The model that finds code by what a text means: what it is (`Definition`), its files (`Part`), and the model
//! read from them (`Model`).

mod definition;
mod model;
mod part;

pub(crate) use definition::Definition;
pub(crate) use model::Model;
use part::Part;
