//! Linking: what each name a file writes is, and what the types its signatures write are, found
//! from all that is known of the code as it was read.

use std::collections::HashMap;

use itertools::Itertools as _;
use lang::{
    DeclarationId, Include, Language,
    unit::{
        Location,
        declaration::{Kind, Param},
        reference::{Role as SyntaxRole, Start},
    },
};
use packaging::{Dependency, Package, Purpose, Source, alias};
use position::{Line, Span};
use rayon::iter::{IndexedParallelIterator as _, IntoParallelIterator as _, ParallelIterator as _};
use relative_path::RelativePath;

use crate::{
    Declaration, FileId, Name, ParamType, Reference, Shape, Target, Types,
    file::File,
    module::Modules,
    receiver::{Aliases, Methods},
    resolve::{
        Borders, Environment, Occurrence, Resolution, Role, Site, Want, locate, look, type_named,
    },
    symbol::{ImportMap, NestedMap, PreludeMap, Table},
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
            let mut types = found.types(&env, file);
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
                found.receiver_methods(&env, language, &types, &methods);
            }
            (found.references(&env, FileId::from(at as u32)), types)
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

/// Keep the selected import span even when the binding expands to a longer path.
fn find(env: &Environment, language: &Language, occurrence: Occurrence) -> Option<Reference> {
    let site = Site::of(env.units, language, occurrence);
    let (name, target) = resolve_name(env, site, occurrence)?;
    let from = site.from;
    let test = env.units.declaration(from).test;
    let (Location { line, span }, test, imported, called) = match occurrence {
        Occurrence::Import(one) => (one.source.selected, test || one.test, true, false),
        Occurrence::Reference(one) => {
            let called = name.suffix == 0 && (one.called || indexed_call(site, one, &target));
            (one.location, test, false, called)
        }
    };
    Some(Reference { from, line, span: Some(span), name, target, test, imported, called })
}

/// A partially resolved path names its base, leaving the trailing selectors for later.
fn resolve_name(env: &Environment, site: Site, occurrence: Occurrence) -> Option<(Name, Target)> {
    let (mut name, lead) = binding(env, site, occurrence)?;
    let lead = if occurrence.start() == Start::Receiver { Resolution::UNKNOWN } else { lead };
    if occurrence.is_open() {
        name = name.everything(site.language.definition.modules.member());
    }
    if let Resolution::Prefix { remaining, .. } = lead {
        name.keep_prefix(site.language, remaining);
    }
    Some((name, lead.told(env.units, &env.table.overloads)))
}

/// Selectors wait for receiver types. A field read cannot fall back to a method.
fn binding(env: &Environment, site: Site, occurrence: Occurrence) -> Option<(Name, Resolution)> {
    match occurrence {
        Occurrence::Reference(one) if one.role == SyntaxRole::Selector => None,
        Occurrence::Reference(one)
            if one.role == SyntaxRole::Member
                && !one.called
                && NestedMap::separate_fields(site.language) =>
        {
            let name = &one.name.text;
            let id = field(env, site, name)?;
            Some((Name::new(name), Resolution::Declaration(id)))
        }
        _ => look(env, site, Want::from(occurrence), occurrence.name()),
    }
}

/// A field read, including a parenthesized function pointer, belongs to the implemented type.
fn field(env: &Environment, site: Site, name: &str) -> Option<DeclarationId> {
    let scope = site.upward().find(|node| node.syntax.kind == Kind::Impl)?;
    let owner = type_named(env, scope.id, &scope.syntax.name)?;
    let [id] = env.table.members.has(owner, name) else { return None };
    (env.units.declaration(*id).syntax.kind == Kind::Field).then_some(*id)
}

/// Match the caller's spelling before import aliases are expanded.
fn indexed_call(site: Site, one: &lang::Reference, target: &Target) -> bool {
    let function = |id| site.units.declaration(id).syntax.kind == Kind::Function;
    let Some(delimiters) = site.language.definition.modules.scope.type_arguments else {
        return false;
    };
    if one.role != SyntaxRole::Value || !target.declaration().is_some_and(function) {
        return false;
    }
    let pieces = &site.file().pieces;
    let first = pieces.partition_point(|piece| piece.span.start < site.at);
    let here = pieces[first..].iter().take_while(|piece| piece.span.start == site.at);
    here.filter(|piece| piece.declaration == site.from && piece.shape == Shape::Call)
        .any(|piece| instantiates(&piece.text, &one.name.text, delimiters))
}

/// The first bracket must close at the end of the callee, even for nested types.
fn instantiates(callee: &str, name: &str, [open, close]: [char; 2]) -> bool {
    let Some((path, rest)) = callee.split_once(open) else { return false };
    let Some(arguments) = rest.strip_suffix(close) else { return false };
    path == name
        && !arguments.is_empty()
        && text::parts(rest, close, &[(open, close)]).next() == Some(arguments)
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
            span: None,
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
        span: None,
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
    Some(lead.told(units, &env.table.overloads))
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

    /// The types of the file's declarations, in declaration order.
    fn types(&self, env: &Environment, at: FileId) -> Vec<Types> {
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
            let params = params.map(|param| self.param(env, declaration, param)).collect();
            let makes = syntax.signature.makes.as_ref().and_then(|name| type_named(env, id, name));
            let (receiver, implemented) = implementing(env, declaration, parent);
            all.push(Types { makes, owner, params, receiver, implemented });
        }
        all
    }

    /// A written type with only external evidence cannot name a project type.
    fn param(&self, env: &Environment, declaration: &Declaration, param: &Param) -> ParamType {
        let language = env.units.file(declaration.id).language.as_deref();
        let span = param.written.as_ref().and_then(|written| written.span);
        if let (Some(language), Some(span)) = (language, span)
            && self.outside(language, span)
        {
            return ParamType::Outside;
        }
        let of = param.of.as_ref().and_then(|of| type_named(env, declaration.id, of));
        of.map_or(ParamType::Unknown, ParamType::Of)
    }

    /// Parameter and self calls share the project-wide method set.
    fn receiver_methods(
        &mut self,
        env: &Environment,
        language: &Language,
        types: &[Types],
        methods: &Methods,
    ) {
        for (occurrence, entry) in &mut self.entries {
            let Occurrence::Reference(one) = *occurrence else { continue };
            let site = || Site::of(env.units, language, *occurrence);
            match entry {
                None => *entry = methods.parameter_method(env, site(), types, one),
                Some(member) if one.called && one.role == SyntaxRole::Member => {
                    methods.check_member(env, site(), types, member);
                }
                Some(member) if one.role == SyntaxRole::Type => {
                    methods.check_associated(env, site(), member);
                }
                Some(_) => {}
            }
        }
    }

    /// Unknown names with a project root still count as possible local types.
    fn outside(&self, language: &Language, span: Span) -> bool {
        let system = &language.definition.modules;
        let first = self.entries.partition_point(|(one, _)| one.location().span.start < span.start);
        let within = self.entries[first..]
            .iter()
            .take_while(|(one, _)| one.location().span.start < span.end);
        within.filter_map(|(_, found)| found.as_ref()).all(|found| match &found.target {
            Target::Declaration { .. } | Target::File { .. } | Target::Several(_) => false,
            Target::External(_) | Target::Library(_) => true,
            Target::Unknown => {
                let parts = system.split(&found.name.text, &system.separator);
                !parts.first().is_some_and(|first| system.roots.contains_key(first))
            }
        })
    }

    /// Merge resolved names with includes in source order, or list a manifest's dependencies.
    fn references(self, env: &Environment, at: FileId) -> Vec<Reference> {
        let file = &env.units.files[at.index()];
        if file.language.is_none() {
            return dependencies(env, file);
        }
        let names = self.entries.into_iter().filter_map(|(occurrence, reference)| {
            Some((occurrence.location().span.start, reference?))
        });
        let files = env.units.links[at.index()]
            .includes
            .iter()
            .sorted_by_key(|one| one.point.byte)
            .map(|one| (one.point.byte, beside_file(env, file, one)));
        names.merge_by(files, |a, b| a.0 <= b.0).map(|(_, reference)| reference).collect()
    }
}
