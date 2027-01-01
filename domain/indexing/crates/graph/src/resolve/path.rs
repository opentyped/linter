//! Where a path leads, where files are modules: to a module, and through what it passes on from
//! others.

use std::collections::HashSet;

use itertools::Itertools as _;
use lang::{DeclarationId, Language, definition::modules::Home, unit::declaration::Kind};

use super::{
    Environment, Export, Resolution, Role, Site, Want,
    location::{in_namespace, locate, visible},
};
use crate::{FileId, Name, Origin, module::Place, symbol::Import};

/// Where `path`, written at `site` and wanted as `want`, leads; then `more` inside it.
pub(crate) fn lead(
    env: &Environment,
    site: Site,
    want: Want,
    path: &lang::unit::Name,
    more: &[String],
) -> Resolution {
    let (modules, borders) = (&env.modules, &env.borders);
    let own = if want.role == Role::Path { None } else { in_namespace(modules, site, path, more) };
    let Some(place) = own.or_else(|| locate(modules, borders, site, path, more)) else {
        return unplaced(env, site, path);
    };
    resolve(env, site, &place)
}

fn resolve(env: &Environment, site: Site, place: &Place) -> Resolution {
    let namespace = site.language.definition.modules.home == Home::Namespace;
    let file = place.file(site.units.file_of(site.from));
    if !namespace && place.rest.is_empty() {
        return whole(env, place, file);
    }
    if let Some(node) = place.declared(env.units, &env.table.nested) {
        return declared(env, site.from, place, node);
    }
    if namespace {
        return Resolution::namespace(place);
    }
    passed_on(env, site.from, file, place)
}

/// A multi-file module has no single root declaration.
fn whole(env: &Environment, place: &Place, file: FileId) -> Resolution {
    if place.files.len() == 1 { Resolution::file(env.units, file) } else { Resolution::File(file) }
}

/// Where `path`, at `site`, leads where it is of no module here: which package of the project
/// it is of is certain, where what it names there is not, for what that package offers may be
/// there only once it is built; else what is outside.
fn unplaced(env: &Environment, site: Site, path: &lang::unit::Name) -> Resolution {
    let (borders, file) = (&env.borders, site.units.file_of(site.from));
    let Some((own, _)) = borders.longest(site.language, file, &path.text) else {
        return Resolution::Outside(borders.outside(site.language, file, &path.text));
    };
    let file = env.units.get_by_path(&own.path);
    file.map_or(Resolution::UNKNOWN, |file| Resolution::file(env.units, file))
}

/// A module can be a path prefix. Keep the public entry file when following its exports.
pub(super) fn declared(
    env: &Environment,
    from: DeclarationId,
    place: &Place,
    (node, remaining): (DeclarationId, usize),
) -> Resolution {
    let declaration = env.units.declaration(node);
    if declaration.syntax.kind != Kind::Module {
        return if remaining == 0 {
            Resolution::Declaration(node)
        } else {
            Resolution::Prefix { node, via: declaration.file, remaining }
        };
    }
    match passed_on(env, from, declaration.file, place) {
        Resolution::File(_) => Resolution::Declaration(node),
        Resolution::Reexport(_, Export::Outside(origins)) => Resolution::passes(node, origins),
        found => found,
    }
}

/// What the files of `place`, `own` among them, pass on from others, each looked at once.
fn passed_on(env: &Environment, from: DeclarationId, own: FileId, place: &Place) -> Resolution {
    match Trail::new(from).follow(env, place) {
        Some((node, 0)) => Resolution::Reexport(own, Export::Declaration(node)),
        Some((node, remaining)) => Resolution::Prefix { node, via: own, remaining },
        None => Resolution::reexport(own, Trail::new(from).passed(env, place)),
    }
}

/// The file of the project `path`, imported at `site`, is by its path: from the directory of
/// the file where the language says so, else by a name the project has for it.
pub(crate) fn file(env: &Environment, site: Site, path: &lang::unit::Name) -> Option<FileId> {
    let system = &site.language.definition.modules;
    let first = system.split(&path.text, &system.separator).into_iter().next()?;
    if system.home == Home::Directory && system.roots.contains_key(&first) {
        return env.units.beside(site.file(), &path.text);
    }
    let (file, units) = (&site.file().path, env.units);
    env.borders.aliased(site.language, file, &path.text, |path| units.get_by_path(path))
}

/// How a file passes on what it names by a name: through the imports that give the name, else
/// through its imports of everything that pass on what they import.
enum Relay<'a> {
    /// These imports give the name.
    Given(Vec<Import<'a>>),
    /// These imports of everything may.
    Opened(Vec<Import<'a>>),
}

impl<'a> Relay<'a> {
    /// That of the declaration `root`, as `env` knows it, for `name`.
    fn of(env: &Environment<'a>, from: DeclarationId, root: DeclarationId, name: &str) -> Self {
        let imports = &env.table.imports;
        let given = imports.given(root, name);
        let scoped = given.iter().any(|import| import.scope.is_some());
        let given: Vec<_> = given.iter().copied().filter(|one| visible(env, from, *one)).collect();
        if scoped || !given.is_empty() {
            return Self::Given(given);
        }
        let exported = |one: &Import| one.declaration == root && visible(env, from, *one);
        Self::Opened(imports.opening(root, name).filter(exported).collect())
    }
}

/// Where a search through what files pass on was already.
pub(crate) struct Trail<'a> {
    places: HashSet<(FileId, Vec<String>)>,
    from: DeclarationId,
    active: Vec<(Import<'a>, usize)>,
}

impl<'a> Trail<'a> {
    fn new(from: DeclarationId) -> Self {
        Self { from, places: HashSet::new(), active: Vec::new() }
    }

    /// The declaration of another file that what `place` names is, where its files only pass it
    /// on; nothing when that is not one, or not certain.
    fn follow(&mut self, env: &Environment<'a>, place: &Place) -> Option<(DeclarationId, usize)> {
        place.files.iter().find_map(|&at| {
            let (language, relay, rest) = self.visit(env, at, place)?;
            let found = self.declarations(env, language, relay, &rest);
            found.into_iter().all_equal_value().ok()
        })
    }

    /// Resolve each suffix in its own module, using the same scope for declarations and origins.
    fn visit(
        &mut self,
        env: &Environment<'a>,
        at: FileId,
        place: &Place,
    ) -> Option<(&'a Language, Relay<'a>, Vec<String>)> {
        let language = env.units.files[at.index()].language.as_deref()?;
        if !self.places.insert((at, place.rest.clone())) {
            return None;
        }
        let mut names = env.units.declared_as(at, &place.rest);
        let (root, rest) = deepest(env, at, &names)?;
        let relay = Relay::of(env, self.from, root, &rest[0]);
        names.drain(..names.len() - rest.len());
        Some((language, relay, names))
    }

    /// The declarations that `names` are through `relay`, in `language`: by the imports that give
    /// the first, or by each import of everything not looked through yet.
    fn declarations(
        &mut self,
        env: &Environment<'a>,
        language: &Language,
        relay: Relay<'a>,
        names: &[String],
    ) -> Vec<(DeclarationId, usize)> {
        let (imports, rest) = match relay {
            Relay::Given(given) => (given, &names[1..]),
            Relay::Opened(opens) => (opens, names),
        };
        let mut resolve =
            |one| self.via(one, rest.len(), |trail| trail.declared(env, language, one, rest));
        imports.into_iter().filter_map(&mut resolve).collect()
    }

    /// The declaration `rest` is in what `import`, in `language`, leads to, or what that passes on.
    fn declared(
        &mut self,
        env: &Environment<'a>,
        language: &Language,
        import: Import,
        rest: &[String],
    ) -> Option<(DeclarationId, usize)> {
        let site = Site::new(env.units, import.declaration, language);
        let place = locate(&env.modules, &env.borders, site, import.bound(), rest)?;
        self.target(env, &place)
    }

    /// A partial module match still has names to resolve through its exports.
    fn target(&mut self, env: &Environment<'a>, place: &Place) -> Option<(DeclarationId, usize)> {
        let units = env.units;
        if place.rest.is_empty() {
            return Some((units.root(place.files[0]), 0));
        }
        if let Some((node, remaining)) = place.declared(units, &env.table.nested)
            && (remaining == 0 || units.declaration(node).syntax.kind != Kind::Module)
        {
            return Some((node, remaining));
        }
        self.follow(env, place)
    }

    /// What `place` names that its files only pass on, and that is of no file here: as the last
    /// of them imports it, or each, when that is one of several. When several give all they have
    /// and any could have it, none is certain.
    fn passed(&mut self, env: &Environment<'a>, place: &Place) -> Vec<Origin> {
        place
            .files
            .iter()
            .find_map(|&at| {
                let (language, relay, rest) = self.visit(env, at, place)?;
                self.outside(env, language, relay, &rest)
            })
            .unwrap_or_default()
    }

    /// What `rest` is outside the project through `relay`, in `language`: all the imports that give
    /// its first part pass on; else the one import of everything that passes something on, or
    /// nothing certain.
    fn outside(
        &mut self,
        env: &Environment<'a>,
        language: &Language,
        relay: Relay<'a>,
        rest: &[String],
    ) -> Option<Vec<Origin>> {
        let mut resolve = |one, path: &[String]| {
            self.via(one, path.len(), |trail| trail.origins(env, language, one, path))
        };
        match relay {
            Relay::Given(given) => {
                Some(given.into_iter().flat_map(|one| resolve(one, &rest[1..])).collect())
            }
            Relay::Opened(opens) => {
                let opened = opens.into_iter().map(|one| resolve(one, rest));
                opened.filter(|origins| !origins.is_empty()).exactly_one().ok()
            }
        }
    }

    /// What `rest` is outside the project in what `import`, in `language`, leads to: what that
    /// passes on, or, where it leads to no file here, what it imports.
    fn origins(
        &mut self,
        env: &Environment<'a>,
        language: &Language,
        import: Import,
        rest: &[String],
    ) -> Vec<Origin> {
        let site = Site::new(env.units, import.declaration, language);
        let (modules, borders) = (&env.modules, &env.borders);
        let Some(place) = locate(modules, borders, site, import.bound(), rest) else {
            let name = Name::of(&language.definition.modules, import.bound(), rest);
            let file = env.units.file_of(import.declaration);
            let outside = borders.outside(language, file, &import.bound().text);
            return vec![Origin { name, outside }];
        };
        self.passed(env, &place)
    }

    /// Repeating an alias is safe only when it consumes more of the remaining path.
    fn via<T: Default>(
        &mut self,
        import: Import<'a>,
        left: usize,
        resolve: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if self.active.iter().any(|&(one, before)| one == import && left >= before) {
            return T::default();
        }
        self.active.push((import, left));
        let result = resolve(self);
        self.active.pop();
        result
    }
}

/// The innermost module written in the file at `at` that `rest` leads into, and what is left
/// of that; nothing when all of it is declared there.
fn deepest<'r>(
    env: &Environment,
    at: FileId,
    rest: &'r [String],
) -> Option<(DeclarationId, &'r [String])> {
    let names: Vec<&str> = rest.iter().map(String::as_str).collect();
    let mut root = env.units.root(at);
    for used in 1..=names.len() {
        let Some(node) = env.table.nested.get(at, &names[..used]) else {
            return Some((root, &rest[used - 1..]));
        };
        if env.units.declaration(node).syntax.kind != Kind::Module {
            return None;
        }
        root = node;
    }
    None
}
