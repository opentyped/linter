//! Names where no file is a module: what is declared has one qualified name, and a shorter one where
//! it is written, beside it, and where an import gives it that. They are looked up from the
//! inside out: what is nearer hides what is further.

use std::collections::HashSet;

use lang::{Around, Binding, Gives, Inherited, Kind, Path, Root};

use crate::{
    Name,
    package::Packages,
    resolve::Role,
    resolve::Supertypes,
    resolve::Visibility,
    resolve::{Lead, Resolution},
    resolve::{Memo, kept},
    resolve::{Site, only},
    symbol::{Declaration, Table},
};

/// Names that are looked up from the inside out.
pub(crate) struct QualifiedLookup<'i, 'a> {
    pub(crate) table: &'i Table<'a>,
    pub(crate) packages: &'i Packages<'a>,
    /// What imports of everything are of, by where each is kept.
    pub(crate) sources: &'i Memo<usize, Vec<String>>,
}

impl<'i> QualifiedLookup<'i, '_> {
    const fn visibility<'s>(&'s self, site: Site<'s>) -> Visibility<'s> {
        Visibility::new(self.packages, site)
    }

    /// What `path` is at `site`, and its name in full; nothing when it is local.
    pub(crate) fn look(&self, site: Site, path: &Path) -> Option<(Name, Lead)> {
        let parts = split(site, path);
        let first = parts.first()?;
        if site.role.space().is_some_and(|space| site.from.is_local(space, first, site.at)) {
            return None;
        }
        let mut found = self.lead(site, &parts, &mut Vec::new());
        if found.lead.is_unknown() {
            found.lead = Lead::files(self.visibility(site).files(&found.path));
        }
        let text = found.path.join(&site.language.imports().separator);
        let module = if site.role == Role::Path { text.len() } else { 0 };
        Some((Name { text, module }, found.lead))
    }

    /// Where `parts` leads from `site`; `used` are the imports that made it what it is.
    fn lead(&self, site: Site, parts: &[String], used: &mut Vec<usize>) -> Resolution {
        let imports = site.language.imports();
        let Some(first) = parts.first() else { return Resolution::named(Vec::new()) };
        match imports.roots.get(first) {
            Some(Root::Here) => {
                return self.visibility(site).resolution(&site.module(), &parts[1..]);
            }
            Some(Root::Package) => return self.visibility(site).resolution(&[], &parts[1..]),
            _ => {}
        }
        let mut unknown = false;
        for around in site.upward() {
            if let Some(found) = self.visibility(site).right_inside(around, parts) {
                return self.either(site, parts, found, used);
            }
            let given = gives(around, first);
            let itself = |one: &Binding| site.role == Role::Path && split(site, &one.path) == parts;
            let given = given.filter(|one| !used.contains(&kept(one)) && !itself(one));
            if let Some(binding) = given {
                used.push(kept(binding));
                let path = [split(site, &binding.path).as_slice(), &parts[1..]].concat();
                return self.lead(site.of(binding), &path, used);
            }
            let Some(found) = self.inherited(site, around, first) else { continue };
            if !found.lead.is_unknown() {
                return self.either(site, parts, found.inside(&parts[1..]), used);
            }
            unknown = true;
        }
        if unknown {
            return Resolution::named(parts.to_vec());
        }
        if let Some(path) = self.given_to_all(site, first).filter(|path| path != parts) {
            return self.visibility(site).resolution(&[], &[&path, &parts[1..]].concat());
        }
        self.elsewhere(site, parts, used)
    }

    /// `found`, what `parts` are; unless that is a field called as its type, of which the name may
    /// mean either: what is in an enum is of the type, and of others that is not known.
    fn either(
        &self,
        site: Site,
        parts: &[String],
        found: Resolution,
        used: &mut Vec<usize>,
    ) -> Resolution {
        let imports = site.language.imports();
        let nodes = &self.table.files.nodes;
        let is = |id: &u32| {
            let node = &nodes[*id as usize];
            let kind = node.signature.kind.as_deref().map(|kind| imports.plain(kind));
            let kind = kind.map(|kind| kind.trim_end_matches('?'));
            let last = kind.and_then(|kind| kind.rsplit(imports.separator.as_str()).next());
            node.kind == Kind::Field && node.name == parts[0] && last == Some(&node.name)
        };
        if !imports.scope.types.either
            || parts.len() == 1
            || !found.lead.declaration().is_some_and(|id| is(&id.into()))
        {
            return found;
        }
        let site = Site { role: Role::Type, arity: None, ..site };
        let of = self.lead(site, &parts[..1], used).lead.declaration().map(u32::from);
        let of = of.filter(|of| nodes[*of as usize].kind == Kind::Enum);
        match of.map_or(&[][..], |of| self.table.members.has(of, &parts[1])) {
            [] => Resolution::named(parts.to_vec()),
            members => Resolution::found(self.table, members).inside(&parts[2..]),
        }
    }

    /// What `name`, written at `site`, is of what `of` inherits, when that is a type.
    fn inherited(&self, site: Site, of: Declaration, name: &str) -> Option<Resolution> {
        let inherits = site.language.imports().scope.inherited != Inherited::Nothing;
        if !inherits || site.role == Role::Path || !of.node.kind.is_type() {
            return None;
        }
        let look = |site: Site, path: &Path| {
            self.look(site, path).and_then(|(_, found)| found.declaration()).map(u32::from)
        };
        let ancestry = Supertypes { table: self.table, site, look: &look };
        ancestry.inherits(of.node.id, name, &mut HashSet::new())
    }

    /// What `parts` is from outside its file: of what is imported with everything of something,
    /// beside the file in its namespaces, or by its qualified name.
    fn elsewhere(&self, site: Site, parts: &[String], used: &[usize]) -> Resolution {
        let scope = site.language.imports().scope;
        if scope.around == Around::All {
            return self.nested(site, parts, used);
        }
        // Where modules are in no other, only a function comes with everything of one.
        let comes =
            scope.around != Around::Nothing || (parts.len() == 1 && site.role == Role::Value);
        let opens = site.from.opening(&parts[0]);
        let opens = opens.filter(|one| comes && !used.contains(&kept(one)));
        let sources: Vec<Vec<String>> = opens.map(|open| self.source_of(site, open)).collect();
        // Of two that give it, neither is certain.
        let given: Vec<Resolution> =
            sources.iter().filter_map(|source| self.visibility(site).one(source, parts)).collect();
        let declared = given.iter().filter_map(|found| found.lead.declaration());
        if let Some(node) = only(declared.map(u32::from)) {
            let one = given.into_iter().find(|found| found.lead.declaration() == Some(node.into()));
            return one.unwrap_or_else(|| Resolution::found(self.table, &[node]));
        }
        let ours = |source: &Vec<String>| self.visibility(site).has(source);
        let hidden = scope.hides && !sources.iter().all(ours);
        let spaces = &site.from.names().spaces;
        let separator = site.language.imports().separator.as_str();
        for space in spaces.iter().rev() {
            let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
            let full = || [space.as_slice(), parts].concat();
            if let Some(found) = self.visibility(site).one(&space, parts) {
                return if hidden { Resolution::named(parts.to_vec()) } else { found };
            }
            if self.visibility(site).is_space(&full()) {
                return Resolution::named(full());
            }
        }
        if hidden && parts.len() == 1 {
            Resolution::named(parts.to_vec())
        } else {
            self.visibility(site).resolution(&[], parts)
        }
    }

    /// What `open`, an import of everything, is of, by its qualified name.
    pub(crate) fn source_of(&self, site: Site, open: &Binding) -> Vec<String> {
        let file = site.from.node.file;
        if let Some(name) = self.sources.get(file, &kept(open)) {
            return name;
        }
        let path = split(site, &open.path);
        // As written, for one that its own path leads through.
        self.sources.keep(file, kept(open), path.clone());
        let at = site.import(open);
        let Resolution { path, .. } = self.lead(at, &path, &mut vec![kept(open)]);
        self.sources.keep(file, kept(open), path.clone());
        path
    }

    /// What `parts` is at `site`, from outside its file: of the namespaces around it, the innermost
    /// first, or of what is imported; `used` are the imports that made it what it is.
    pub(crate) fn nested(&self, site: Site, parts: &[String], used: &[usize]) -> Resolution {
        let space = site.namespace();
        let mut around = (0..=space.len()).rev().filter_map(|end| {
            let found = self.visibility(site).right_in(&space[..end], parts)?;
            Some((end, found))
        });
        let near = around.next();
        if let Some((end, found)) = &near
            && *end == space.len()
            && end > &0
        {
            return found.clone();
        }
        let file = site.from.file().nodes.start;
        let shared = self.imports_of_all(site);
        let opens = site.from.opening(&parts[0]).chain(shared.iter().copied());
        let opens =
            opens.filter(|one| matches!(one.gives, Gives::All) && !used.contains(&kept(one)));
        let (mut given, mut inner) = (Vec::new(), false);
        for open in opens {
            let source = self.source_of(site, open);
            // What is imported in a namespace comes before what is around that.
            inner |= open.within != file && self.table.file(open.within) == site.from.node.file;
            given.extend(self.visibility(site).right_in(&source, parts));
        }
        let Some((_, near)) = near else {
            // Of two that give it, neither is certain; one that is in several files has one name.
            let mut given = given.into_iter();
            let Some(first) = given.next() else { return Resolution::named(parts.to_vec()) };
            let same = |other: Resolution| {
                (other.lead.declaration(), other.path)
                    == (first.lead.declaration(), first.path.clone())
            };
            return if given.all(same) { first } else { Resolution::named(parts.to_vec()) };
        };
        let same = given.iter().all(|found| found.lead.declaration() == near.lead.declaration());
        if inner && !same { Resolution::named(parts.to_vec()) } else { near }
    }

    /// The imports that every file of the package `site` is in has.
    pub(crate) fn imports_of_all(&self, site: Site) -> Vec<&'i Binding> {
        let package = |path: &str| {
            let around = self.packages.around(site.language, path);
            around.first().map(|one| one.directory())
        };
        let own = package(&site.from.file().path);
        let all = self.table.imports.shared.iter().filter(|(file, _)| {
            *file != site.from.node.file
                && package(&self.table.files.all[*file as usize].path) == own
        });
        all.map(|(_, binding)| *binding).collect()
    }

    /// What `name` stands for in every file of the package `site` is in, in its parts.
    pub(crate) fn given_to_all(&self, site: Site, name: &str) -> Option<Vec<String>> {
        let is = |one: &&Binding| matches!(&one.gives, Gives::Name(own) if own == name);
        self.imports_of_all(site).into_iter().find(is).map(|one| split(site, &one.path))
    }
}

/// The import right in `from` that gives `name`.
fn gives<'a>(from: Declaration<'a>, name: &str) -> Option<&'a Binding> {
    from.given(name).into_iter().find(|one| matches!(one.gives, Gives::Name(_)))
}

pub(crate) fn split(site: Site, path: &Path) -> Vec<String> {
    let imports = site.language.imports();
    let parts = imports.split(&path.text, &imports.separator).into_iter();
    parts.chain(path.member.clone()).collect()
}
