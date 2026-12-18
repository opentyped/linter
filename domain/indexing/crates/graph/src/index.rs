//! Every name in the code, and where it leads.

use std::collections::HashMap;

use lang::{Binding, Gives, Here, Inherited, Named, Names, Path, Space, Stand};
use manifest::{Dependency, Purpose, Source};

use manifest::Settings;

use crate::{
    File, Name, Package, Reference, Target,
    ancestry::Ancestry,
    anywhere::Anywhere,
    imported::{Imported, from},
    memo::{Memo, Opened, kept},
    module::Modules,
    name::Role,
    package::{AliasMap, Packages},
    scope::Meaning,
    scope::{Site, only},
    source::{ArityMap, Code, Declaration, Declarations, Files, Globals, PartMap},
};

/// Everything names are looked up in.
pub(crate) struct Index<'a> {
    pub(crate) code: Code<'a>,
    modules: Modules<'a>,
    packages: Packages<'a>,
    aliases: AliasMap<'a>,
    /// What names came to with everything of something.
    opened: Memo<Opened, Option<Meaning>>,
    /// What imports of everything are of, by where each is kept.
    sources: Memo<usize, Vec<String>>,
}

impl<'a> Index<'a> {
    pub(crate) fn new(
        files: Files<'a>,
        names: &'a [Names],
        packages: &'a [Package],
        settings: &'a HashMap<String, Settings>,
    ) -> Self {
        let (declarations, given) = (Declarations::new(files, names), HashMap::new());
        let paths = files.all.iter().map(|file| (file.path.as_str(), file.language.as_deref()));
        let packages = Packages::new(packages, paths);
        let arity = ArityMap::new(files, names);
        let parts = PartMap::new(files, &declarations.wholes, &arity, |file| packages.bound(file));
        let mut index = Self {
            code: Code {
                files,
                names,
                declarations,
                given,
                globals: Globals::new(names),
                parts,
                arity,
            },
            modules: Modules::new(files, names),
            packages,
            aliases: AliasMap(settings),
            opened: Memo::new(files.all.len()),
            sources: Memo::new(files.all.len()),
        };
        let called = index.call();
        for (at, names) in names.iter().enumerate() {
            for (of, binding) in names.bindings.iter().enumerate() {
                let name = match &binding.gives {
                    Gives::Name(name) => Some(name.as_str()),
                    Gives::Inside => called.get(&(at as u32, of)).copied(),
                    Gives::All => None,
                };
                let Some(name) = name else { continue };
                index.code.given.entry((binding.within, name)).or_default().push(binding);
            }
        }
        index
    }

    /// Where files are modules.
    const fn imported(&self) -> Imported<'_, 'a> {
        Imported {
            code: &self.code,
            modules: &self.modules,
            packages: &self.packages,
            aliases: &self.aliases,
        }
    }

    /// Where none is.
    const fn anywhere(&self) -> Anywhere<'_, 'a> {
        Anywhere { code: &self.code, packages: &self.packages, sources: &self.sources }
    }

    /// The names of imports that are called what the imported file says.
    fn call(&self) -> HashMap<(u32, usize), &'a str> {
        let mut called = HashMap::new();
        for (at, file) in self.code.files.all.iter().enumerate() {
            let Some(language) = &file.language else { continue };
            let nameless = self.code.names[at].bindings.iter().enumerate();
            for (of, binding) in
                nameless.filter(|(_, binding)| matches!(binding.gives, Gives::Inside))
            {
                let site = Site::new(Declaration::of(&self.code, binding.within), language);
                let place = self.imported().locate(site, &binding.path, &[]);
                let namespace = place
                    .and_then(|place| self.code.names[place.files[0] as usize].namespace.as_ref());
                called.extend(namespace.map(|name| ((at as u32, of), name.as_str())));
            }
        }
        called
    }

    /// What the file at `at` names: imports and paths, or a manifest's dependencies.
    pub(crate) fn references(&self, at: u32) -> Vec<Reference> {
        let file = &self.code.files.all[at as usize];
        if let Some(language) = &file.language {
            let site = Site::new(Declaration::of(&self.code, file.nodes.start), language);
            let find = |named| self.find(site, named);
            let names = &self.code.names[at as usize];
            let files = names
                .files
                .iter()
                .map(|(from, line, path)| self.beside_file(file, *from, *line, path));
            return names.named.iter().filter_map(find).chain(files).collect();
        }
        let package = self.packages.get_by_path(&file.path);
        package.map_or_else(Vec::new, |package| {
            let depends = |stated| self.depends(package, file.nodes.start, stated);
            let used = package.manifest.dependencies.iter();
            used.filter(|one| {
                !matches!(one.purpose, Some(Purpose::Development | Purpose::Indirect))
            })
            .map(depends)
            .collect()
        })
    }

    /// What is at `path` from the directory of `file`, which names it.
    fn beside_file(&self, file: &File, from_node: u32, line: u32, path: &str) -> Reference {
        let at = self.imported().file_at(file, path);
        let nodes = at.map(|at| &self.code.files.all[at as usize].nodes);
        let text = from(&file.path, path);
        Reference {
            from: from_node,
            line,
            name: Name { path: text.len(), text },
            origins: Vec::new(),
            target: at.map_or(Target::Unknown, Target::File),
            // One in no known language has no node.
            to: nodes.filter(|nodes| !nodes.is_empty()).map(|nodes| nodes.start),
            test: self.code.files.nodes[from_node as usize].test,
            imported: true,
        }
    }

    fn depends(&self, from: &Package, node: u32, stated: &Dependency) -> Reference {
        let here = |directory: &String| {
            let mut all = self.packages.of(&from.language);
            let package = all.find(|one| one.directory() == directory);
            package.and_then(|package| self.modules.entry(package))
        };
        let (target, file) = match &stated.source {
            Source::Directory(directory) => {
                let file = here(directory);
                (file.map_or(Target::Unknown, Target::File), file)
            }
            Source::Unknown
            | Source::Inherited(_)
            | Source::Project
            | Source::Together
            | Source::Registry
            | Source::Address(_) => (Target::External(stated.package.clone()), None),
        };
        let to = file.map(|file| self.code.files.all[file as usize].nodes.start);
        // What code calls it, so that both say the same; a manifest's own name where it cannot be.
        let text = stated.called.as_ref().unwrap_or(&stated.package).clone();
        let name = Name { path: text.len(), text };
        let line = stated.line;
        Reference {
            from: node,
            line,
            name,
            origins: Vec::new(),
            target,
            to,
            test: false,
            imported: true,
        }
    }

    /// What `named` is; `None` when there is nothing to say of it: a local variable.
    pub(crate) fn find(&self, site: Site, named: &Named) -> Option<Reference> {
        let site = Site {
            from: Declaration::of(&self.code, named.from),
            at: named.at,
            role: Role::of(named.space),
            outside: named.stand == Stand::Outside,
            arity: named.arity,
            ..site
        };
        let (mut name, found) = self.look(site, &named.path)?;
        let found =
            if named.stand == Stand::Given { Meaning::at(Target::Unknown, None) } else { found };
        let Meaning { target, to, origins } = found;
        if named.all {
            name.text = [&name.text, site.language.imports().member(), "*"].concat();
        }
        // Which part of one that is in several is meant nobody says.
        let to = to.filter(|_| matches!(target, Target::File(_)));
        let to = to.filter(|node| !self.code.declarations.overloads.contains(*node));
        let from = &self.code.files.nodes[named.from as usize];
        let (line, imported) = (named.line, named.space.is_none());
        let hidden = from.test || named.test;
        Some(Reference { from: from.id, line, name, origins, target, to, test: hidden, imported })
    }

    /// What `path` is at `site`, and its name in full.
    pub(crate) fn look(&self, site: Site, path: &Path) -> Option<(Name, Meaning)> {
        let imports = &site.language.imports();
        if imports.here == Here::Anywhere {
            return self.anywhere().look(site, path);
        }
        let Some(space) = site.role.space() else {
            let mut found = self.imported().resolve(site, path, &[]);
            if found.target == Target::Unknown {
                found = self.imported().other(site, path).unwrap_or(found);
            }
            return Some((Name::of(imports, path, &[]), found));
        };
        let written = || Name::new(&path.text);
        if space == Space::Member {
            let node = site.from.member(&path.text)?;
            return Some((written(), Meaning::node(self.code.files, node)));
        }
        if path.rooted {
            return Some((written(), self.imported().resolve(site, path, &[])));
        }
        if space == Space::Near {
            let own = self.near(site, path).map(|own| (written(), own));
            return own.or_else(|| self.look(Site { role: Role::Value, ..site }, path));
        }
        let parts = imports.split(&path.text, imports.member());
        let parts: Vec<String> =
            parts.iter().flat_map(|part| imports.split(part, &imports.separator)).collect();
        let first = parts.first()?;
        if site.from.is_local(space, first, site.at) {
            return None;
        }
        if let Some(binding) = site.from.bindings(first).first() {
            let found = self.imported().resolve(site.import(binding), &binding.path, &parts[1..]);
            return Some((Name::of(imports, &binding.path, &parts[1..]), found));
        }
        if let Some(found) = self.imported().beside(site.from, &parts) {
            return Some((written(), found));
        }
        if let Some(found) = self.opened(site, &parts) {
            return Some((written(), found));
        }
        // Declared and imported nowhere: the language has it for everyone.
        if parts.len() == 1 {
            return Some((written(), Meaning::at(Target::Unknown, None)));
        }
        // What starts with no known name is named all the same: where it is, is unknown.
        Some((written(), self.imported().resolve(site, path, &[])))
    }

    /// The member of the type around `site` that `path` starts with, when nothing local is.
    /// Where what a type inherits is its own, and is not known, that is unknown.
    fn near(&self, site: Site, path: &Path) -> Option<Meaning> {
        let names = site.language.imports();
        let first = names.split(&path.text, names.member()).into_iter().next()?;
        if site.from.is_local(Space::Value, &first, site.at) {
            return None;
        }
        let at = |node: u32| Meaning::node(self.code.files, node);
        if let Some(own) = site.from.member(&first) {
            return Some(at(own));
        }
        if names.scope.inherited == Inherited::Nothing {
            return None;
        }
        let look = |site: Site, path: &Path| self.look(site, path).and_then(|(_, found)| found.to);
        let ancestry = Ancestry { code: &self.code, site, look: &look };
        ancestry.above(site.from.node.id, &first).map(Meaning::from)
    }

    /// What `parts` are of what is opened around `site`: used there as if an import had named it.
    fn opened(&self, site: Site, parts: &[String]) -> Option<Meaning> {
        let opens: Vec<&Binding> = site.from.opening(&parts[0]).collect();
        if opens.is_empty() {
            return None;
        }
        let key = (opens.iter().map(|one| kept(one)).collect(), parts.to_vec());
        self.opened.get_or(site.from.node.file, key, || self.open_in(site, &opens, parts))
    }

    fn open_in(&self, site: Site, opens: &[&Binding], parts: &[String]) -> Option<Meaning> {
        let opened =
            opens.iter().map(|open| self.imported().resolve(site.import(open), &open.path, parts));
        let (known, rest): (Vec<Meaning>, Vec<Meaning>) =
            opened.partition(|found| found.to.is_some());
        if !known.is_empty() {
            only(known.iter().filter_map(|found| found.to))?;
            return known.into_iter().next();
        }
        let mut passed = rest.into_iter().filter(|found| !found.origins.is_empty());
        passed.next().filter(|_| passed.next().is_none())
    }
}
