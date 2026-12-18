//! Linking: what each name a file writes is, and what the types its signatures write are, found
//! from all that is known of the code as it was read.

mod signature;

use std::collections::HashMap;

use lang::{DeclarationId, Include, Language, unit::reference::Start};
use packaging::{Dependency, Package, Purpose, Source, alias};
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};
use relative_path::RelativePath;

use crate::{
    Name, Outside, Reference, Types,
    file::File,
    module::Modules,
    package::Borders,
    resolve::{Environment, Occurrence, Resolution, Site, Want, locate, look},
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
    let each = |file: u32| {
        let occurrences = Occurrence::all(&env.units.links[file as usize]);
        let found = found(&env, file, &occurrences);
        let types = signature::of(&env, file, &occurrences, &found);
        (references(&env, file, found), types)
    };
    (0..units.files.len() as u32).into_par_iter().map(each).collect()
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
    let language = units.files[import.file as usize].language.as_ref()?;
    let site = Site::new(units, import.declaration, language);
    let place = locate(modules, borders, site, import.bound(), &[])?;
    units.namespace(place.files[0])
}

/// What each of `occurrences`, the names the file at `at` writes, is in `env`; `None` where there
/// is nothing to say of it: a local variable.
fn found(env: &Environment, at: u32, occurrences: &[Occurrence]) -> Vec<Option<Reference>> {
    let Some(language) = &env.units.files[at as usize].language else { return Vec::new() };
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

/// What the file at `at` names: `found` of its imports and paths, and the files it names by
/// path, or a manifest's dependencies.
fn references(env: &Environment, at: u32, found: Vec<Option<Reference>>) -> Vec<Reference> {
    let file = &env.units.files[at as usize];
    if file.language.is_none() {
        return dependencies(env, file);
    }
    let includes = env.units.links[at as usize].includes.iter();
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
    let directory = RelativePath::new(&file.path).parent().unwrap_or_else(|| RelativePath::new(""));
    let name = directory.join_normalized(path).into_string();
    let (name, target) = (Name::imported(name), lead.target(units));
    let test = units.declaration(*declaration).test;
    Reference { from: *declaration, line: point.line, name, target, test, imported: true }
}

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
    Reference { from: node, line: stated.line, name, target, test: false, imported: true }
}
