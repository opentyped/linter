//! Linking: what each name a file writes is, and what the types its signatures write are, found
//! from all that is known of the code as it was read.

use std::collections::HashMap;

use itertools::Itertools as _;
use lang::{
    DeclarationId, Include, Language,
    unit::{
        declaration::{Kind, Param},
        locals::Space,
        reference::Start,
    },
};
use packaging::{Dependency, Package, Purpose, Source, alias};
use position::{Line, Span};
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use relative_path::RelativePath;

use crate::{
    Declaration, FileId, Name, Outside, ParamType, Reference, Target, Types,
    file::File,
    module::Modules,
    resolve::{Borders, Environment, Occurrence, Resolution, Role, Site, Want, locate, look},
    symbol::{Import, ImportMap, PreludeMap, Table},
    unit::Units,
};

/// Of each of `units`, whose packages are `all` with `aliases` for their paths, what it names
/// and what the types the signatures of its declarations write are, on every core.
pub(crate) fn link(
    units: Units,
    modules: Modules,
    all: &[Package],
    aliases: &HashMap<String, alias::Files>,
) -> Vec<(Vec<Reference>, Vec<Types>)> {
    let env = environment(units, modules, all, aliases);
    let files = (0..units.files.len() as u32).into_par_iter().map(FileId::from);
    files.map(|file| link_file(&env, file)).collect()
}

/// Resolve ordinary names first, then selectors that depend on signature types.
fn link_file(env: &Environment, file: FileId) -> (Vec<Reference>, Vec<Types>) {
    let occurrences = Occurrence::all(&env.units.links[file.index()]);
    let mut found = found(env, file, &occurrences);
    let types = types(env, file, &occurrences, &found);
    let language = env.units.files[file.index()].language.as_deref();
    let enabled = |lang: &&Language| lang.definition.modules.scope.parameter_methods;
    if let Some(language) = language.filter(enabled) {
        parameter_methods(env, language, &types, &occurrences, &mut found);
    }
    (references(env, file, found), types)
}

/// What is known of `units`, whose packages are `all`, and which have `aliases` for their paths,
/// all of it made before a name is looked up.
fn environment<'a>(
    units: Units<'a>,
    modules: Modules,
    all: &'a [Package],
    aliases: &'a HashMap<String, alias::Files>,
) -> Environment<'a> {
    let borders = Borders::new(all, aliases, units.files);
    let nameless = |import| nameless(units, &modules, &borders, import);
    let imports = ImportMap::new(units, nameless);
    let prelude = PreludeMap::new(units, |at| borders.of_file(at).map(Package::directory));
    let table = Table::new(units, imports, prelude, |file| borders.bound(file));
    Environment::new(units, table, modules, borders)
}

/// The name `import`, of `units`, gives where it gives what the file it imports calls itself: the
/// namespace of that file, as `modules` and `borders` find it.
fn nameless<'a>(
    units: Units<'a>,
    modules: &Modules,
    borders: &Borders,
    import: Import,
) -> Option<&'a str> {
    let language = units.files[import.file.index()].language.as_ref()?;
    let site = Site::new(units, import.declaration, language);
    let place = locate(modules, borders, site, import.bound(), &[])?;
    units.namespace(place.files[0])
}

/// What each of `occurrences`, the names the file at `at` writes, is in `env`; `None` where there
/// is nothing to say of it: a local variable.
fn found(env: &Environment, at: FileId, occurrences: &[Occurrence]) -> Vec<Option<Reference>> {
    let Some(language) = &env.units.files[at.index()].language else { return Vec::new() };
    occurrences.iter().map(|occurrence| find(env, language, *occurrence)).collect()
}

/// What `occurrence`, written in `language`, is; `None` when there is nothing to say of it.
fn find(env: &Environment, language: &Language, occurrence: Occurrence) -> Option<Reference> {
    let site = Site::of(env.units, language, occurrence);
    let from = env.units.declaration(occurrence.declaration());
    let (name, lead) = look(env, site, Want::from(occurrence), occurrence.name())?;
    let lead = if occurrence.start() == Start::Receiver { Resolution::UNKNOWN } else { lead };
    let member = language.definition.modules.member();
    let name = if occurrence.is_open() { name.everything(member) } else { name };
    let target = lead.told(env.units, &env.table.overloads).target(env.units);
    let (test, imported) = match occurrence {
        Occurrence::Import(import) => (from.test || import.test, true),
        Occurrence::Reference(_) => (from.test, false),
    };
    Some(Reference { from: from.id, line: occurrence.point().line, name, target, test, imported })
}

/// Local selectors can name methods only once the parameter types are known.
fn parameter_methods(
    env: &Environment,
    language: &Language,
    types: &[Types],
    occurrences: &[Occurrence],
    found: &mut [Option<Reference>],
) {
    for (&occurrence, entry) in occurrences.iter().zip(found) {
        if let (None, Occurrence::Reference(one)) = (&*entry, occurrence) {
            let site = Site::of(env.units, language, occurrence);
            *entry = parameter_method(env, site, types, one);
        }
    }
}

/// The method named by a selector on a parameter, when the receiver is known.
fn parameter_method(
    env: &Environment,
    site: Site,
    types: &[Types],
    one: &lang::Reference,
) -> Option<Reference> {
    let (name, method) = selector(site.language, one)?;
    let owner = receiver(site, types, name)?;
    let id = method_of(env, site, owner, method)?;
    let target = Resolution::Declaration(id).target(env.units);
    let (from, line) = (site.from, one.point.line);
    let name = Name::new(&one.name.text);
    let test = site.units.declaration(from).test;
    Some(Reference { from, line, name, target, test, imported: false })
}

/// Only a direct value selector can be resolved without following intermediate types.
fn selector<'a>(language: &Language, one: &'a lang::Reference) -> Option<(&'a str, &'a str)> {
    let separator = language.definition.modules.member();
    let (name, method) = one.name.text.split_once(separator)?;
    let value = one.role == lang::unit::reference::Role::Value;
    (value && name != "_" && !method.contains(separator)).then_some((name, method))
}

/// The type of a parameter that no local binding shadows at the selector.
fn receiver<'a>(site: Site<'a>, types: &[Types], name: &str) -> Option<&'a Declaration> {
    let from = site.units.declaration(site.from);
    let locals = &site.units.locals[from.file.index()];
    if locals.holds(from.id, Space::Value, name, site.at) {
        return None;
    }
    let index = from.syntax.signature.params.iter().position(|param| param.name == name)?;
    let first = site.file().declarations.start;
    match types[(u32::from(from.id) - first) as usize].params[index] {
        ParamType::Of(owner) => Some(site.units.declaration(owner)),
        ParamType::Unknown | ParamType::Outside => None,
    }
}

/// Look up the exact receiver and method together across the receiver's package.
fn method_of(
    env: &Environment,
    site: Site,
    owner: &Declaration,
    method: &str,
) -> Option<DeclarationId> {
    let files = env.modules.of(site.language)?.get(env.modules.name(owner.file));
    let id = package_member(env, files, owner, method)?;
    let member = &site.units.declaration(id).syntax;
    let from = site.units.file_of(site.from);
    let visible = member.public
        || (files.contains(&from)
            && site.units.namespace(from) == site.units.namespace(owner.file));
    (member.kind == Kind::Method && visible).then_some(id)
}

/// Require a single exact match, even when the type and its method live in different files.
fn package_member(
    env: &Environment,
    files: &[FileId],
    owner: &Declaration,
    method: &str,
) -> Option<DeclarationId> {
    let names = [owner.syntax.name.as_str(), method];
    let namespace = env.units.namespace(owner.file);
    let same = |file: &&FileId| env.units.namespace(**file) == namespace;
    let candidates = files.iter().filter(same);
    candidates.filter_map(|file| env.table.nested.get(*file, &names)).exactly_one().ok()
}

/// What the file at `at` names: `found` of its imports and paths, and the files it names by
/// path, or a manifest's dependencies.
fn references(env: &Environment, at: FileId, found: Vec<Option<Reference>>) -> Vec<Reference> {
    let file = &env.units.files[at.index()];
    if file.language.is_none() {
        return dependencies(env, file);
    }
    let includes = env.units.links[at.index()].includes.iter();
    let files = includes.map(|one| beside_file(env, file, one));
    found.into_iter().flatten().chain(files).collect()
}

/// What `file` names where it is a package's manifest: the dependencies that count.
fn dependencies(env: &Environment, file: &File) -> Vec<Reference> {
    let package = env.borders.get_by_path(&file.path);
    package.map_or_else(Vec::new, |package| {
        let depends = |stated| depends(env, package, file.declarations.start.into(), stated);
        let used = package.manifest.dependencies.iter();
        used.filter(|one| !matches!(one.purpose, Some(Purpose::Development | Purpose::Indirect)))
            .map(depends)
            .collect()
    })
}

/// What `include` names by its path from the directory of `file`, which has it.
fn beside_file(env: &Environment, file: &File, include: &Include) -> Reference {
    let (units, Include { declaration, point, path }) = (env.units, include);
    let at = units.beside(file, path);
    // One in no known language has no node.
    let lead = at.map_or(Resolution::UNKNOWN, |at| Resolution::file(units, at));
    let directory = RelativePath::new(path::directory(&file.path));
    let name = directory.join_normalized(path).into_string();
    let (name, target) = (Name::imported(name), lead.target(units));
    let test = units.declaration(*declaration).test;
    Reference { from: *declaration, line: point.line, name, target, test, imported: true }
}

/// What `stated`, a dependency the manifest of `from` names, is, as the declaration `node` of the
/// manifest names it.
fn depends(
    env: &Environment,
    from: &Package,
    node: DeclarationId,
    stated: &Dependency,
) -> Reference {
    let units = env.units;
    let here = |directory: &str| {
        let package = env.borders.local(&from.language, directory)?;
        env.modules.entry(env.units, package)
    };
    let lead = match &stated.source {
        Source::Local(directory) => {
            here(directory).map_or(Resolution::UNKNOWN, |file| Resolution::file(units, file))
        }
        Source::Unknown
        | Source::Inherited(_)
        | Source::Member
        | Source::Linked
        | Source::Registry
        | Source::Address(_) => Resolution::Outside(Outside::External(stated.package.clone())),
    };
    // What code calls it, so that both say the same; a manifest's own name where it cannot be.
    let text = stated.called.text().unwrap_or(&stated.package).to_owned();
    let (name, target) = (Name::imported(text), lead.target(units));
    Reference {
        from: node,
        line: Line::from(stated.line),
        name,
        target,
        test: false,
        imported: true,
    }
}

/// What each name a file writes was found to be, in the order written.
struct Found<'f, 'a> {
    occurrences: &'f [Occurrence<'a>],
    found: &'f [Option<Reference>],
}

/// The types of each declaration of the file at `at`, in their order, in `env`; `found` is what
/// each of `occurrences`, the names the file writes, is.
fn types(
    env: &Environment,
    at: FileId,
    occurrences: &[Occurrence],
    found: &[Option<Reference>],
) -> Vec<Types> {
    let units = env.units;
    let file = &units.files[at.index()];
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
