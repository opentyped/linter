//! The model that finds code by what a text means: what it is (`Definition`), its files (`Download`), and the model
//! read from them (`Model`).

mod definition;
mod download;
mod model;

pub(crate) use definition::Definition;
use download::Download;
pub(crate) use model::Model;
