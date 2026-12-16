//! Names where no file is a module: what is declared has one whole name, and a shorter one where
//! it is written, beside it, and where an import gives it that. They are looked up from the
//! inside out: what is nearer hides what is further.

use std::collections::HashSet;

use lang::{Around, Binding, Gives, Kind, Node, Path, Root, Space};

use crate::{
    Spelled, Target,
    above::Above,
    found::Found,
    index::{Index, Site, only},
};

/// What a name is, when that is known, and its whole name, as far as it is.
pub(crate) type Led = (Option<u32>, Vec<String>);

impl Index<'_> {
    /// What `path` is at `site`, and its name in full; nothing when it is local.
    pub(crate) fn anywhere(&self, site: Site, path: &Path) -> Option<(Spelled, Found)> {
        let parts = split(site, path);
        let first = parts.first()?;
        if site.space.is_some_and(|space| self.is_local(site, space, first)) {
            return None;
        }
        let (node, name) = self.lead(site, &parts, &mut Vec::new());
        let target = node.map_or_else(
            || match self.files_of(site, &name).as_slice() {
                [] => Target::Unknown,
                [file] => Target::File(*file),
                files => Target::Several(files.to_vec()),
            },
            |node| Target::File(self.file(node)),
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
            Some(Root::Here) => return self.whole(site, &self.here(site), &parts[1..]),
            Some(Root::Package) => return self.whole(site, &[], &parts[1..]),
            _ => {}
        }
        let mut unknown = false;
        for around in self.upward(&self.graph.nodes[site.node as usize]) {
            if let Some(found) = self.right_inside(site, around, parts) {
                return found;
            }
            let given = self.gives(around.id, first);
            let itself = |one: &Binding| site.space.is_none() && split(site, &one.path) == parts;
            let given = given.filter(|one| !used.contains(&kept(one)) && !itself(one));
            if let Some(binding) = given {
                used.push(kept(binding));
                let path = [split(site, &binding.path).as_slice(), &parts[1..]].concat();
                return self.lead(Site { node: binding.within, ..site }, &path, used);
            }
            if imports.scope.inherited && site.space.is_some() && around.kind.is_type() {
                match self.inherits(around.id, first, &mut HashSet::new()) {
                    Above::Is(node) => return (Some(node), parts.to_vec()),
                    Above::Unknown => unknown = true,
                    Above::Nothing => {}
                }
            }
        }
        if unknown {
            return (None, parts.to_vec());
        }
        if let Some(path) = self.given_to_all(site, first).filter(|path| path != parts) {
            return self.whole(site, &[], &[&path, &parts[1..]].concat());
        }
        self.elsewhere(site, parts, used)
    }

    /// What `parts` is when `around`, in the same file, declares the first of them: that, or
    /// something of it that is not known.
    fn right_inside(&self, site: Site, around: &Node, parts: &[String]) -> Option<Led> {
        let base = self.name(around);
        let is = |node: &&u32| {
            let node = &self.graph.nodes[**node as usize];
            let mut outer = self.upward(node);
            node.file == around.file
                && (around.parent.is_none() || outer.any(|it| it.id == around.id))
        };
        self.longest(site, &base, parts, |nodes| nodes.iter().filter(is).copied().collect())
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
        let opens = self.opening(site.node, &parts[0]);
        let opens = opens.filter(|one| comes && !used.contains(&kept(one)));
        let sources: Vec<Vec<String>> = opens.map(|open| self.source_of(site, open)).collect();
        // Of two that give it, neither is certain.
        let given: Vec<Led> =
            sources.iter().filter_map(|source| self.one(site, source, parts)).collect();
        if let Some(node) = only(given.iter().filter_map(|(node, _)| *node)) {
            let name = given.into_iter().find(|(it, _)| *it == Some(node)).map(|(_, name)| name);
            return (Some(node), name.unwrap_or_default());
        }
        let ours = |source: &Vec<String>| {
            self.is_space(site.language, source) || !self.named(site.language, source).is_empty()
        };
        let hidden = scope.hides && !sources.iter().all(ours);
        let spaces = &self.names[self.file(site.node) as usize].spaces;
        let separator = site.language.imports().separator.as_str();
        for space in spaces.iter().rev() {
            let space: Vec<String> = space.split(separator).map(str::to_owned).collect();
            let full = || [space.as_slice(), parts].concat();
            if let Some(found) = self.one(site, &space, parts) {
                return if hidden { (None, parts.to_vec()) } else { found };
            }
            if self.is_space(site.language, &full()) {
                return (None, full());
            }
        }
        if hidden && parts.len() == 1 {
            (None, parts.to_vec())
        } else {
            self.whole(site, &[], parts)
        }
    }

    /// What `open`, an import of everything, is of, by its whole name.
    pub(crate) fn source_of(&self, site: Site, open: &Binding) -> Vec<String> {
        let file = self.file(site.node);
        if let Some(name) = self.memory.source(file, kept(open)) {
            return name;
        }
        let path = split(site, &open.path);
        // As written, for one that its own path leads through.
        self.memory.keep_source(file, kept(open), path.clone());
        let at = Site { node: open.within, space: None, ..site };
        let (_, name) = self.lead(at, &path, &mut vec![kept(open)]);
        self.memory.keep_source(file, kept(open), name.clone());
        name
    }

    /// The same as [`Self::one`], or that it is not known.
    fn whole(&self, site: Site, base: &[String], parts: &[String]) -> Led {
        self.one(site, base, parts).unwrap_or_else(|| (None, [base, parts].concat()))
    }

    /// What `parts` is in `base`, whichever file that is in; nothing when several have it.
    pub(crate) fn one(&self, site: Site, base: &[String], parts: &[String]) -> Option<Led> {
        self.longest(site, base, parts, |nodes| {
            let file = nodes.first().map(|node| self.file(*node));
            let one = nodes.iter().all(|node| Some(self.file(*node)) == file);
            if one { nodes.to_vec() } else { Vec::new() }
        })
    }

    /// What the longest start of `parts` in `base` is, of the nodes `of` leaves. What is left
    /// over is a member of it: its code may not declare it, when a macro or what it extends does.
    fn longest(
        &self,
        site: Site,
        base: &[String],
        parts: &[String],
        of: impl Fn(&[u32]) -> Vec<u32>,
    ) -> Option<Led> {
        // Where modules are in no other, a longer name is another module: only a last member
        // may be left.
        let flat = site.language.imports().scope.around == Around::Nothing;
        let value = site.space == Some(Space::Value);
        let least = if flat { parts.len() - usize::from(value && parts.len() > 1) } else { 1 };
        (least..=parts.len()).rev().find_map(|used| {
            let name = [base, &parts[..used]].concat();
            let nodes = of(&self.named(site.language, &name));
            let left = used < parts.len();
            let node = self.pick(site, &nodes, left)?;
            let known = !left || site.space != Some(Space::Type);
            Some((Some(node).filter(|_| known), [base, parts].concat()))
        })
    }

    /// Which of `nodes`, of one name, is meant: a type, or the one thing that is called so and
    /// has members of its own.
    fn pick(&self, site: Site, nodes: &[u32], left: bool) -> Option<u32> {
        let node = |id: u32| &self.graph.nodes[id as usize];
        let types = |id: &&u32| node(**id).kind.is_type() || node(**id).kind == Kind::TypeAlias;
        // What is in a type is of each one of it: by a name, only what is in the other is meant.
        let alone = |id: &&u32| {
            let parent = node(**id).parent.map(node);
            parent.is_none_or(|parent| !parent.kind.is_type())
        };
        let found = if site.space == Some(Space::Type) && !left {
            nodes.iter().find(types)
        } else {
            let mut others = nodes.iter().filter(|id| !types(id));
            others.clone().find(alone).or_else(|| others.next())
        };
        found.or_else(|| nodes.first()).copied()
    }

    /// The whole name of what is around `site`.
    pub(crate) fn here(&self, site: Site) -> Vec<String> {
        let mut around = self.upward(&self.graph.nodes[site.node as usize]);
        let module = |node: &&Node| matches!(node.kind, Kind::Module | Kind::Interface);
        around.find(module).map(|node| self.name(node)).unwrap_or_default()
    }

    /// The whole name of `node`; of a file, that of its namespace.
    fn name(&self, node: &Node) -> Vec<String> {
        let names = self.upward(node).filter(|node| node.parent.is_some());
        let mut names: Vec<String> = names.map(|node| node.name.clone()).collect();
        names.extend(self.names[node.file as usize].namespace.clone());
        names.reverse();
        names
    }

    /// The import right in `node` that gives `name`.
    fn gives(&self, node: u32, name: &str) -> Option<&Binding> {
        self.given(node, name).into_iter().find(|one| matches!(one.gives, Gives::Name(_)))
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
