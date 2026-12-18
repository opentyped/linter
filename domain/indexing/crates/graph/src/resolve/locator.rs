//! From a path to where it leads, where files are modules.

use std::collections::HashSet;

use lang::{Binding, Here, Kind, Path, Root};

use word::path::{along, parent, within};

use crate::{
    File, Name, Origin, Target,
    module::{Modules, Place},
    package::{AliasMap, Packages},
    resolve::Role,
    resolve::kept,
    resolve::{Export, Lead},
    resolve::{Site, only},
    symbol::{Declaration, Table},
};

/// What imports lead to.
#[derive(Clone, Copy)]
pub(crate) struct Locator<'i, 'a> {
    pub(crate) table: &'i Table<'a>,
    pub(crate) modules: &'i Modules<'a>,
    pub(crate) packages: &'i Packages<'a>,
    pub(crate) aliases: &'i AliasMap<'a>,
}

impl<'i> Locator<'i, '_> {
    fn follow(&self, place: &Place, trail: &mut Trail) -> Option<u32> {
        for at in place.files.iter() {
            let file = &self.table.files.all[*at as usize];
            let (root, language) = (file.nodes.start, file.language.as_ref()?);
            if !trail.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let names = self.table.inside(*at, &place.rest);
            let to = |binding: &Binding, rest: &[String], trail: &mut Trail| {
                let site = Site::new(Declaration::of(self.table, binding.within), language);
                let place = self.locate(site, &binding.path, rest)?;
                let whole = || self.table.files.all[place.files[0] as usize].nodes.start;
                let whole = place.rest.is_empty().then(whole);
                whole.or_else(|| place.declared(self.table)).or_else(|| self.follow(&place, trail))
            };
            let mut bindings = Declaration::of(self.table, root).bindings(names.first()?);
            bindings.retain(|binding| binding.passed);
            let found: Vec<u32> = if bindings.is_empty() {
                let opening =
                    Declaration::of(self.table, root).opening(&names[0]).filter(|one| one.passed);
                let opening: Vec<&Binding> = opening.filter(|one| trail.open(one)).collect();
                opening.into_iter().filter_map(|one| to(one, &names, trail)).collect()
            } else {
                bindings.into_iter().filter_map(|one| to(one, &names[1..], trail)).collect()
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
    pub(crate) fn passed(&self, place: &Place, trail: &mut Trail) -> Vec<Origin> {
        for at in place.files.iter() {
            let file = &self.table.files.all[*at as usize];
            let Some(language) = &file.language else { continue };
            let (imports, rest) = (&language.imports(), self.table.inside(*at, &place.rest));
            let Some((root, rest)) = self.deepest(*at, &rest) else { continue };
            if !trail.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let from = |binding: &Binding, rest: &[String], trail: &mut Trail| {
                let site = Site::new(Declaration::of(self.table, binding.within), language);
                match self.locate(site, &binding.path, rest) {
                    Some(place) => self.passed(&place, trail),
                    None => vec![Origin {
                        name: Name::of(imports, &binding.path, rest),
                        target: Lead::outside(self.packages, site, &binding.path.text)
                            .split(self.table.files)
                            .0,
                    }],
                }
            };
            let mut bindings = Declaration::of(self.table, root).bindings(&rest[0]);
            bindings.retain(|binding| binding.passed);
            if !bindings.is_empty() {
                return bindings.into_iter().flat_map(|one| from(one, &rest[1..], trail)).collect();
            }
            let opened =
                Declaration::of(self.table, root).opening(&rest[0]).filter(|one| one.passed);
            let opened =
                opened.map(|one| if trail.open(one) { from(one, rest, trail) } else { Vec::new() });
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
        let mut root = self.table.files.all[at as usize].nodes.start;
        for used in 1..=names.len() {
            let Some(node) = self.table.nested.get(at, &names[..used]) else {
                return Some((root, &rest[used - 1..]));
            };
            if self.table.files.nodes[node as usize].kind != Kind::Module {
                return None;
            }
            root = node;
        }
        None
    }

    /// The file of the project `path`, imported at `site`, is by its path: from the directory of
    /// the file where the language says so, else by a name the project has for it.
    pub(crate) fn file(&self, site: Site, path: &Path) -> Option<u32> {
        let imports = &site.language.imports();
        let first = imports.split(&path.text, &imports.separator).into_iter().next()?;
        if imports.here == Here::Directory && imports.roots.contains_key(&first) {
            return self.file_at(site.from.file(), &path.text);
        }
        let file = &site.from.file().path;
        self.aliases
            .find(site.language, file, &path.text, |path| self.table.files.get_by_path(path))
    }

    /// The file at `path` from the directory of `file`.
    pub(crate) fn file_at(&self, file: &File, path: &str) -> Option<u32> {
        self.table.files.get_by_path(&from(&file.path, path))
    }

    /// Where `path`, written at `site`, leads; then `more` inside it.
    pub(crate) fn resolve(&self, site: Site, path: &Path, more: &[String]) -> Lead {
        let Some(place) = self.locate(site, path, more) else { return self.unplaced(site, path) };
        let (here, own) = (site.language.imports().here, place.file(site.from.node.file));
        let whole = (place.rest.is_empty() && here != Here::Namespace).then(|| {
            // A module of several files is none of them: the first only says where it is.
            let one = place.files.len() == 1;
            if one { Lead::file(self.table.files, own) } else { Lead::Target(Target::File(own)) }
        });
        let declared = || place.declared(self.table).map(|node| self.declared(&place, node));
        // A namespace can be in many files: only a declaration says which. All of it is in each of
        // them; something in it that none declares is not known.
        let spread = || {
            (here == Here::Namespace && place.files.len() > 1).then(|| {
                if place.rest.is_empty() {
                    Lead::Target(Target::Several(place.files.to_vec()))
                } else {
                    Lead::Target(Target::Unknown)
                }
            })
        };
        whole.or_else(declared).or_else(spread).unwrap_or_else(|| self.passed_on(own, &place))
    }

    /// Where `path`, at `site`, leads where it is of no module here: which package of the project
    /// it is of is certain, where what it names there is not, for what that package offers may be
    /// there only once it is built; else what is outside.
    fn unplaced(&self, site: Site, path: &Path) -> Lead {
        let file = &site.from.file().path;
        let Some((own, _)) = self.packages.find_by_name(site.language, file, &path.text) else {
            return Lead::outside(self.packages, site, &path.text);
        };
        let file = self.table.files.get_by_path(&own.path);
        file.map_or(Lead::Target(Target::Unknown), |file| Lead::file(self.table.files, file))
    }

    /// The declaration `node` that `place` has; a module in a file is as far as a name leads that
    /// the module only passes on.
    fn declared(&self, place: &Place, node: u32) -> Lead {
        let module = self.table.files.nodes[node as usize].kind == Kind::Module;
        let origins = if module { self.passed(place, &mut Trail::default()) } else { Vec::new() };
        Lead::passes(node.into(), origins)
    }

    /// What the files of `place`, `own` among them, pass on from others, each looked at once.
    fn passed_on(&self, own: u32, place: &Place) -> Lead {
        match self.follow(place, &mut Trail::default()) {
            Some(to) => Lead::Reexport(own, Export::Declaration(to.into())),
            None => Lead::reexport(own, self.passed(place, &mut Trail::default())),
        }
    }

    /// The module `path` leads to from `site`, then `more` inside it.
    pub(crate) fn locate(&self, site: Site, path: &Path, more: &[String]) -> Option<Place<'i>> {
        let imports = &site.language.imports();
        let modules = self.modules.of(site.language)?;
        let parts = imports.split(&path.text, &imports.separator);
        let rest: Vec<String> = path.member.iter().chain(more).cloned().collect();
        let all: Vec<String> = parts.iter().chain(&rest).cloned().collect();
        let home = self.modules.name(site.from.node.file);
        let here = site.start(home)?;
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
            Here::Namespace if site.role == Role::Path => modules.find("", &all, 1),
            Here::Namespace => modules.find(&here, &all, 1).or_else(|| modules.find("", &all, 1)),
            // Where a path with no root is from here too, nothing is that root.
            Here::Directory if imports.roots.contains_key("") => {
                modules.under(imports, &here, &parts, &rest)
            }
            Here::Directory | Here::Anywhere => None,
        };
        let aliased = || {
            let find = |path: &str| self.modules.at(site.language, path);
            let files =
                self.aliases.find(site.language, &site.from.file().path, &path.text, find)?;
            Some(Place { files: files.into(), rest: rest.clone() })
        };
        beside.or_else(aliased).or_else(|| self.packaged(site, &parts, &rest))
    }

    /// The module at `parts` in the package they start with, or, where paths are from the
    /// root of any, in the first that has it.
    pub(crate) fn packaged(
        &self,
        site: Site,
        parts: &[String],
        rest: &[String],
    ) -> Option<Place<'i>> {
        let imports = &site.language.imports();
        let modules = self.modules.of(site.language)?;
        if imports.here == Here::Directory && imports.submodules {
            let under = |source: &str| modules.under(imports, source, parts, rest);
            let own = self.packages.around(site.language, &site.from.file().path);
            let near = own
                .first()
                .and_then(|own| own.manifest.roots.iter().find_map(|source| under(source)));
            return near.or_else(|| {
                let packages = self.packages.of(site.language);
                let sources =
                    packages.flat_map(|one| one.manifest.roots.iter().map(String::as_str));
                let mut found: Vec<Place> = sources.chain([""]).filter_map(under).collect();
                found.dedup_by(|a, b| a.files == b.files);
                // When several have it, which is meant is for who runs it to know.
                found.pop().filter(|_| found.is_empty())
            });
        }
        let text = parts.join(&imports.separator);
        let (package, name) =
            self.packages.find_by_name(site.language, &site.from.file().path, &text)?;
        let after = imports.split(&text[name..], &imports.separator);
        if let Some(files) = self.modules.offered(package, &after.join(&imports.separator)) {
            let files = Some(files).filter(|files| !files.is_empty())?;
            return Some(Place { files: files.into(), rest: rest.to_vec() });
        }
        let mut sources = package.manifest.roots.iter();
        let place = sources.find_map(|source| modules.under(imports, source, &after, rest));
        // The package is certain even when what is named in it is not.
        place.or_else(|| {
            let entry = package.manifest.roots.iter().map(|source| modules.get(source));
            let files = entry.into_iter().find(|files| !files.is_empty())?;
            Some(Place { files: files.into(), rest: Vec::new() })
        })
    }

    /// Where the modules of `site`'s package start, when it is one of them.
    fn source(&self, site: Site) -> Option<String> {
        let path = &site.from.file().path;
        let around = self.packages.around(site.language, path);
        let package = around.first()?;
        let inside = |source: &&String| within(source, path);
        package.program(path).or_else(|| package.manifest.roots.iter().find(inside).cloned())
    }
}

/// `path` from the directory of `file`.
pub(crate) fn from(file: &str, path: &str) -> String {
    along(parent(file), path)
}

/// Where a search through what files pass on was already.
#[derive(Default)]
pub(crate) struct Trail {
    pub(crate) places: HashSet<(u32, Vec<String>)>,
    opened: HashSet<usize>,
}

impl Trail {
    /// Whether `open`, an import of everything, is not being looked through yet. What is in it
    /// by a longer name is not: it would be asked what its own path is.
    pub(crate) fn open(&mut self, open: &Binding) -> bool {
        self.opened.insert(kept(open))
    }
}
