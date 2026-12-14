//! From a name to where it is declared.

use crate::{
    File, Reference, Target,
    definition::{Here, Imports, Root},
    index::{Index, Site, only},
    language::Space,
    manifest::Stated,
    module::{Place, join, parent, within},
    name::{Named, Path},
    package::Package,
};

/// Where a name leads: a place, and the node when it is known.
type Found = (Target, Option<u32>);

impl Index<'_> {
    /// What the file at `at` names: imports and paths, or a manifest's dependencies.
    pub(crate) fn references(&self, at: u32) -> Vec<Reference> {
        let file = &self.graph.files[at as usize];
        if let Some(language) = &file.language {
            let site = Site { file, language, node: 0, space: None };
            let find = |named| self.find(site, named);
            let names = &self.names[at as usize];
            let files = names
                .files
                .iter()
                .map(|(from, line, path)| self.beside_file(file, *from, *line, path));
            return names.named.iter().filter_map(find).chain(files).collect();
        }
        let package = self.packages.iter().find(|package| package.manifest == file.path);
        package.map_or_else(Vec::new, |package| {
            let depends = |stated| self.depends(package, file.nodes.start, stated);
            package.dependencies.iter().map(depends).collect()
        })
    }

    /// What is at `path` from the directory of `file`, which names it.
    fn beside_file(&self, file: &File, from_node: u32, line: u32, path: &str) -> Reference {
        let at = self.file_at(file, path);
        let nodes = at.map(|at| &self.graph.files[at as usize].nodes);
        Reference {
            from: from_node,
            line,
            text: from(&file.path, path),
            target: at.map_or(Target::Unknown, Target::File),
            // One in no known language has no node.
            to: nodes.filter(|nodes| !nodes.is_empty()).map(|nodes| nodes.start),
            test: self.graph.nodes[from_node as usize].test,
            imported: true,
        }
    }

    fn depends(&self, from: &Package, node: u32, stated: &Stated) -> Reference {
        let is =
            |package: &&Package| package.speaks(&from.language) && package.name == stated.package;
        let named: Vec<&Package> = self.packages.iter().filter(is).collect();
        let file = single(&named).and_then(|package| self.entry(package));
        let target = match (file, named.as_slice()) {
            (Some(file), _) => Target::File(file),
            (None, []) => Target::External(stated.package.clone()),
            (None, _) => Target::Unknown,
        };
        let to = file.map(|file| self.graph.files[file as usize].nodes.start);
        let (line, text) = (stated.line, stated.package.clone());
        Reference { from: node, line, text, target, to, test: false, imported: true }
    }

    /// What `named` is; `None` when there is nothing to say of it: a local variable, a type
    /// of the prelude.
    fn find(&self, site: Site, named: &Named) -> Option<Reference> {
        let site = Site { node: named.from, space: named.space, ..site };
        let (text, (target, to)) = self.look(site, &named.path)?;
        let from = &self.graph.nodes[named.from as usize];
        let (line, imported) = (named.line, named.space.is_none());
        Some(Reference { from: from.id, line, text, target, to, test: from.test, imported })
    }

    /// What `path` is at `site`, and its name in full.
    fn look(&self, site: Site, path: &Path) -> Option<(String, Found)> {
        let imports = &site.language.manifest.imports;
        let Some(space) = site.space else {
            let mut found = self.resolve(site, path, &[]);
            if found.0 == Target::Unknown {
                found = self.other(site, path).unwrap_or(found);
            }
            return Some((full(imports, path, &[]), found));
        };
        if space == Space::Member {
            let node = self.member(site.node, &path.text)?;
            return Some((path.text.clone(), (Target::File(self.file(node)), Some(node))));
        }
        let parts = split(&path.text, imports.member());
        let parts: Vec<String> =
            parts.iter().flat_map(|part| split(part, &imports.separator)).collect();
        let first = parts.first()?;
        if self.is_local(site.node, space, first) {
            return None;
        }
        if let Some(binding) = self.binding(site.node, first) {
            let site = Site { node: binding.within, space: None, ..site };
            let found = self.resolve(site, &binding.path, &parts[1..]);
            return Some((full(imports, &binding.path, &parts[1..]), found));
        }
        if let Some(node) = self.beside(site.node, &parts) {
            return Some((path.text.clone(), (Target::File(self.file(node)), Some(node))));
        }
        let opened = self.open(site.node).filter_map(|open| {
            self.resolve(Site { node: open.within, space: None, ..site }, &open.path, &parts).1
        });
        if let Some(node) = only(opened) {
            return Some((path.text.clone(), (Target::File(self.file(node)), Some(node))));
        }
        if parts.len() == 1 {
            return None;
        }
        // What starts with no known name is named all the same: where it is, is unknown.
        Some((path.text.clone(), self.resolve(site, path, &[])))
    }

    /// What an import is of when it is of no module: something in the file itself, as in
    /// `use Role::Name`, or a file that is no code, as in `import "./style.css"`.
    fn other(&self, site: Site, path: &Path) -> Option<Found> {
        let imports = &site.language.manifest.imports;
        let parts = split(&path.text, &imports.separator);
        if let Some(node) = self.beside(site.node, &parts) {
            return Some((Target::File(self.file(node)), Some(node)));
        }
        let rooted = imports.here == Here::Directory && imports.roots.contains_key(parts.first()?);
        let file = rooted.then(|| self.file_at(site.file, &path.text))??;
        Some((Target::File(file), None))
    }

    /// The file at `path` from the directory of `file`.
    fn file_at(&self, file: &File, path: &str) -> Option<u32> {
        let path = from(&file.path, path);
        let at = self.graph.files.binary_search_by(|file| file.path.cmp(&path)).ok()?;
        Some(at as u32)
    }

    /// Where `path`, written at `site`, leads; then `more` inside it.
    fn resolve(&self, site: Site, path: &Path, more: &[String]) -> Found {
        let imports = &site.language.manifest.imports;
        let Some(place) = self.locate(site, path, more) else {
            return (self.external(site, path), None);
        };
        if place.rest.is_empty() && imports.here != Here::Namespace {
            let file = self.own(site, &place);
            let node = self.graph.files[file as usize].nodes.start;
            // A module of several files is none of them: the first only says where it is.
            return (Target::File(file), Some(node).filter(|_| place.files.len() == 1));
        }
        if let Some(node) = self.within(&place) {
            return (Target::File(self.file(node)), Some(node));
        }
        // A namespace can be in many files: only a declaration says which.
        if imports.here == Here::Namespace && place.files.len() > 1 {
            return (Target::Unknown, None);
        }
        (Target::File(self.own(site, &place)), self.through(&place))
    }

    /// The file of `place`: the one `site` is in, when it is among them.
    fn own(&self, site: Site, place: &Place) -> u32 {
        let own = self.file(site.node);
        if place.files.contains(&own) { own } else { place.files[0] }
    }

    /// The package from outside that `path` is in, when a manifest around `site` names it.
    fn external(&self, site: Site, path: &Path) -> Target {
        let separator = &site.language.manifest.imports.separator;
        let near = self
            .packages
            .iter()
            .filter(|package| package.speaks(site.language) && package.holds(&site.file.path));
        let near = near.filter(|package| package.called_so());
        let known = near.flat_map(Package::declared);
        let known = known.filter(|known| starts(&path.text, &known.name, separator));
        let known = known.max_by_key(|known| known.name.len());
        let ours = |name: &str| self.packages.iter().any(|package| package.name == name);
        let outside = known.filter(|known| !ours(&known.package));
        outside.map_or(Target::Unknown, |known| Target::External(known.package.clone()))
    }

    /// The module `path` leads to from `site`, then `more` inside it.
    pub(crate) fn locate(&self, site: Site, path: &Path, more: &[String]) -> Option<Place<'_>> {
        let imports = &site.language.manifest.imports;
        let modules = self.modules(site.language)?;
        let parts = split(&path.text, &imports.separator);
        let rest: Vec<String> = path.member.iter().chain(more).cloned().collect();
        let all: Vec<String> = parts.iter().chain(&rest).cloned().collect();
        let home = self.home(self.file(site.node));
        let here = match imports.here {
            Here::Module => join(home, &self.scope(site.node)),
            Here::Directory => parent(&site.file.path).to_owned(),
            Here::Namespace => home.to_owned(),
        };
        let roots: Vec<Root> =
            parts.iter().map_while(|part| imports.roots.get(part).copied()).collect();
        if !roots.is_empty() {
            let base = roots.iter().fold(here, |base, root| match root {
                Root::Here => base,
                Root::Parent => parent(&base).to_owned(),
                Root::Package => self.source(site).unwrap_or(base),
            });
            return modules.under(imports, &base, &parts[roots.len()..], &rest);
        }
        let beside = match imports.here {
            Here::Module => modules.find(&here, &all, 1),
            Here::Namespace if site.space.is_none() => modules.find("", &all, 1),
            Here::Namespace => modules.find(&here, &all, 1).or_else(|| modules.find("", &all, 1)),
            Here::Directory => None,
        };
        beside.or_else(|| self.packaged(site, &parts, &rest))
    }

    /// The module at `parts` in the package they start with, or, where paths are from the
    /// root of any, in the first that has it.
    fn packaged(&self, site: Site, parts: &[String], rest: &[String]) -> Option<Place<'_>> {
        let imports = &site.language.manifest.imports;
        let modules = self.modules(site.language)?;
        let packages = || self.packages.iter().filter(|package| package.speaks(site.language));
        if imports.here == Here::Directory && imports.submodules {
            let under = |source: &str| modules.under(imports, source, parts, rest);
            let own = packages().filter(|package| package.holds(&site.file.path));
            let own = own.max_by_key(|package| package.directory.len());
            let near = own.and_then(|own| own.sources.iter().find_map(|source| under(source)));
            return near.or_else(|| {
                let sources = packages().flat_map(|one| one.sources.iter().map(String::as_str));
                let mut found: Vec<Place> = sources.chain([""]).filter_map(under).collect();
                found.dedup_by(|a, b| a.files == b.files);
                // When several have it, which is meant is for who runs it to know.
                found.pop().filter(|_| found.is_empty())
            });
        }
        let text = self.unaliased(site, &parts.join(&imports.separator));
        let named = packages().filter(|one| starts(&text, &one.name, &imports.separator));
        let named: Vec<&Package> = named.collect();
        let longest = named.iter().map(|package| package.name.len()).max()?;
        let named: Vec<&Package> =
            named.into_iter().filter(|package| package.name.len() == longest).collect();
        let package = single(&named)?;
        let after = split(&text[package.name.len()..], &imports.separator);
        let mut sources = package.sources.iter();
        let place = sources.find_map(|source| modules.under(imports, source, &after, rest));
        // The package is certain even when what is named in it is not.
        place.or_else(|| {
            let entry = package.sources.iter().map(|source| modules.get(source));
            let files = entry.into_iter().find(|files| !files.is_empty())?;
            Some(Place { files, rest: Vec::new() })
        })
    }

    /// `text` with the package it starts with called by its own name.
    fn unaliased(&self, site: Site, text: &str) -> String {
        let separator = &site.language.manifest.imports.separator;
        let near = self
            .packages
            .iter()
            .filter(|one| one.speaks(site.language) && one.holds(&site.file.path));
        let mut known = near.flat_map(Package::declared);
        let known =
            known.find(|known| known.package != known.name && starts(text, &known.name, separator));
        known.map_or_else(|| text.to_owned(), |known| text.replacen(&known.name, &known.package, 1))
    }

    /// Where the modules of `site`'s package start, when it is one of them.
    fn source(&self, site: Site) -> Option<String> {
        let path = &site.file.path;
        let holds = self.packages.iter().filter(|package| package.holds(path));
        let package = holds.max_by_key(|package| package.directory.len())?;
        let inside = |source: &&String| within(source, path);
        package.sources.iter().find(inside).cloned()
    }
}

/// The one of `packages`: when several share a name, the name does not say which.
fn single<'a>(packages: &[&'a Package]) -> Option<&'a Package> {
    if let [package] = packages { Some(package) } else { None }
}

fn split(text: &str, separator: &str) -> Vec<String> {
    // `..a.b`: one dot is here, each more is one up.
    let dots = if separator == "." { text.len() - text.trim_start_matches('.').len() } else { 0 };
    let leading = (0..dots).map(|dot| if dot == 0 { "." } else { ".." });
    let parts = text[dots..].split(separator).filter(|part| !part.is_empty());
    leading.chain(parts).map(str::to_owned).collect()
}

/// `path` from the directory of `file`, its `.` and `..` followed.
fn from(file: &str, path: &str) -> String {
    let mut parts: Vec<&str> = parent(file).split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/').filter(|part| !matches!(*part, "" | ".")) {
        if part == ".." {
            parts.truncate(parts.len().saturating_sub(1));
        } else {
            parts.push(part);
        }
    }
    parts.join("/")
}

fn starts(text: &str, name: &str, separator: &str) -> bool {
    let rest = text.strip_prefix(name).filter(|_| !name.is_empty());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(separator))
}

/// A path in full, for people.
fn full(imports: &Imports, path: &Path, more: &[String]) -> String {
    let names = path.member.iter().chain(more);
    names.fold(path.text.clone(), |text, name| text + imports.member() + name)
}
