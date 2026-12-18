//! Linking: what each name a file writes is, and what the types its signatures write are, found
//! from all that is known of the code as it was read.

mod signatures;

use std::{collections::HashMap, slice};

use crate::{Declaration, Types};
use lang::{DeclarationId, Language, unit::reference::Start};
use packaging::{Dependency, Package, Purpose, Source, alias};
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use word::path::{along, join, parent, within};

use crate::{
    Name, Outside, Reference,
    border::Borders,
    file::File,
    module::{self, Modules},
    occurrence::Occurrence,
    package::Packages,
    resolve::{Resolution, Resolver, Site, Want, locate, look},
    symbol::{Import, ImportMap, PreludeMap, Table},
    unit::Units,
};

/// Of each of `units`, whose packages are `all` with `aliases` for their paths, what it names
/// and what the types the signatures of its declarations write are, on every core.
pub(crate) fn link(
    units: Units,
    all: &[Package],
    aliases: &HashMap<String, alias::Files>,
) -> Vec<(Vec<Reference>, Vec<Types>)> {
    let resolver = resolver(units, all, aliases);
    let look = |file: u32| {
        let found = found(&resolver, file);
        let types = signatures::of(&resolver, file, &found);
        (references(&resolver, file, found), types)
    };
    (0..units.files.len() as u32).into_par_iter().map(look).collect()
}

/// Makes test code of the `files`, in `namespaces`, that are modules others say are, as their
/// `test_modules`, and of their `declarations`.
pub(crate) fn test(
    files: &mut [File],
    nodes: &mut [Declaration],
    namespaces: &[Vec<String>],
    test_modules: &[Vec<String>],
) {
    let of = |(file, spaces): (&File, &Vec<String>)| {
        let language = file.language.as_ref()?;
        Some(module::name::of(language, &file.path, spaces.last().map(String::as_str)))
    };
    let modules: Vec<Option<String>> = files.iter().zip(namespaces).map(of).collect();
    let mut tests = Vec::new();
    for (module, test_modules) in modules.iter().zip(test_modules) {
        let below = |name| Some(join(module.as_ref()?, slice::from_ref(name)));
        tests.extend(test_modules.iter().filter_map(below));
    }
    let is_test = |module: &Option<String>| {
        module.as_ref().is_some_and(|module| tests.iter().any(|test| within(test, module)))
    };
    for at in (0..modules.len()).filter(|at| is_test(&modules[*at])) {
        files[at].test = true;
        let own = files[at].declarations.clone();
        for node in &mut nodes[own.start as usize..own.end as usize] {
            node.test = true;
        }
    }
}

/// What is known of `units`, whose packages are `all`, and which have `aliases` for their paths,
/// all of it made before a name is looked up.
fn resolver<'a>(
    units: Units<'a>,
    all: &'a [Package],
    aliases: &'a HashMap<String, alias::Files>,
) -> Resolver<'a> {
    let paths = units.files.iter().map(|file| (file.path.as_str(), file.language.as_deref()));
    let borders = Borders::new(all, paths);
    let (packages, modules) = (Packages::new(all, aliases, units.files), Modules::new(units));
    let nameless = |import| nameless(units, &modules, &packages, import);
    let imports = ImportMap::new(units, nameless);
    let prelude = PreludeMap::new(units, |at| packages.of_file(at).map(Package::directory));
    let table = Table::new(units, imports, prelude, |file| borders.bound(file));
    Resolver::new(units, table, modules, packages, borders)
}

/// The name `import`, of `units`, gives where it gives what the file it imports calls itself: the
/// namespace of that file, as `modules` and `packages` find it.
fn nameless<'a>(
    units: Units<'a>,
    modules: &Modules,
    packages: &Packages,
    import: Import,
) -> Option<&'a str> {
    let language = units.files[import.file as usize].language.as_ref()?;
    let site = Site::new(units, import.declaration, language);
    let place = locate(modules, packages, site, import.bound(), &[])?;
    units.namespace(place.files[0])
}

/// What each name the file at `at` writes is, as `resolver` finds it; `None` where there is nothing
/// to say of it: a local variable.
fn found(resolver: &Resolver, at: u32) -> Vec<Option<Reference>> {
    let Some(language) = &resolver.units.files[at as usize].language else { return Vec::new() };
    let all = Occurrence::all(&resolver.units.names[at as usize]);
    all.into_iter().map(|occurrence| find(resolver, language, occurrence)).collect()
}

/// What `occurrence`, written in `language`, is; `None` when there is nothing to say of it.
fn find(resolver: &Resolver, language: &Language, occurrence: Occurrence) -> Option<Reference> {
    let site = Site::of(resolver.units, language, occurrence);
    let from = resolver.units.declaration(occurrence.declaration());
    let (mut name, lead) = look(resolver, site, Want::from(occurrence), occurrence.name())?;
    let lead = if occurrence.start() == Start::Receiver { Resolution::UNKNOWN } else { lead };
    if occurrence.is_open() {
        name.text = [&name.text, site.language.definition.modules.member(), "*"].concat();
    }
    let target = lead.told(resolver.units, &resolver.table.overloads).target(resolver.units);
    let (test, imported) = match occurrence {
        Occurrence::Import(import) => (from.test || import.test, true),
        Occurrence::Reference(_) => (from.test, false),
    };
    Some(Reference { from: from.id, line: occurrence.point().line, name, target, test, imported })
}

/// What the file at `at` names: `found` of its imports and paths, and the files it names by
/// path, or a manifest's dependencies.
fn references(resolver: &Resolver, at: u32, found: Vec<Option<Reference>>) -> Vec<Reference> {
    let file = &resolver.units.files[at as usize];
    if file.language.is_none() {
        return dependencies(resolver, file);
    }
    let includes = resolver.units.names[at as usize].includes.iter();
    let files =
        includes.map(|one| beside_file(resolver, file, one.declaration, one.point.line, &one.path));
    found.into_iter().flatten().chain(files).collect()
}

/// What `file` names where it is a package's manifest: the dependencies that count.
fn dependencies(resolver: &Resolver, file: &File) -> Vec<Reference> {
    let package = resolver.packages.get_by_path(&file.path);
    package.map_or_else(Vec::new, |package| {
        let depends = |stated| depends(resolver, package, file.declarations.start.into(), stated);
        let used = package.manifest.dependencies.iter();
        used.filter(|one| !matches!(one.purpose, Some(Purpose::Development | Purpose::Indirect)))
            .map(depends)
            .collect()
    })
}

/// What is at `path` from the directory of `file`, which names it.
fn beside_file(
    resolver: &Resolver,
    file: &File,
    from_node: DeclarationId,
    line: u32,
    path: &str,
) -> Reference {
    let units = resolver.units;
    let at = units.beside(file, path);
    // One in no known language has no node.
    let lead = at.map_or(Resolution::UNKNOWN, |at| Resolution::file(units, at));
    let name = along(parent(&file.path), path);
    let (name, target) = (Name::imported(name), lead.target(units));
    let test = units.declaration(from_node).test;
    Reference { from: from_node, line, name, target, test, imported: true }
}

fn depends(
    resolver: &Resolver,
    from: &Package,
    node: DeclarationId,
    stated: &Dependency,
) -> Reference {
    let units = resolver.units;
    let here = |directory: &String| {
        let mut all = resolver.packages.of(&from.language);
        let package = all.find(|one| one.directory() == directory);
        package.and_then(|package| resolver.modules.entry(package))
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
    Reference { from: node, line: stated.line, name, target, test: false, imported: true }
}
