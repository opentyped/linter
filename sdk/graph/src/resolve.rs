//! From a name to where it is declared.

use lang::{Binding, Here, Imports, Kind, Named, Path, Root, Space};
use packager::{Dependency, Purpose, Source};

use crate::{
    File, Package, Reference, Spelled, Target,
    above::Above,
    found::Found,
    index::{Index, Site, only},
    memory::Seen,
    module::{Place, along, join, parent, within},
};

impl Index<'_> {
    /// What the file at `at` names: imports and paths, or a manifest's dependencies.
    pub(crate) fn references(&self, at: u32) -> Vec<Reference> {
        let file = &self.graph.files[at as usize];
        if let Some(language) = &file.language {
            let site = Site { file, language, node: 0, at: 0, space: None };
            let find = |named| self.find(site, named);
            let names = &self.names[at as usize];
            let files = names
                .files
                .iter()
                .map(|(from, line, path)| self.beside_file(file, *from, *line, path));
            return names.named.iter().filter_map(find).chain(files).collect();
        }
        let package = self.packages.iter().find(|package| package.path == file.path);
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
        let at = self.file_at(file, path);
        let nodes = at.map(|at| &self.graph.files[at as usize].nodes);
        let text = from(&file.path, path);
        Reference {
            from: from_node,
            line,
            name: Spelled { path: text.len(), text },
            origins: Vec::new(),
            target: at.map_or(Target::Unknown, Target::File),
            // One in no known language has no node.
            to: nodes.filter(|nodes| !nodes.is_empty()).map(|nodes| nodes.start),
            test: self.graph.nodes[from_node as usize].test,
            imported: true,
        }
    }

    fn depends(&self, from: &Package, node: u32, stated: &Dependency) -> Reference {
        let here = |directory: &String| {
            let mut all = self.packages.iter();
            let package =
                all.find(|one| one.speaks(&from.language) && one.directory() == directory);
            package.and_then(|package| self.entry(package))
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
        let to = file.map(|file| self.graph.files[file as usize].nodes.start);
        // What code calls it, so that both say the same; a manifest's own name where it cannot be.
        let text = stated.called.as_ref().unwrap_or(&stated.package).clone();
        let name = Spelled { path: text.len(), text };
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
        let site = Site { node: named.from, at: named.at, space: named.space, ..site };
        let (mut name, Found { target, to, origins }) = self.look(site, &named.path)?;
        if named.all {
            name.text = [&name.text, site.language.imports().member(), "*"].concat();
        }
        let from = &self.graph.nodes[named.from as usize];
        let (line, imported) = (named.line, named.space.is_none());
        let hidden = from.test || named.test;
        Some(Reference { from: from.id, line, name, origins, target, to, test: hidden, imported })
    }

    /// What `path` is at `site`, and its name in full.
    pub(crate) fn look(&self, site: Site, path: &Path) -> Option<(Spelled, Found)> {
        let imports = &site.language.imports();
        if imports.here == Here::Anywhere {
            return self.anywhere(site, path);
        }
        let Some(space) = site.space else {
            let mut found = self.resolve(site, path, &[]);
            if found.target == Target::Unknown {
                found = self.other(site, path).unwrap_or(found);
            }
            return Some((Spelled::of(imports, path, &[]), found));
        };
        let written = || Spelled { text: path.text.clone(), path: 0 };
        if space == Space::Member {
            let node = self.member(site.node, &path.text)?;
            return Some((written(), Found::at(Target::File(self.file(node)), Some(node))));
        }
        if path.rooted {
            return Some((written(), self.resolve(site, path, &[])));
        }
        if space == Space::Near {
            let own = self.near(site, path).map(|own| (written(), own));
            return own.or_else(|| self.look(Site { space: Some(Space::Value), ..site }, path));
        }
        let parts = imports.split(&path.text, imports.member());
        let parts: Vec<String> =
            parts.iter().flat_map(|part| imports.split(part, &imports.separator)).collect();
        let first = parts.first()?;
        if self.is_local(site, space, first) {
            return None;
        }
        if let Some(binding) = self.binding(site.node, first) {
            let site = Site { node: binding.within, space: None, ..site };
            let found = self.resolve(site, &binding.path, &parts[1..]);
            return Some((Spelled::of(imports, &binding.path, &parts[1..]), found));
        }
        if let Some(node) = self.beside(site.node, &parts) {
            return Some((written(), Found::at(Target::File(self.file(node)), Some(node))));
        }
        if let Some(found) = self.opened(site, &parts) {
            return Some((written(), found));
        }
        // Declared and imported nowhere: the language has it for everyone.
        if parts.len() == 1 {
            return Some((written(), Found::at(Target::Unknown, None)));
        }
        // What starts with no known name is named all the same: where it is, is unknown.
        Some((written(), self.resolve(site, path, &[])))
    }

    /// The member of the type around `site` that `path` starts with, when nothing local is.
    /// Where what a type inherits is its own, and is not known, that is unknown.
    fn near(&self, site: Site, path: &Path) -> Option<Found> {
        let names = site.language.imports();
        let first = names.split(&path.text, names.member()).into_iter().next()?;
        if self.is_local(site, Space::Value, &first) {
            return None;
        }
        let at = |node: u32| Found::at(Target::File(self.file(node)), Some(node));
        if let Some(own) = self.member(site.node, &first) {
            return Some(at(own));
        }
        if !names.scope.inherited {
            return None;
        }
        match self.above(site.node, &first) {
            Above::Is(node) => Some(at(node)),
            Above::Unknown => Some(Found::at(Target::Unknown, None)),
            Above::Nothing => None,
        }
    }

    /// What `parts` are of what is opened around `site`: used there as if an import had named it.
    fn opened(&self, site: Site, parts: &[String]) -> Option<Found> {
        let opens: Vec<&Binding> = self.opening(site.node, &parts[0]).collect();
        if opens.is_empty() {
            return None;
        }
        let key =
            (opens.iter().map(|one| std::ptr::from_ref(*one).addr()).collect(), parts.to_vec());
        self.memory.opened(self.file(site.node), key, || self.open_in(site, &opens, parts))
    }

    fn open_in(&self, site: Site, opens: &[&Binding], parts: &[String]) -> Option<Found> {
        let opened = opens.iter().map(|open| {
            self.resolve(Site { node: open.within, space: None, ..site }, &open.path, parts)
        });
        let (known, rest): (Vec<Found>, Vec<Found>) = opened.partition(|found| found.to.is_some());
        if !known.is_empty() {
            only(known.iter().filter_map(|found| found.to))?;
            return known.into_iter().next();
        }
        let mut passed = rest.into_iter().filter(|found| !found.origins.is_empty());
        passed.next().filter(|_| passed.next().is_none())
    }

    /// What an import is of when it is of no module: something in the file itself, as in
    /// `use Role::Name`, or a file that is no code, as in `import "./style.css"`.
    fn other(&self, site: Site, path: &Path) -> Option<Found> {
        let imports = &site.language.imports();
        let parts = imports.split(&path.text, &imports.separator);
        if let Some(node) = self.beside(site.node, &parts) {
            return Some(Found::at(Target::File(self.file(node)), Some(node)));
        }
        let rooted = imports.here == Here::Directory && imports.roots.contains_key(parts.first()?);
        let file = if rooted {
            self.file_at(site.file, &path.text)
        } else {
            self.aliased(site, &path.text, |path| self.path(path))
        }?;
        Some(Found::at(Target::File(file), None))
    }

    /// The file at `path` from the directory of `file`.
    fn file_at(&self, file: &File, path: &str) -> Option<u32> {
        self.path(&from(&file.path, path))
    }

    /// The file at `path`, from the root.
    pub(crate) fn path(&self, path: &str) -> Option<u32> {
        let files = &self.graph.files;
        files.binary_search_by(|file| file.path.as_str().cmp(path)).ok().map(|at| at as u32)
    }

    /// Where `path`, written at `site`, leads; then `more` inside it.
    fn resolve(&self, site: Site, path: &Path, more: &[String]) -> Found {
        let imports = &site.language.imports();
        let Some(place) = self.locate(site, path, more) else {
            // Which package of the project it is of is certain, where what it names there is not:
            // what that package offers may be there only once it is built.
            let Some(own) = self.meant(site, &path.text) else {
                return Found::at(self.external(site, path), None);
            };
            let file = self.entry(own.0);
            let node = file.map(|file| self.graph.files[file as usize].nodes.start);
            return Found::at(file.map_or(Target::Unknown, Target::File), node);
        };
        if place.rest.is_empty() && imports.here != Here::Namespace {
            let file = self.own(site, &place);
            let node = self.graph.files[file as usize].nodes.start;
            // A module of several files is none of them: the first only says where it is.
            return Found::at(Target::File(file), Some(node).filter(|_| place.files.len() == 1));
        }
        if let Some(node) = self.within(&place) {
            // A module in a file is as far as a name leads that the module only passes on.
            let module = self.graph.nodes[node as usize].kind == Kind::Module;
            let origins =
                if module { self.passed(&place, &mut Seen::default()) } else { Vec::new() };
            return Found { target: Target::File(self.file(node)), to: Some(node), origins };
        }
        // A namespace can be in many files: only a declaration says which.
        if imports.here == Here::Namespace && place.files.len() > 1 {
            return Found::at(Target::Unknown, None);
        }
        let to = self.through(&place);
        let origins =
            if to.is_none() { self.passed(&place, &mut Seen::default()) } else { Vec::new() };
        Found { target: Target::File(self.own(site, &place)), to, origins }
    }

    /// The file of `place`: the one `site` is in, when it is among them.
    fn own(&self, site: Site, place: &Place) -> u32 {
        let own = self.file(site.node);
        if place.files.contains(&own) { own } else { place.files[0] }
    }

    /// The module `path` leads to from `site`, then `more` inside it.
    pub(crate) fn locate(&self, site: Site, path: &Path, more: &[String]) -> Option<Place<'_>> {
        let imports = &site.language.imports();
        let modules = self.modules(site.language)?;
        let parts = imports.split(&path.text, &imports.separator);
        let rest: Vec<String> = path.member.iter().chain(more).cloned().collect();
        let all: Vec<String> = parts.iter().chain(&rest).cloned().collect();
        let home = self.home(self.file(site.node));
        let here = match imports.here {
            Here::Module => join(home, &self.scope(site.node)),
            Here::Directory => parent(&site.file.path).to_owned(),
            Here::Anywhere => return None,
            Here::Namespace => home.to_owned(),
        };
        if path.rooted {
            let found =
                if imports.here == Here::Namespace { modules.find("", &all, 1) } else { None };
            return found.or_else(|| self.packaged(site, &parts, &rest));
        }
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
            // Where a path with no root is from here too, nothing is that root.
            Here::Directory if imports.roots.contains_key("") => {
                modules.under(imports, &here, &parts, &rest)
            }
            Here::Directory | Here::Anywhere => None,
        };
        let aliased = || {
            let find = |path: &str| {
                let own = self.path(path).and_then(|at| self.alone(modules, at));
                let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
                own.or_else(|| Some(modules.under(imports, "", &parts, &[])?.files))
            };
            let files = self.aliased(site, &path.text, find)?;
            Some(Place { files, rest: rest.clone() })
        };
        beside.or_else(aliased).or_else(|| self.packaged(site, &parts, &rest))
    }

    /// Where the modules of `site`'s package start, when it is one of them.
    fn source(&self, site: Site) -> Option<String> {
        let path = &site.file.path;
        let holds = self.packages.iter().filter(|package| package.holds(path));
        let package = holds.max_by_key(|package| package.directory().len())?;
        let inside = |source: &&String| within(source, path);
        package.program(path).or_else(|| package.manifest.roots.iter().find(inside).cloned())
    }
}

/// `path` from the directory of `file`.
fn from(file: &str, path: &str) -> String {
    along(parent(file), path)
}

pub(crate) fn starts(text: &str, name: &str, separator: &str) -> bool {
    let rest = text.strip_prefix(name).filter(|_| !name.is_empty());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(separator))
}

impl Spelled {
    /// What an import is of, without what it takes from there.
    #[must_use]
    pub fn whole(&self) -> &str {
        &self.text[..self.path]
    }

    /// `path`, as an import has it, and `more` inside it.
    pub(crate) fn of(imports: &Imports, path: &Path, more: &[String]) -> Self {
        let names = path.member.iter().chain(more);
        let text = names.fold(path.text.clone(), |text, name| text + imports.member() + name);
        Self { text, path: path.text.len() }
    }
}
