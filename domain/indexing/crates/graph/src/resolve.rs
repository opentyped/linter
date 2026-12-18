//! Name resolution: where each name written in the code leads, looked for through the scopes
//! around it where files are modules, and by its qualified name where none is.

mod binding;
mod locator;
mod look;
mod memo;
mod namespace;
mod qualified;
mod resolution;
mod resolver;
mod scope;
mod sight;
mod site;
mod supertypes;
mod want;

pub(crate) use binding::Binding;
pub(crate) use locator::locate;
pub(crate) use look::look;
pub(crate) use memo::Memo;
pub(crate) use qualified::Qualified;
pub(crate) use resolution::{Export, Resolution};
pub(crate) use resolver::Resolver;
pub(crate) use scope::Scope;
pub(crate) use site::Site;
pub(crate) use supertypes::Supertypes;
pub(crate) use want::{Role, Want};
