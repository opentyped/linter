//! Linking: what each name a file writes is, and what the types its signatures write are, found
//! from all that is known of the code as it was read.

use std::collections::HashMap;

use itertools::Itertools as _;
use lang::{
    DeclarationId, Include, Language,
    unit::{
        declaration::{Kind, Param},
        reference::{Role as SyntaxRole, Start},
    },
};
use packaging::{Dependency, Package, Purpose, Source, alias};
use position::{Line, Span};
use rayon::iter::{IndexedParallelIterator as _, IntoParallelIterator as _, ParallelIterator as _};
use relative_path::RelativePath;

use crate::{
    Declaration, FileId, Name, ParamType, Reference, Target, Types,
    file::File,
    module::Modules,
    receiver::{Aliases, Methods},
    resolve::{
        Borders, Environment, Occurrence, Resolution, Role, Site, Want, locate, look, type_named,
    },
    symbol::{ImportMap, PreludeMap, Table},
    unit::Units,
};

/// Return references and signature types in input file order, with one type record per
/// declaration in declaration order. A method, its owner and its caller can be in different
/// files, so the first parallel pass must resolve and canonicalize all owners before the
/// second can use the project-wide method index to resolve calls on typed parameters.
pub(crate) fn link(
    units: Units,
    modules: Modules,
    packages: &[Package],
    aliases: &HashMap<String, alias::Files>,
) -> Vec<(Vec<Reference>, Vec<Types>)> {
    let borders = Borders::new(packages, aliases, units.files);
    let table = symbol_table(units, &modules, &borders);
    let env = Environment::new(units, table, modules, borders);
    let receivers = Aliases::new(&env);
    let files = (0..units.files.len() as u32).into_par_iter().map(FileId::from);
    let linked: Vec<_> = files
        .map(|file| {
            let found = Found::resolve(&env, file);
            let mut types = types(&env, file, &found);
            receivers.canonicalize(&mut types);
            (found, types)
        })
        .collect();
    let methods = Methods::new(units, linked.iter().flat_map(|(_, types)| types));
    linked
        .into_par_iter()
        .enumerate()
        .map(|(at, (mut found, types))| {
            let file = &units.files[at];
            if let Some(language) = file.language.as_deref()
                && language.definition.modules.scope.parameter_methods
            {
                found.parameter_methods(&env, language, &types, &methods);
            }
            (references(&env, FileId::from(at as u32), found), types)
        })
        .collect()
}

/// Index names visible within each package, including imports named by the namespace
/// declared in the imported file.
fn symbol_table<'a>(units: Units<'a>, modules: &Modules, borders: &Borders<'a>) -> Table<'a> {
    let imports = ImportMap::new(units, |import| {
        let language = units.files[import.file.index()].language.as_ref()?;
        let site = Site::new(units, import.declaration, language);
        let place = locate(modules, borders, site, import.bound(), &[])?;
        units.namespace(place.files[0])
    });
    let prelude = PreludeMap::new(units, |at| borders.of_file(at).map(Package::directory));
    Table::new(units, imports, prelude, |file| borders.bound(file))
}

/// What `occurrence`, written in `language`, is; `None` when there is nothing to say of it.
fn find(env: &Environment, language: &Language, occurrence: Occurrence) -> Option<Reference> {
    if occurrence.role() == Some(SyntaxRole::Selector) {
        return None;
    }
    let site = Site::of(env.units, language, occurrence);
    let from = env.units.declaration(occurrence.declaration());
    let (name, lead) = look(env, site, Want::from(occurrence), occurrence.name())?;
    let lead = if occurrence.start() == Start::Receiver { Resolution::UNKNOWN } else { lead };
    let member = language.definition.modules.member();
    let name = if occurrence.is_open() { name.everything(member) } else { name };
    let target = lead.told(env.units, &env.table.overloads).target(env.units);
    let (test, imported, called) = match occurrence {
        Occurrence::Import(import) => (from.test || import.test, true, false),
        Occurrence::Reference(one) => (from.test, false, one.called),
    };
    Some(Reference {
        from: from.id,
        line: occurrence.point().line,
        name,
        target,
        test,
        imported,
        called,
    })
}

/// What the file at `at` names: `found` of its imports and paths, and the files it names by
/// path, or a manifest's dependencies.
fn references(env: &Environment, at: FileId, found: Found) -> Vec<Reference> {
    let file = &env.units.files[at.index()];
    if file.language.is_none() {
        return dependencies(env, file);
    }
    let names = found
        .entries
        .into_iter()
        .filter_map(|(occurrence, reference)| Some((occurrence.point().byte, reference?)));
    let files = env.units.links[at.index()]
        .includes
        .iter()
        .sorted_by_key(|one| one.point.byte)
        .map(|one| (one.point.byte, beside_file(env, file, one)));
    names.merge_by(files, |a, b| a.0 <= b.0).map(|(_, reference)| reference).collect()
}

/// A manifest names its direct dependencies by the names used in code when available.
fn dependencies(env: &Environment, file: &File) -> Vec<Reference> {
    let Some(package) = env.borders.get_by_path(&file.path) else { return Vec::new() };
    let from = file.declarations.start.into();
    let dependencies = package.manifest.dependencies.iter();
    dependencies
        .filter(|one| !matches!(one.purpose, Some(Purpose::Development | Purpose::Indirect)))
        .map(|one| Reference {
            from,
            line: Line::from(one.line),
            name: Name::imported(one.called.text().unwrap_or(&one.package).to_owned()),
            target: dependency_target(env, &package.language, one),
            test: false,
            imported: true,
            called: false,
        })
        .collect()
}

/// A missing local entry stays unknown. Other sources identify an external package
/// even when the manifest gives it a different name in code.
fn dependency_target(env: &Environment, language: &Language, dependency: &Dependency) -> Target {
    match &dependency.source {
        Source::Local(directory) => {
            let package = env.borders.local(language, directory);
            let entry = package.and_then(|package| env.modules.entry(env.units, package));
            entry
                .map_or(Target::Unknown, |file| Resolution::file(env.units, file).target(env.units))
        }
        Source::Unknown
        | Source::Inherited(_)
        | Source::Member
        | Source::Linked
        | Source::Registry
        | Source::Address(_) => Target::External(dependency.package.clone()),
    }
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
    Reference {
        from: *declaration,
        line: point.line,
        name,
        target,
        test,
        imported: true,
        called: false,
    }
}

/// Each occurrence stays with its resolution, in source order, even when unresolved.
struct Found<'a> {
    entries: Vec<(Occurrence<'a>, Option<Reference>)>,
}

/// The types of the file's declarations, in declaration order.
fn types(env: &Environment, at: FileId, found: &Found) -> Vec<Types> {
    let units = env.units;
    let file = &units.files[at.index()];
    let declarations = units.declarations_of(file);
    let mut all: Vec<Types> = Vec::with_capacity(declarations.len());
    for declaration in declarations {
        let (id, syntax) = (declaration.id, &declaration.syntax);
        let parent = syntax.parent.map(|node| units.declaration(node));
        let owner = match parent {
            _ if syntax.kind == Kind::Impl => type_named(env, id, &syntax.name),
            Some(parent) if parent.syntax.kind.is_type() => Some(parent.id),
            // Parents precede their children. Both impl members and fields declared by
            // a method inherit the parent's owner from this file's completed prefix.
            Some(parent) if parent.syntax.kind == Kind::Impl || syntax.kind == Kind::Field => {
                all[parent.id.index() - file.declarations.start as usize].owner
            }
            _ => syntax.signature.owner.as_ref().and_then(|of| type_named(env, id, of)),
        };
        let params = syntax.signature.params.iter();
        let params = params.map(|param| self::param(env, declaration, param, found)).collect();
        let makes = syntax.signature.makes.as_ref().and_then(|name| type_named(env, id, name));
        let (receiver, implemented) = implementing(env, declaration, parent);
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

/// Resolve the receiver and implemented types written on an impl, or the receiver
/// written on a method outside its type.
fn implementing(
    env: &Environment,
    declaration: &Declaration,
    parent: Option<&Declaration>,
) -> (Option<Target>, Vec<Target>) {
    let syntax = &declaration.syntax;
    let lead = |name: &str| lead(env, declaration.id, name);
    if syntax.kind != Kind::Impl {
        let outside =
            parent.is_some_and(|p| !p.syntax.kind.is_type() && p.syntax.kind != Kind::Impl);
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

impl<'a> Found<'a> {
    fn resolve(env: &Environment<'a>, file: FileId) -> Self {
        let Some(language) = env.units.files[file.index()].language.as_deref() else {
            return Self { entries: Vec::new() };
        };
        let occurrences = Occurrence::all(&env.units.links[file.index()]);
        let entries = occurrences.into_iter().map(|one| (one, find(env, language, one))).collect();
        Self { entries }
    }

    /// Local selectors can name methods only once the parameter types are known.
    fn parameter_methods(
        &mut self,
        env: &Environment,
        language: &Language,
        types: &[Types],
        methods: &Methods,
    ) {
        for (occurrence, entry) in &mut self.entries {
            if let Occurrence::Reference(one) = *occurrence
                && entry.is_none()
            {
                let site = Site::of(env.units, language, *occurrence);
                *entry = methods.parameter_method(env, site, types, one);
            }
        }
    }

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
        let first = self.entries.partition_point(|(one, _)| one.point().byte < span.start);
        let within = self.entries[first..].iter();
        !within.take_while(|(one, _)| one.point().byte < span.end).any(|(_, found)| ours(found))
    }
}
