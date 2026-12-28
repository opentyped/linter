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

use crate::{Declaration, Kind, Name};
use lang::DeclarationId;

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

/// The type of the project called `name` at `node`.
pub(crate) fn type_named(
    env: &Environment,
    node: DeclarationId,
    name: &str,
) -> Option<DeclarationId> {
    let units = env.units;
    let language = units.file(node).language.as_ref()?;
    let site = Site::new(units, node, language);
    let (name, rooted) = site.language.definition.modules.unrooted(name);
    let path = lang::unit::Name { text: name.to_owned(), member: None, rooted };
    let (Name { text, .. }, lead) = look(env, site, Want::of(Role::Type), &path)?;
    // What is in a type that is not known is not that type: `Wallet.Kind` is no `Wallet`.
    let qualified = |node: &Declaration| {
        let rest = text.strip_suffix(node.syntax.name.as_str());
        rest.is_some_and(|rest| !rest.ends_with(text::is_letter))
    };
    let id = lead.declaration()?;
    let node = units.declaration(id);
    let receiver =
        language.definition.modules.scope.parameter_methods && node.syntax.kind == Kind::TypeAlias;
    Some(id).filter(|_| (node.syntax.kind.is_type() || receiver) && qualified(node))
}
