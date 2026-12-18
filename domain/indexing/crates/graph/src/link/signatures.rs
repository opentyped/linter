//! The types the signatures of a file's declarations write, looked up: what a function takes and
//! makes, and the type a member is of.

use lang::{
    DeclarationId, Language, Span,
    unit::declaration::{Kind, Param},
};

use crate::{
    Declaration, Name, ParamType, Reference, Target, Types,
    occurrence::Occurrence,
    reference::is_letter,
    resolve::{Resolver, Role, Site, Want, look},
};

/// What each name a file writes was found to be, in the order written.
struct Found<'f, 'a> {
    occurrences: Vec<Occurrence<'a>>,
    found: &'f [Option<Reference>],
}

/// The types of each declaration of the file at `at`, in their order, as `resolver` finds them;
/// `found` is what each name the file writes is.
pub(crate) fn of(resolver: &Resolver, at: u32, found: &[Option<Reference>]) -> Vec<Types> {
    let units = resolver.units;
    let (file, occurrences) =
        (&units.files[at as usize], Occurrence::all(&units.names[at as usize]));
    let found = Found { occurrences, found };
    let mut all: Vec<Types> = Vec::new();
    for declaration in units.declarations_of(file) {
        let owner = owner(resolver, declaration, &all, file.declarations.start);
        let params = declaration.syntax.signature.params.iter();
        let params =
            params.map(|param| self::param(resolver, declaration, param, &found)).collect();
        let makes = declaration.syntax.signature.makes.as_ref();
        let makes = makes.and_then(|makes| kind(resolver, declaration.id, makes));
        all.push(Types { makes, owner, params });
    }
    all
}

/// What the type of `param` of `declaration` is: nothing of the project, where all its written type
/// names is known to be from outside; else the type of the project it names, when it is one.
fn param(
    resolver: &Resolver,
    declaration: &Declaration,
    param: &Param,
    found: &Found,
) -> ParamType {
    let language = resolver.units.file(declaration.id).language.as_deref();
    let span = param.written.as_ref().and_then(|written| written.span);
    if let (Some(language), Some(span)) = (language, span)
        && found.outside(language, span)
    {
        return ParamType::Outside;
    }
    let of = param.of.as_ref().and_then(|of| kind(resolver, declaration.id, of));
    of.map_or(ParamType::Unknown, ParamType::Of)
}

/// The type of the project that `declaration` is a member of, of those before it in its file,
/// `earlier`, which starts at the declaration `first`.
fn owner(
    resolver: &Resolver,
    declaration: &Declaration,
    earlier: &[Types],
    first: u32,
) -> Option<DeclarationId> {
    let (id, syntax) = (declaration.id, &declaration.syntax);
    let parent = syntax.parent.map(|parent| (parent, resolver.units.declaration(parent)));
    match parent {
        _ if syntax.kind == Kind::Impl => kind(resolver, id, &syntax.name),
        Some((parent, of)) if of.syntax.kind.is_type() => Some(parent),
        // A field some languages have a method declare is its type's.
        Some((parent, of)) if of.syntax.kind == Kind::Impl || syntax.kind == Kind::Field => {
            earlier[(u32::from(parent) - first) as usize].owner
        }
        _ => syntax.signature.owner.as_ref().and_then(|of| kind(resolver, id, of)),
    }
}

/// The type of the project called `name` at `node`.
fn kind(resolver: &Resolver, node: DeclarationId, name: &str) -> Option<DeclarationId> {
    let units = resolver.units;
    let language = units.file(node).language.as_ref()?;
    let site = Site::new(units, node, language);
    let (name, rooted) = site.language.definition.modules.unrooted(name);
    let path = lang::Name { text: name.to_owned(), member: None, rooted };
    let (Name { text, .. }, lead) = look(resolver, site, Want::of(Role::Type), &path)?;
    // What is in a type that is not known is not that type: `Wallet.Kind` is no `Wallet`.
    let qualified = |node: &Declaration| {
        let rest = text.strip_suffix(node.syntax.name.as_str());
        rest.is_some_and(|rest| !rest.ends_with(is_letter))
    };
    let id = lead.declaration()?;
    let node = units.declaration(id);
    Some(id).filter(|_| node.syntax.kind.is_type() && qualified(node))
}

impl Found<'_, '_> {
    /// Whether all that is named in `span`, in `language`, is known to be of nothing of the
    /// project.
    fn outside(&self, language: &Language, span: Span) -> bool {
        let imports = &language.definition.modules;
        let ours = |found: &Option<Reference>| {
            let Some(found) = found else { return false };
            let start = imports.split(&found.name.text, &imports.separator);
            let rooted = start.first().is_some_and(|start| imports.roots.contains_key(start));
            found.target.file().is_some() || (found.target == Target::Unknown && rooted)
        };
        let first = self.occurrences.partition_point(|one| one.point().byte < span.start);
        let within = self.occurrences[first..].iter().zip(&self.found[first..]);
        !within.take_while(|(one, _)| one.point().byte < span.end).any(|(_, found)| ours(found))
    }
}
