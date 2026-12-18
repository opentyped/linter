//! Name resolution: where each name written in the code leads, looked for through the scopes
//! around it where files are modules, and by its qualified name where none is.

mod binding;
mod lead;
mod locator;
mod look;
mod memo;
mod namespace;
mod resolution;
mod resolver;
mod scope;
mod sight;
mod site;
mod supertypes;

pub(crate) use binding::Binding;
pub(crate) use lead::{Export, Lead, only};
pub(crate) use locator::locate;
pub(crate) use look::look;
pub(crate) use memo::{GlobKey, Memo, kept};
pub(crate) use resolution::Resolution;
pub(crate) use resolver::Resolver;
pub(crate) use scope::Scope;
pub(crate) use site::{Role, Site};
pub(crate) use supertypes::Supertypes;
