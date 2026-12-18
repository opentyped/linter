//! The types the signatures of a file's declarations write, linked: what a function takes and makes, and the type a
//! member is of.

use lang::{
    DeclarationId, Language,
    text::Span,
    unit::declaration::{Kind, Param},
};

use crate::{
    Declaration, Name, ParamType, Reference, Target, Types,
    resolve::{Environment, Occurrence, Role, Site, Want, look},
};

/// What each name a file writes was found to be, in the order written.
struct Found<'f, 'a> {
    occurrences: &'f [Occurrence<'a>],
    found: &'f [Option<Reference>],
}

/// The types of each declaration of the file at `at`, in their order, in `env`; `found` is what
/// each of `occurrences`, the names the file writes, is.
pub(crate) fn of(
    env: &Environment,
    at: u32,
    occurrences: &[Occurrence],
    found: &[Option<Reference>],
) -> Vec<Types> {
    let units = env.units;
    let file = &units.files[at as usize];
    let found = Found { occurrences, found };
    let mut all: Vec<Types> = Vec::new();
    for declaration in units.declarations_of(file) {
        let owner = owner(env, declaration, &all, file.declarations.start);
        let params = declaration.syntax.signature.params.iter();
        let params = params.map(|param| self::param(env, declaration, param, &found)).collect();
        let makes = declaration.syntax.signature.makes.as_ref();
        let makes = makes.and_then(|makes| type_named(env, declaration.id, makes));
        let (receiver, implemented) = implementing(env, declaration);
        all.push(Types { makes, owner, params, receiver, implemented });
    }
    all
}

/// What the type of `param` of `declaration` is: nothing of the project, where all its written type
/// names is known to be from outside; else the type of the project it names, when it is one.
fn param(env: &Environment, declaration: &Declaration, param: &Param, found: &Found) -> ParamType {
    let language = env.units.file(declaration.id).language.as_deref();
    let span = param.written.as_ref().and_then(|written| written.span);
    if let (Some(language), Some(span)) = (language, span)
        && found.outside(language, span)
    {
        return ParamType::Outside;
    }
    let of = param.of.as_ref().and_then(|of| type_named(env, declaration.id, of));
    of.map_or(ParamType::Unknown, ParamType::Of)
}

/// The type of the project that `declaration` is a member of, of those before it in its file,
/// `earlier`, which starts at the declaration `first`.
fn owner(
    env: &Environment,
    declaration: &Declaration,
    earlier: &[Types],
    first: u32,
) -> Option<DeclarationId> {
    let (id, syntax) = (declaration.id, &declaration.syntax);
    let parent = syntax.parent.map(|parent| (parent, env.units.declaration(parent)));
    match parent {
        _ if syntax.kind == Kind::Impl => type_named(env, id, &syntax.name),
        Some((parent, of)) if of.syntax.kind.is_type() => Some(parent),
        // A field some languages have a method declare is its type's.
        Some((parent, of)) if of.syntax.kind == Kind::Impl || syntax.kind == Kind::Field => {
            earlier[(u32::from(parent) - first) as usize].owner
        }
        _ => syntax.signature.owner.as_ref().and_then(|of| type_named(env, id, of)),
    }
}

/// Where the type `declaration` is written for leads, in `env`: of an `impl`, the type its name says,
/// with each name it says it implements; of a method written outside its type, its receiver's.
fn implementing(env: &Environment, declaration: &Declaration) -> (Option<Target>, Vec<Target>) {
    let syntax = &declaration.syntax;
    let lead = |name: &str| lead(env, declaration.id, name);
    if syntax.kind != Kind::Impl {
        let parent = syntax.parent.map(|parent| env.units.declaration(parent).syntax.kind);
        let outside = parent.is_some_and(|kind| !kind.is_type() && kind != Kind::Impl);
        let receiver = syntax.signature.owner.as_deref().filter(|_| outside);
        return (receiver.and_then(lead), Vec::new());
    }
    let implemented = syntax.signature.implements.iter().map(|name| lead(name));
    (lead(&syntax.name), implemented.map(|lead| lead.unwrap_or(Target::Unknown)).collect())
}

/// Where the type `written` at `node` leads, as a reference to it does: nothing where it is local,
/// as a type parameter is.
fn lead(env: &Environment, node: DeclarationId, written: &str) -> Option<Target> {
    let units = env.units;
    let language = units.file(node).language.as_ref()?;
    let modules = &language.definition.modules;
    let site = Site::new(units, node, language);
    let want = Want { role: Role::Type, arity: modules.arity(written) };
    let (text, rooted) = modules.unrooted(modules.plain(written).trim());
    let path = lang::unit::Name { text: text.to_owned(), member: None, rooted };
    let (_, lead) = look(env, site, want, &path)?;
    Some(lead.told(units, &env.table.overloads).target(units))
}

/// The type of the project called `name` at `node`.
fn type_named(env: &Environment, node: DeclarationId, name: &str) -> Option<DeclarationId> {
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
    Some(id).filter(|_| node.syntax.kind.is_type() && qualified(node))
}

impl Found<'_, '_> {
    /// Whether all that is named in `span`, in `language`, is known to be of nothing of the
    /// project.
    fn outside(&self, language: &Language, span: Span) -> bool {
        let system = &language.definition.modules;
        let ours = |found: &Option<Reference>| {
            let Some(found) = found else { return false };
            let start = system.split(&found.name.text, &system.separator);
            let rooted = start.first().is_some_and(|start| system.roots.contains_key(start));
            found.target.file().is_some() || (found.target == Target::Unknown && rooted)
        };
        let first = self.occurrences.partition_point(|one| one.point().byte < span.start);
        let within = self.occurrences[first..].iter().zip(&self.found[first..]);
        !within.take_while(|(one, _)| one.point().byte < span.end).any(|(_, found)| ours(found))
    }
}
