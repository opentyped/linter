//! Names where no file is a module: what is declared has one whole name, and a shorter one where
//! it is written, beside it, and where an import gives it that. They are looked up from the
//! inside out: what is nearer hides what is further.

use std::collections::HashSet;

use lang::{Around, Binding, Gives, Inherited, Kind, Path, Root, Space};

use crate::{
    Package, Spelled, Target,
    above::{Above, Heirs},
    found::Found,
    homes::Homes,
    memory::Memory,
    scopes::{Site, only},
    whole::{Led, Whole},
};

/// Names that are looked up from the inside out.
pub(crate) struct Anywhere<'i, 'a> {
    pub(crate) whole: Whole<'i, 'a>,
    pub(crate) homes: &'i Homes<'a>,
    pub(crate) memory: &'i Memory,
}

impl<'i> Anywhere<'i, '_> {
    /// What `path` is at `site`, and its name in full; nothing when it is local.
    pub(crate) fn look(&self, site: Site, path: &Path) -> Option<(Spelled, Found)> {
        let parts = split(site, path);
        let first = parts.first()?;
        if site.space.is_some_and(|space| self.whole.scopes.is_local(site, space, first)) {
            return None;
        }
        let (node, name) = self.lead(site, &parts, &mut Vec::new());
        let target = node.map_or_else(
            || match self.whole.files_of(site, &name).as_slice() {
                [] => Target::Unknown,
                [file] => Target::File(*file),
                files => Target::Several(files.to_vec()),
            },
            |node| self.whole.scopes.symbols.found(&[node]).target,
        );
        let text = name.join(&site.language.imports().separator);
        let path = if site.space.is_none() { text.len() } else { 0 };
        Some((Spelled { text, path }, Found::at(target, node)))
    }

    /// Where `parts` leads from `site`; `used` are the imports that made it what it is.
    fn lead(&self, site: Site, parts: &[String], used: &mut Vec<usize>) -> Led {
        let imports = site.language.imports();
        let Some(first) = parts.first() else { return (None, Vec::new()) };
        match imports.roots.get(first) {
            Some(Root::Here) => return self.whole.whole(site, &self.whole.here(site), &parts[1..]),
            Some(Root::Package) => return self.whole.whole(site, &[], &parts[1..]),
            _ => {}
        }
        let mut unknown = false;
        for around in self.whole.scopes.outward(site) {
            if let Some(found) = self.whole.right_inside(site, around, parts) {
                return self.either(site, parts, found, used);
            }
            let given = self.gives(around.id, first);
            let itself = |one: &Binding| site.space.is_none() && split(site, &one.path) == parts;
            let given = given.filter(|one| !used.contains(&kept(one)) && !itself(one));
            if let Some(binding) = given {
                used.push(kept(binding));
                let path = [split(site, &binding.path).as_slice(), &parts[1..]].concat();
                return self.lead(
                    Site { node: binding.within, outside: false, ..site },
                    &path,
                    used,
                );
            }
            if imports.scope.inherited != Inherited::Nothing
                && site.space.is_some()
                && around.kind.is_type()
            {
                match self.inherited(site, around.id, first) {
                    Above::Is(nodes) => {
                        let found = self.whole.led(&nodes, &parts[1..]);
                        return self.either(site, parts, found, used);
                    }
                    Above::Unknown => unknown = true,
                    Above::Nothing => {}
                }
            }
        }
        if unknown {
            return (None, parts.to_vec());
        }
        if let Some(path) = self.given_to_all(site, first).filter(|path| path != parts) {
            return self.whole.whole(site, &[], &[&path, &parts[1..]].concat());
        }
        self.elsewhere(site, parts, used)
    }

    /// `found`, what `parts` are; unless that is a field called as its type, of which the name may
    /// mean either: what is in an enum is of the type, and of others that is not known.
    fn either(&self, site: Site, parts: &[String], found: Led, used: &mut Vec<usize>) -> Led {
        let imports = site.language.imports();
        let nodes = &self.whole.scopes.graph.nodes;
        let is = |id: &u32| {
            let node = &nodes[*id as usize];
            let kind = node.signature.kind.as_deref().map(|kind| imports.plain(kind));
            let kind = kind.map(|kind| kind.trim_end_matches('?'));
            let last = kind.and_then(|kind| kind.rsplit(imports.separator.as_str()).next());
            node.kind == Kind::Field && node.name == parts[0] && last == Some(&node.name)
        };
        if !imports.scope.types.either || parts.len() == 1 || !found.0.is_some_and(|id| is(&id)) {
            return found;
        }
        let site = Site { space: Some(Space::Type), arity: None, ..site };
        let (of, _) = self.lead(site, &parts[..1], used);
        let of = of.filter(|of| nodes[*of as usize].kind == Kind::Enum);
        match of.and_then(|of| self.whole.scopes.declared.has(of, &parts[1])) {
            Some(member) => self.whole.led(&[member], &parts[2..]),
            None => (None, parts.to_vec()),
        }
    }

    /// What `name`, written at `site`, is of what the type `of` inherits.
    fn inherited(&self, site: Site, of: u32, name: &str) -> Above {
        let look = |site: Site, path: &Path| self.look(site, path).and_then(|(_, found)| found.to);
        let heirs = Heirs { scopes: self.whole.scopes, site, look: &look };
        heirs.inherits(of, name, &mut HashSet::new())
    }

    /// What `parts` is from outside its file: of what is imported with everything of something,
    /// beside the file in its namespaces, or by its whole name.
    fn elsewhere(&self, site: Site, parts: &[String], used: &[usize]) -> Led {
        let scope = site.language.imports().scope;
        if scope.around == Around::All {
            return self.nested(site, parts, used);
        }
        // Where modules are in no other, only a function comes with everything of one.
        let comes = scope.around != Around::Nothing
            || (parts.len() == 1 && site.space == Some(Space::Value));
        let opens = self.whole.scopes.opening(site.node, &parts[0]);
        let opens = opens.filter(|one| comes && !used.contains(&kept(one)));
        let sources: Vec<Vec<String>> = opens.map(|open| self.source_of(site, open)).collect();
        // Of two that give it, neither is certain.
        let given: Vec<Led> =
            sources.iter().filter_map(|source| self.whole.one(site, source, parts)).collect();
        if let Some(node) = only(given.iter().filter_map(|(node, _)| *node)) {
            let name = given.into_iter().find(|(it, _)| *it == Some(node)).map(|(_, name)| name);
            return (Some(node), name.unwrap_or_default());
        }
        let ours = |source: &Vec<String>| self.whole.sight(site).has(source);
        let hidden = scope.hides && !sources.iter().all(ours);
        let spaces = &self.whole.scopes.names[self.whole.scopes.file(site.node) as usize].spaces;
        let separator = site.language.imports().separator.as_str();
        for space in spaces.iter().rev() {
            let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
            let full = || [space.as_slice(), parts].concat();
            if let Some(found) = self.whole.one(site, &space, parts) {
                return if hidden { (None, parts.to_vec()) } else { found };
            }
            if self.whole.sight(site).is_space(&full()) {
                return (None, full());
            }
        }
        if hidden && parts.len() == 1 {
            (None, parts.to_vec())
        } else {
            self.whole.whole(site, &[], parts)
        }
    }

    /// What `open`, an import of everything, is of, by its whole name.
    pub(crate) fn source_of(&self, site: Site, open: &Binding) -> Vec<String> {
        let file = self.whole.scopes.file(site.node);
        if let Some(name) = self.memory.source(file, kept(open)) {
            return name;
        }
        let path = split(site, &open.path);
        // As written, for one that its own path leads through.
        self.memory.keep_source(file, kept(open), path.clone());
        let at = Site { node: open.within, space: None, outside: false, ..site };
        let (_, name) = self.lead(at, &path, &mut vec![kept(open)]);
        self.memory.keep_source(file, kept(open), name.clone());
        name
    }

    /// The import right in `node` that gives `name`.
    fn gives(&self, node: u32, name: &str) -> Option<&Binding> {
        self.whole
            .scopes
            .given(node, name)
            .into_iter()
            .find(|one| matches!(one.gives, Gives::Name(_)))
    }

    /// What `parts` is at `site`, from outside its file: of the namespaces around it, the innermost
    /// first, or of what is imported; `used` are the imports that made it what it is.
    pub(crate) fn nested(&self, site: Site, parts: &[String], used: &[usize]) -> Led {
        let space = self.whole.space_of(site);
        let mut around = (0..=space.len()).rev().filter_map(|end| {
            let found = self.whole.right_in(site, &space[..end], parts)?;
            Some((end, found))
        });
        let near = around.next();
        if let Some((end, found)) = &near
            && *end == space.len()
            && end > &0
        {
            return found.clone();
        }
        let file =
            self.whole.scopes.graph.files[self.whole.scopes.file(site.node) as usize].nodes.start;
        let shared = self.imports_of_all(site);
        let opens = self.whole.scopes.opening(site.node, &parts[0]).chain(shared.iter().copied());
        let opens =
            opens.filter(|one| matches!(one.gives, Gives::All) && !used.contains(&kept(one)));
        let (mut given, mut inner) = (Vec::new(), false);
        for open in opens {
            let source = self.source_of(site, open);
            // What is imported in a namespace comes before what is around that.
            inner |= open.within != file
                && self.whole.scopes.file(open.within) == self.whole.scopes.file(site.node);
            given.extend(self.whole.right_in(site, &source, parts));
        }
        let Some((_, near)) = near else {
            // Of two that give it, neither is certain; one that is in several files has one name.
            let mut given = given.into_iter();
            let Some(first) = given.next() else { return (None, parts.to_vec()) };
            return if given.all(|other| other == first) { first } else { (None, parts.to_vec()) };
        };
        let same = given.iter().all(|(node, _)| *node == near.0);
        if inner && !same { (None, parts.to_vec()) } else { near }
    }

    /// The imports that every file of the package `site` is in has.
    pub(crate) fn imports_of_all(&self, site: Site) -> Vec<&'i Binding> {
        let package = |path: &str| {
            let holds = self.homes.packages.iter().filter(|one| one.speaks(site.language));
            let holds = holds.filter(|one| one.holds(path)).map(Package::directory);
            holds.max_by_key(|directory| directory.len())
        };
        let own = package(&site.file.path);
        let all = self.whole.scopes.declared.shared.iter().filter(|(file, _)| {
            *file != self.whole.scopes.file(site.node)
                && package(&self.whole.scopes.graph.files[*file as usize].path) == own
        });
        all.map(|(_, binding)| *binding).collect()
    }

    /// What `name` stands for in every file of the package `site` is in, in its parts.
    pub(crate) fn given_to_all(&self, site: Site, name: &str) -> Option<Vec<String>> {
        let is = |one: &&Binding| matches!(&one.gives, Gives::Name(own) if own == name);
        self.imports_of_all(site).into_iter().find(is).map(|one| split(site, &one.path))
    }
}

/// Which import `binding` is: where it is kept.
pub(crate) fn kept(binding: &Binding) -> usize {
    std::ptr::from_ref(binding).addr()
}

pub(crate) fn split(site: Site, path: &Path) -> Vec<String> {
    let imports = site.language.imports();
    let parts = imports.split(&path.text, &imports.separator).into_iter();
    parts.chain(path.member.clone()).collect()
}
