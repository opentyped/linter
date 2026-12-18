//! From a path to where it leads, where files are modules.

use std::collections::HashSet;

use lang::{Binding, Here, Kind, Path, Root};

use word::path::{along, join, parent, within};

use crate::{
    File, Name, Origin, Target,
    meaning::Meaning,
    memo::kept,
    module::{Modules, Place},
    name::Role,
    package::{Aliases, Packages},
    scope::{Site, only},
    source::{Code, Declaration},
};

/// What imports lead to.
#[derive(Clone, Copy)]
pub(crate) struct Imported<'i, 'a> {
    pub(crate) code: &'i Code<'a>,
    pub(crate) modules: &'i Modules<'a>,
    pub(crate) packages: &'i Packages<'a>,
    pub(crate) aliases: &'i Aliases<'a>,
}

impl<'i> Imported<'i, '_> {
    /// The node `place` names in its own files.
    pub(crate) fn within(&self, place: &Place) -> Option<u32> {
        place.files.iter().find_map(|file| {
            let rest = self.code.inside(*file, &place.rest);
            let names: Vec<&str> = rest.iter().map(String::as_str).collect();
            let mut used = (1..=names.len()).rev();
            used.find_map(|used| self.code.declarations.declared.get(*file, &names[..used]))
        })
    }

    fn follow(&self, place: &Place, trail: &mut Trail) -> Option<u32> {
        for at in place.files.iter() {
            let file = &self.code.files.all[*at as usize];
            let (root, language) = (file.nodes.start, file.language.as_ref()?);
            if !trail.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let names = self.code.inside(*at, &place.rest);
            let to = |binding: &Binding, rest: &[String], trail: &mut Trail| {
                let site = Site::new(Declaration::of(self.code, binding.within), language);
                let place = self.locate(site, &binding.path, rest)?;
                let whole = || self.code.files.all[place.files[0] as usize].nodes.start;
                let whole = place.rest.is_empty().then(whole);
                whole.or_else(|| self.within(&place)).or_else(|| self.follow(&place, trail))
            };
            let mut bindings = Declaration::of(self.code, root).bindings(names.first()?);
            bindings.retain(|binding| binding.passed);
            let found: Vec<u32> = if bindings.is_empty() {
                let opening =
                    Declaration::of(self.code, root).opening(&names[0]).filter(|one| one.passed);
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
            let file = &self.code.files.all[*at as usize];
            let Some(language) = &file.language else { continue };
            let (imports, rest) = (&language.imports(), self.code.inside(*at, &place.rest));
            let Some((root, rest)) = self.deepest(*at, &rest) else { continue };
            if !trail.places.insert((*at, place.rest.clone())) {
                continue;
            }
            let from = |binding: &Binding, rest: &[String], trail: &mut Trail| {
                let site = Site::new(Declaration::of(self.code, binding.within), language);
                match self.locate(site, &binding.path, rest) {
                    Some(place) => self.passed(&place, trail),
                    None => vec![Origin {
                        name: Name::of(imports, &binding.path, rest),
                        target: self.packages.external(
                            site.language,
                            &site.from.file().path,
                            &binding.path.text,
                        ),
                    }],
                }
            };
            let mut bindings = Declaration::of(self.code, root).bindings(&rest[0]);
            bindings.retain(|binding| binding.passed);
            if !bindings.is_empty() {
                return bindings.into_iter().flat_map(|one| from(one, &rest[1..], trail)).collect();
            }
            let opened =
                Declaration::of(self.code, root).opening(&rest[0]).filter(|one| one.passed);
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
        let mut root = self.code.files.all[at as usize].nodes.start;
        for used in 1..=names.len() {
            let Some(node) = self.code.declarations.declared.get(at, &names[..used]) else {
                return Some((root, &rest[used - 1..]));
            };
            if self.code.files.nodes[node as usize].kind != Kind::Module {
                return None;
            }
            root = node;
        }
        None
    }

    /// What `parts` names around `from` in its file, or beside it in its module. Of what a function around it
    /// declares by that name, whether it is meant there or something outside, the block it is in and where it
    /// is written say: neither is known.
    pub(crate) fn beside(&self, from: Declaration, parts: &[String]) -> Option<Meaning> {
        let file = from.node.file;
        // What is in a type is not called by its name alone.
        let around =
            from.upward().filter(|one| !one.node.kind.is_type() && one.node.kind != Kind::Impl);
        for one in around {
            let own = one.around();
            let names: Vec<&str> =
                own.iter().copied().chain(parts.iter().map(String::as_str)).collect();
            let Some(node) = self.code.declarations.declared.get(file, &names) else {
                continue;
            };
            if one.node.kind == Kind::Module || one.node.parent.is_none() {
                return Some(Meaning::node(self.code.files, node));
            }
            return Some(Meaning::at(Target::Unknown, None));
        }
        let language = from.file().language.as_ref()?;
        let files = self.modules.of(language)?.get(self.modules.home(file));
        let nameless =
            language.imports().here == Here::Namespace && self.modules.home(file).is_empty();
        let place = Place { files: files.into(), rest: parts.to_vec() };
        let node = if nameless { None } else { self.within(&place) }?;
        Some(Meaning::node(self.code.files, node))
    }

    /// What an import is of when it is of no module: something in the file itself, as in
    /// `use Role::Name`, or a file that is no code, as in `import "./style.css"`.
    pub(crate) fn other(&self, site: Site, path: &Path) -> Option<Meaning> {
        let imports = &site.language.imports();
        let parts = imports.split(&path.text, &imports.separator);
        if let Some(found) = self.beside(site.from, &parts) {
            return Some(found);
        }
        let rooted = imports.here == Here::Directory && imports.roots.contains_key(parts.first()?);
        let file = if rooted {
            self.file_at(site.from.file(), &path.text)
        } else {
            self.aliased(site, &path.text, |path| self.code.files.get_by_path(path))
        }?;
        Some(Meaning::at(Target::File(file), None))
    }

    /// The file at `path` from the directory of `file`.
    pub(crate) fn file_at(&self, file: &File, path: &str) -> Option<u32> {
        self.code.files.get_by_path(&from(&file.path, path))
    }

    /// Where `path`, written at `site`, leads; then `more` inside it.
    pub(crate) fn resolve(&self, site: Site, path: &Path, more: &[String]) -> Meaning {
        let imports = &site.language.imports();
        let Some(place) = self.locate(site, path, more) else {
            // Which package of the project it is of is certain, where what it names there is not:
            // what that package offers may be there only once it is built.
            let Some(own) =
                self.packages.find_by_name(site.language, &site.from.file().path, &path.text)
            else {
                return Meaning::at(
                    self.packages.external(site.language, &site.from.file().path, &path.text),
                    None,
                );
            };
            let file = self.code.files.get_by_path(&own.0.path);
            let node = file.map(|file| self.code.files.all[file as usize].nodes.start);
            return Meaning::at(file.map_or(Target::Unknown, Target::File), node);
        };
        if place.rest.is_empty() && imports.here != Here::Namespace {
            let file = place.file(site.from.node.file);
            let node = self.code.files.all[file as usize].nodes.start;
            // A module of several files is none of them: the first only says where it is.
            return Meaning::at(Target::File(file), Some(node).filter(|_| place.files.len() == 1));
        }
        if let Some(node) = self.within(&place) {
            // A module in a file is as far as a name leads that the module only passes on.
            let module = self.code.files.nodes[node as usize].kind == Kind::Module;
            let origins =
                if module { self.passed(&place, &mut Trail::default()) } else { Vec::new() };
            return Meaning { origins, ..Meaning::node(self.code.files, node) };
        }
        // A namespace can be in many files: only a declaration says which.
        if imports.here == Here::Namespace && place.files.len() > 1 {
            // All of it is in each of them; something in it that none declares is not known.
            let all = place.rest.is_empty().then(|| Target::Several(place.files.to_vec()));
            return Meaning::at(all.unwrap_or(Target::Unknown), None);
        }
        // What its files pass on from others, each looked at once.
        let to = self.follow(&place, &mut Trail::default());
        let origins =
            if to.is_none() { self.passed(&place, &mut Trail::default()) } else { Vec::new() };
        Meaning { origins, ..Meaning::at(Target::File(place.file(site.from.node.file)), to) }
    }

    /// The module `path` leads to from `site`, then `more` inside it.
    pub(crate) fn locate(&self, site: Site, path: &Path, more: &[String]) -> Option<Place<'i>> {
        let imports = &site.language.imports();
        let modules = self.modules.of(site.language)?;
        let parts = imports.split(&path.text, &imports.separator);
        let rest: Vec<String> = path.member.iter().chain(more).cloned().collect();
        let all: Vec<String> = parts.iter().chain(&rest).cloned().collect();
        let home = self.modules.home(site.from.node.file);
        let here = match imports.here {
            Here::Module => {
                let in_file = site.from.upward().filter(|one| one.node.kind == Kind::Module);
                let mut names: Vec<String> = in_file.map(|one| one.node.name.clone()).collect();
                names.reverse();
                join(home, &names)
            }
            Here::Directory => parent(&site.from.file().path).to_owned(),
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
            let files = self.aliased(site, &path.text, find)?;
            Some(Place { files: files.into(), rest: rest.clone() })
        };
        beside.or_else(aliased).or_else(|| self.packaged(site, &parts, &rest))
    }

    /// What `find` has where `text`, named at `site`, is by a name the project has for it.
    pub(crate) fn aliased<T: PartialEq>(
        &self,
        site: Site,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.aliases.find(site.language, &site.from.file().path, text, find)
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
