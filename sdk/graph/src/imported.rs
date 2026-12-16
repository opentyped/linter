//! From a path to where it leads, where files are modules.

use lang::{Binding, Here, Kind, Path, Root};

use crate::{
    File, Origin, Spelled, Target,
    found::Found,
    homes::Homes,
    memory::Seen,
    module::{Place, along, join, parent, within},
    needs::Needs,
    scopes::{Scopes, Site, only},
};

/// What imports lead to.
#[derive(Clone, Copy)]
pub(crate) struct Imported<'i, 'a> {
    pub(crate) scopes: &'i Scopes<'a>,
    pub(crate) homes: &'i Homes<'a>,
}

impl<'i> Imported<'i, '_> {
    /// The node `place` names in its own files.
    pub(crate) fn within(&self, place: &Place) -> Option<u32> {
        place.files.iter().find_map(|file| {
            let rest = self.scopes.inside(*file, &place.rest);
            let names: Vec<&str> = rest.iter().map(String::as_str).collect();
            let mut used = (1..=names.len()).rev();
            used.find_map(|used| {
                self.scopes.declared.by_file.get(&(*file, names[..used].to_vec())).copied()
            })
        })
    }

    /// The node `place` names in what its files pass on from others, each looked at once.
    pub(crate) fn through(&self, place: &Place) -> Option<u32> {
        self.follow(place, &mut Seen::default())
    }

    fn follow(&self, place: &Place, seen: &mut Seen) -> Option<u32> {
        for at in place.files.iter() {
            let file = &self.scopes.graph.files[*at as usize];
            let (root, language) = (file.nodes.start, file.language.as_ref()?);
            if !seen.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let names = self.scopes.inside(*at, &place.rest);
            let to = |binding: &Binding, rest: &[String], seen: &mut Seen| {
                let site = Site { file, language, node: binding.within, at: 0, space: None };
                let place = self.locate(site, &binding.path, rest)?;
                let whole = || self.scopes.graph.files[place.files[0] as usize].nodes.start;
                let whole = place.rest.is_empty().then(whole);
                whole.or_else(|| self.within(&place)).or_else(|| self.follow(&place, seen))
            };
            let mut bindings = self.scopes.bindings(root, names.first()?);
            bindings.retain(|binding| binding.passed);
            let found: Vec<u32> = if bindings.is_empty() {
                let opening = self.scopes.opening(root, &names[0]).filter(|one| one.passed);
                let opening: Vec<&Binding> = opening.filter(|one| seen.open(one)).collect();
                opening.into_iter().filter_map(|one| to(one, &names, seen)).collect()
            } else {
                bindings.into_iter().filter_map(|one| to(one, &names[1..], seen)).collect()
            };
            let found = only(found.into_iter());
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// What `place` names that its files only pass on, and that is of no file here: as the last
    /// of them imports it, or each, when that is one of several. When several give all they have
    /// and any could have it, none is certain.
    pub(crate) fn passed(&self, place: &Place, seen: &mut Seen) -> Vec<Origin> {
        for at in place.files.iter() {
            let file = &self.scopes.graph.files[*at as usize];
            let Some(language) = &file.language else { continue };
            let (imports, rest) = (&language.imports(), self.scopes.inside(*at, &place.rest));
            let Some((root, rest)) = self.deepest(*at, &rest) else { continue };
            if !seen.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let from = |binding: &Binding, rest: &[String], seen: &mut Seen| {
                let site = Site { file, language, node: binding.within, at: 0, space: None };
                match self.locate(site, &binding.path, rest) {
                    Some(place) => self.passed(&place, seen),
                    None => vec![Origin {
                        name: Spelled::of(imports, &binding.path, rest),
                        target: Needs { homes: self.homes }.external(site, &binding.path),
                    }],
                }
            };
            let mut bindings = self.scopes.bindings(root, &rest[0]);
            bindings.retain(|binding| binding.passed);
            if !bindings.is_empty() {
                return bindings.into_iter().flat_map(|one| from(one, &rest[1..], seen)).collect();
            }
            let opened = self.scopes.opening(root, &rest[0]).filter(|one| one.passed);
            let opened =
                opened.map(|one| if seen.open(one) { from(one, rest, seen) } else { Vec::new() });
            let mut opened = opened.filter(|origins| !origins.is_empty());
            if let (Some(one), None) = (opened.next(), opened.next()) {
                return one;
            }
        }
        Vec::new()
    }

    /// The innermost module written in the file at `at` that `rest` leads into, and what is left
    /// of that; nothing when all of it is declared there.
    fn deepest<'r>(&self, at: u32, rest: &'r [String]) -> Option<(u32, &'r [String])> {
        let names: Vec<&str> = rest.iter().map(String::as_str).collect();
        let mut root = self.scopes.graph.files[at as usize].nodes.start;
        for used in 1..=names.len() {
            let Some(node) = self.scopes.declared.by_file.get(&(at, names[..used].to_vec())) else {
                return Some((root, &rest[used - 1..]));
            };
            if self.scopes.graph.nodes[*node as usize].kind != Kind::Module {
                return None;
            }
            root = *node;
        }
        None
    }

    /// What `parts` names around `node` in its file, or beside it in its module.
    pub(crate) fn beside(&self, node: u32, parts: &[String]) -> Option<u32> {
        let file = self.scopes.graph.nodes[node as usize].file;
        let mut around = self.scopes.scope(node);
        loop {
            let names = around.iter().chain(parts).map(String::as_str).collect();
            if let Some(node) = self.scopes.declared.by_file.get(&(file, names)) {
                return Some(*node);
            }
            if around.pop().is_none() {
                break;
            }
        }
        let language = self.scopes.graph.files[file as usize].language.as_ref()?;
        let files = self.homes.modules(language)?.get(self.homes.home(file));
        let nameless =
            language.imports().here == Here::Namespace && self.homes.home(file).is_empty();
        let place = Place { files: files.into(), rest: parts.to_vec() };
        if nameless { None } else { self.within(&place) }
    }

    /// What an import is of when it is of no module: something in the file itself, as in
    /// `use Role::Name`, or a file that is no code, as in `import "./style.css"`.
    pub(crate) fn other(&self, site: Site, path: &Path) -> Option<Found> {
        let imports = &site.language.imports();
        let parts = imports.split(&path.text, &imports.separator);
        if let Some(node) = self.beside(site.node, &parts) {
            return Some(Found::at(Target::File(self.scopes.file(node)), Some(node)));
        }
        let rooted = imports.here == Here::Directory && imports.roots.contains_key(parts.first()?);
        let file = if rooted {
            self.file_at(site.file, &path.text)
        } else {
            self.homes.aliased(site, &path.text, |path| self.homes.path(path))
        }?;
        Some(Found::at(Target::File(file), None))
    }

    /// The file at `path` from the directory of `file`.
    pub(crate) fn file_at(&self, file: &File, path: &str) -> Option<u32> {
        self.homes.path(&from(&file.path, path))
    }

    /// Where `path`, written at `site`, leads; then `more` inside it.
    pub(crate) fn resolve(&self, site: Site, path: &Path, more: &[String]) -> Found {
        let imports = &site.language.imports();
        let Some(place) = self.locate(site, path, more) else {
            // Which package of the project it is of is certain, where what it names there is not:
            // what that package offers may be there only once it is built.
            let Some(own) = Needs { homes: self.homes }.meant(site, &path.text) else {
                return Found::at(Needs { homes: self.homes }.external(site, path), None);
            };
            let file = self.homes.path(&own.0.path);
            let node = file.map(|file| self.scopes.graph.files[file as usize].nodes.start);
            return Found::at(file.map_or(Target::Unknown, Target::File), node);
        };
        if place.rest.is_empty() && imports.here != Here::Namespace {
            let file = self.own(site, &place);
            let node = self.scopes.graph.files[file as usize].nodes.start;
            // A module of several files is none of them: the first only says where it is.
            return Found::at(Target::File(file), Some(node).filter(|_| place.files.len() == 1));
        }
        if let Some(node) = self.within(&place) {
            // A module in a file is as far as a name leads that the module only passes on.
            let module = self.scopes.graph.nodes[node as usize].kind == Kind::Module;
            let origins =
                if module { self.passed(&place, &mut Seen::default()) } else { Vec::new() };
            return Found { target: Target::File(self.scopes.file(node)), to: Some(node), origins };
        }
        // A namespace can be in many files: only a declaration says which.
        if imports.here == Here::Namespace && place.files.len() > 1 {
            // All of it is in each of them; something in it that none declares is not known.
            let all = place.rest.is_empty().then(|| Target::Several(place.files.to_vec()));
            return Found::at(all.unwrap_or(Target::Unknown), None);
        }
        let to = self.through(&place);
        let origins =
            if to.is_none() { self.passed(&place, &mut Seen::default()) } else { Vec::new() };
        Found { target: Target::File(self.own(site, &place)), to, origins }
    }

    /// The file of `place`: the one `site` is in, when it is among them.
    fn own(&self, site: Site, place: &Place) -> u32 {
        let own = self.scopes.file(site.node);
        if place.files.contains(&own) { own } else { place.files[0] }
    }

    /// The module `path` leads to from `site`, then `more` inside it.
    pub(crate) fn locate(&self, site: Site, path: &Path, more: &[String]) -> Option<Place<'i>> {
        let imports = &site.language.imports();
        let modules = self.homes.modules(site.language)?;
        let parts = imports.split(&path.text, &imports.separator);
        let rest: Vec<String> = path.member.iter().chain(more).cloned().collect();
        let all: Vec<String> = parts.iter().chain(&rest).cloned().collect();
        let home = self.homes.home(self.scopes.file(site.node));
        let here = match imports.here {
            Here::Module => join(home, &self.scopes.scope(site.node)),
            Here::Directory => parent(&site.file.path).to_owned(),
            Here::Anywhere => return None,
            Here::Namespace => home.to_owned(),
        };
        if path.rooted {
            let found =
                if imports.here == Here::Namespace { modules.find("", &all, 1) } else { None };
            return found.or_else(|| Needs { homes: self.homes }.packaged(site, &parts, &rest));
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
            let find = |path: &str| self.homes.at(site.language, modules, path);
            let files = self.homes.aliased(site, &path.text, find)?;
            Some(Place { files: files.into(), rest: rest.clone() })
        };
        beside
            .or_else(aliased)
            .or_else(|| Needs { homes: self.homes }.packaged(site, &parts, &rest))
    }

    /// Where the modules of `site`'s package start, when it is one of them.
    fn source(&self, site: Site) -> Option<String> {
        let path = &site.file.path;
        let holds = self.homes.packages.iter().filter(|package| package.holds(path));
        let package = holds.max_by_key(|package| package.directory().len())?;
        let inside = |source: &&String| within(source, path);
        package.program(path).or_else(|| package.manifest.roots.iter().find(inside).cloned())
    }
}

/// `path` from the directory of `file`.
pub(crate) fn from(file: &str, path: &str) -> String {
    along(parent(file), path)
}
