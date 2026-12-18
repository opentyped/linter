//! Name resolution: where each name written in the code leads, looked for through the scopes
//! around it where files are modules, and by its qualified name where none is.

mod binding;
mod lead;
mod locator;
mod memo;
mod qualified;
mod resolution;
mod resolver;
mod scope;
mod site;
mod supertypes;
mod visibility;

pub(crate) use binding::Binding;
pub(crate) use lead::{Export, Lead, only};
pub(crate) use locator::{Locator, from};
pub(crate) use memo::{GlobKey, Memo, kept};
pub(crate) use qualified::QualifiedLookup;
pub(crate) use resolution::Resolution;
pub(crate) use resolver::Resolver;
pub(crate) use scope::Scope;
pub(crate) use site::{Role, Site};
pub(crate) use supertypes::Supertypes;
pub(crate) use visibility::Visibility;
