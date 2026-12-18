//! Linking: what each name a file writes is, and what the types its signatures write are, found
//! from all that is known of the code as it was read.

mod signatures;

use std::collections::HashMap;

use crate::Types;
use lang::{DeclarationId, Include, Language, unit::reference::Start};
use packaging::{Dependency, Package, Purpose, Source, alias};
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use word::path::{along, parent};

use crate::{
    Name, Outside, Reference,
    file::File,
    module::Modules,
    occurrence::Occurrence,
    package::Borders,
    resolve::{Resolution, Resolver, Site, Want, locate, look},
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
    let resolver = resolver(units, modules, all, aliases);
    let look = |file: u32| {
        let found = found(&resolver, file);
        let types = signatures::of(&resolver, file, &found);
        (references(&resolver, file, found), types)
    };
    (0..units.files.len() as u32).into_par_iter().map(look).collect()
}

/// What is known of `units`, whose packages are `all`, and which have `aliases` for their paths,
/// all of it made before a name is looked up.
fn resolver<'a>(
    units: Units<'a>,
    modules: Modules,
    all: &'a [Package],
    aliases: &'a HashMap<String, alias::Files>,
) -> Resolver<'a> {
    let borders = Borders::new(all, aliases, units.files);
    let nameless = |import| nameless(units, &modules, &borders, import);
    let imports = ImportMap::new(units, nameless);
    let prelude = PreludeMap::new(units, |at| borders.of_file(at).map(Package::directory));
    let table = Table::new(units, imports, prelude, |file| borders.bound(file));
    Resolver::new(units, table, modules, borders)
}

/// The name `import`, of `units`, gives where it gives what the file it imports calls itself: the
/// namespace of that file, as `modules` and `borders` find it.
fn nameless<'a>(
    units: Units<'a>,
    modules: &Modules,
    borders: &Borders,
    import: Import,
) -> Option<&'a str> {
    let language = units.files[import.file as usize].language.as_ref()?;
    let site = Site::new(units, import.declaration, language);
    let place = locate(modules, borders, site, import.bound(), &[])?;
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
    let files = includes.map(|one| beside_file(resolver, file, one));
    found.into_iter().flatten().chain(files).collect()
}

/// What `file` names where it is a package's manifest: the dependencies that count.
fn dependencies(resolver: &Resolver, file: &File) -> Vec<Reference> {
    let package = resolver.borders.get_by_path(&file.path);
    package.map_or_else(Vec::new, |package| {
        let depends = |stated| depends(resolver, package, file.declarations.start.into(), stated);
        let used = package.manifest.dependencies.iter();
        used.filter(|one| !matches!(one.purpose, Some(Purpose::Development | Purpose::Indirect)))
            .map(depends)
            .collect()
    })
}

/// What `include` names by its path from the directory of `file`, which has it.
fn beside_file(resolver: &Resolver, file: &File, include: &Include) -> Reference {
    let (units, Include { declaration, point, path }) = (resolver.units, include);
    let at = units.beside(file, path);
    // One in no known language has no node.
    let lead = at.map_or(Resolution::UNKNOWN, |at| Resolution::file(units, at));
    let name = along(parent(&file.path), path);
    let (name, target) = (Name::imported(name), lead.target(units));
    let test = units.declaration(*declaration).test;
    Reference { from: *declaration, line: point.line, name, target, test, imported: true }
}

fn depends(
    resolver: &Resolver,
    from: &Package,
    node: DeclarationId,
    stated: &Dependency,
) -> Reference {
    let units = resolver.units;
    let here = |directory: &String| {
        let mut all = resolver.borders.of(&from.language);
        let package = all.find(|one| one.directory() == directory);
        package.and_then(|package| resolver.modules.entry(resolver.units, package))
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
