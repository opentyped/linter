//! Every name in the code, and where it leads.

use std::collections::HashMap;

use lang::{Binding as Import, Gives, Here, Named, Names, Path, Stand};
use manifest::Settings;

use crate::{
    Name, Package, Reference,
    ancestry::Ancestry,
    anywhere::Anywhere,
    imported::Imported,
    memo::{Memo, Opened, kept},
    module::Modules,
    name::Role,
    package::{AliasMap, Packages},
    scope::{Binding, Lead, Scope, Site, only},
    source::{ArityMap, Code, Declaration, Declarations, Files, Globals, PartMap},
};

/// Everything names are looked up in.
pub(crate) struct Index<'a> {
    pub(crate) code: Code<'a>,
    pub(crate) modules: Modules<'a>,
    pub(crate) packages: Packages<'a>,
    aliases: AliasMap<'a>,
    /// What names came to with everything of something.
    opened: Memo<Opened, Option<Lead>>,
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
    pub(crate) const fn imported(&self) -> Imported<'_, 'a> {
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
        let (mut name, lead) = self.look(site, &named.path)?;
        let lead = if named.stand == Stand::Given { Lead::Unknown } else { lead };
        if named.all {
            name.text = [&name.text, site.language.imports().member(), "*"].concat();
        }
        let lead = lead.told(self.code.files, &self.code.declarations.overloads);
        let from = &self.code.files.nodes[named.from as usize];
        let reference = Reference::new(from.id, named.line, name, lead, self.code.files);
        let (test, imported) = (from.test || named.test, named.space.is_none());
        Some(Reference { test, imported, ..reference })
    }

    /// What `path` is at `site`, and its name in full.
    pub(crate) fn look(&self, site: Site, path: &Path) -> Option<(Name, Lead)> {
        let imports = &site.language.imports();
        if imports.here == Here::Anywhere {
            return self.anywhere().look(site, path);
        }
        let written = || Name::new(&path.text);
        match site.role {
            Role::Path => Some((Name::of(imports, path, &[]), self.import(site, path))),
            Role::Member => self.member(site, path).map(|lead| (written(), lead)),
            _ if path.rooted => Some((written(), self.imported().resolve(site, path, &[]))),
            Role::Near => {
                let near = self.member(site, path).map(|lead| (written(), lead));
                near.or_else(|| self.look(Site { role: Role::Value, ..site }, path))
            }
            Role::Value | Role::Type => self.named(site, path),
        }
    }

    /// Where the import of `path` at `site` leads: a module; else what it is of when it is of no
    /// module, something in the file itself, as in `use Role::Name`, or a file that is no code, as
    /// in `import "./style.css"`.
    fn import(&self, site: Site, path: &Path) -> Lead {
        let found = self.imported().resolve(site, path, &[]);
        if !matches!(found, Lead::Unknown) {
            return found;
        }
        let imports = &site.language.imports();
        let parts = imports.split(&path.text, &imports.separator);
        let beside = Scope::beside(site.from, &self.modules, &parts);
        let near = beside.iter().find_map(|scope| self.settle(site, &parts, scope.bind(&parts)));
        near.or_else(|| self.imported().file(site, path).map(Lead::File)).unwrap_or(found)
    }

    /// The member of the type around `site` that `path` is, or starts with where it may be a value
    /// too, when nothing local is. Where what a type inherits is its own, and is not known, that is
    /// unknown.
    fn member(&self, site: Site, path: &Path) -> Option<Lead> {
        let near = site.role == Role::Near;
        let parts = [if near { site.near(path)? } else { path.text.clone() }];
        let scopes = Scope::members(site.from, near);
        scopes.iter().find_map(|scope| self.settle(site, &parts, scope.bind(&parts)))
    }

    /// What `path`, neither a member nor from the root, is at `site`, and its name in full: what
    /// the scopes around say, else unknown, or where a path of several parts leads.
    fn named(&self, site: Site, path: &Path) -> Option<(Name, Lead)> {
        let imports = &site.language.imports();
        let parts = imports.split(&path.text, imports.member());
        let parts: Vec<String> =
            parts.iter().flat_map(|part| imports.split(part, &imports.separator)).collect();
        if site.from.is_local(site.role.space()?, parts.first()?, site.at) {
            return None;
        }
        let written = || Name::new(&path.text);
        for scope in Scope::chain(site.from, &self.modules, &parts) {
            let binding = scope.bind(&parts);
            let name = binding.import().map(|one| Name::of(imports, &one.path, &parts[1..]));
            if let Some(lead) = self.settle(site, &parts, binding) {
                return Some((name.unwrap_or_else(written), lead));
            }
        }
        // Declared and imported nowhere, the language has it for everyone; what starts with no
        // known name is named all the same, and where it is, is unknown.
        let one = parts.len() == 1;
        let lead = if one { Lead::Unknown } else { self.imported().resolve(site, path, &[]) };
        Some((written(), lead))
    }

    /// What `binding`, a scope's answer for `parts` at `site`, comes to; nothing when it is not
    /// there.
    fn settle(&self, site: Site, parts: &[String], binding: Binding) -> Option<Lead> {
        match binding {
            Binding::Unbound => None,
            Binding::Unknown => Some(Lead::Unknown),
            Binding::Declared(id) => Some(Lead::Declaration(id)),
            Binding::Imported(one) => {
                Some(self.imported().resolve(site.import(one), &one.path, &parts[1..]))
            }
            Binding::Opened(globs) => self.opened(site, &globs, parts),
            Binding::Inherited => {
                let look = |site: Site, path: &Path| {
                    self.look(site, path).and_then(|(_, found)| found.declaration()).map(u32::from)
                };
                let ancestry = Ancestry { code: &self.code, site, look: &look };
                ancestry.above(site.from.node.id, &parts[0]).map(|whole| whole.lead)
            }
        }
    }

    /// What `parts` are of what `globs`, imports of everything at `site`, give: used there as if an
    /// import had named it.
    fn opened(&self, site: Site, globs: &[&Import], parts: &[String]) -> Option<Lead> {
        let key = (globs.iter().map(|one| kept(one)).collect(), parts.to_vec());
        self.opened.get_or(site.from.node.file, key, || self.open_in(site, globs, parts))
    }

    fn open_in(&self, site: Site, opens: &[&Import], parts: &[String]) -> Option<Lead> {
        let opened =
            opens.iter().map(|open| self.imported().resolve(site.import(open), &open.path, parts));
        let (known, rest): (Vec<Lead>, Vec<Lead>) =
            opened.partition(|found| found.declaration().is_some());
        if !known.is_empty() {
            only(known.iter().filter_map(|found| found.declaration().map(u32::from)))?;
            return known.into_iter().next();
        }
        let mut passed = rest.into_iter().filter(|found| !found.origins().is_empty());
        passed.next().filter(|_| passed.next().is_none())
    }
}
