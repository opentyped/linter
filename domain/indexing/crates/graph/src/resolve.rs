//! Name resolution: where each name written in the code leads, looked for through the scopes
//! around it where files are modules, and by its qualified name where none is.

mod binding;
mod borders;
mod environment;
mod global;
mod location;
mod modular;
mod occurrence;
mod path;
mod qualified;
mod resolution;
mod role;
mod scope;
mod site;
mod supertypes;

pub(crate) use binding::Binding;
pub(crate) use borders::{Borders, holding};
pub(crate) use environment::Environment;
pub(crate) use location::locate;
pub(crate) use occurrence::Occurrence;
pub(crate) use resolution::{Export, Resolution};
pub(crate) use role::{Role, Want};
pub(crate) use scope::Scope;
pub(crate) use site::Site;
pub(crate) use supertypes::{Member, Supertypes};

use lang::definition::modules::Home;

use crate::Name;

/// What `path`, wanted as `want`, is at `site`, and its name in full; nothing when it is local:
/// by the scopes around it where files are modules, else by its qualified name.
pub(crate) fn look(
    env: &Environment,
    site: Site,
    want: Want,
    path: &lang::unit::Name,
) -> Option<(Name, Resolution)> {
    match site.language.definition.modules.home {
        Home::Nothing => global::look(env, site, want, path),
        Home::Module | Home::Directory | Home::Namespace => modular::look(env, site, want, path),
    }
}
