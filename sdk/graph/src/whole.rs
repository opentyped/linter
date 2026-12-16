//! What is declared by its whole name, where no file is a module.

use lang::{Around, Kind, Node, Space};

use crate::{
    borders::Borders,
    scopes::{Scopes, Site},
    sight::Sight,
};

/// What a name is, when that is known, and its whole name, as far as it is.
pub(crate) type Led = (Option<u32>, Vec<String>);

/// Declarations by their whole names, as far as who asks sees them.
pub(crate) struct Whole<'i, 'a> {
    pub(crate) scopes: &'i Scopes<'a>,
    pub(crate) borders: &'i Borders,
}

impl<'a> Whole<'_, 'a> {
    /// What the code at `site` sees.
    pub(crate) fn sight<'s>(&'s self, site: Site<'s>) -> Sight<'s, 'a> {
        Sight::new(self.scopes, self.borders, site)
    }

    /// What `parts` is when `around`, in the same file, declares the first of them: that, or
    /// something of it that is not known.
    pub(crate) fn right_inside(&self, site: Site, around: &Node, parts: &[String]) -> Option<Led> {
        let base = self.name(around);
        let around_is = self.scopes.symbols.parts(&around.id);
        let is = |node: &&u32| {
            let mut outer = self.scopes.upward(&self.scopes.graph.nodes[**node as usize]);
            match around.parent {
                None => self.scopes.file(**node) == around.file,
                Some(_) => outer.any(|it| around_is.contains(&it.id)),
            }
        };
        self.longest(site, &base, parts, |nodes| nodes.iter().filter(is).copied().collect())
    }

    /// `nodes`, all of one name, and their whole name with `rest` inside them.
    pub(crate) fn led(&self, nodes: &[u32], rest: &[String]) -> Led {
        let name = nodes.first().map(|node| self.name(&self.scopes.graph.nodes[*node as usize]));
        (self.scopes.symbols.found(nodes).to, [name.unwrap_or_default().as_slice(), rest].concat())
    }

    /// The same as [`Self::one`], or that it is not known.
    pub(crate) fn whole(&self, site: Site, base: &[String], parts: &[String]) -> Led {
        self.one(site, base, parts).unwrap_or_else(|| (None, [base, parts].concat()))
    }

    /// What `parts` is in `base`, whichever file that is in; nothing when several have it.
    pub(crate) fn one(&self, site: Site, base: &[String], parts: &[String]) -> Option<Led> {
        self.longest(site, base, parts, |nodes| {
            if self.scopes.symbols.found(nodes).to.is_some() { nodes.to_vec() } else { Vec::new() }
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
        let sight = self.sight(site);
        (least..=parts.len()).rev().find_map(|used| {
            let name = [base, &parts[..used]].concat();
            let left = used < parts.len();
            let nodes = of(&if left { sight.around(&name) } else { sight.fitting(&name) });
            if !left && !nodes.is_empty() && self.scopes.symbols.found(&nodes).to.is_none() {
                return Some((None, name));
            }
            let node = self.pick(site, &nodes, left)?;
            let known = !left || site.space != Some(Space::Type);
            Some((Some(node).filter(|_| known), [base, parts].concat()))
        })
    }

    /// Which of `nodes`, of one name, is meant: a type, or the one thing that is called so and
    /// has members of its own.
    fn pick(&self, site: Site, nodes: &[u32], left: bool) -> Option<u32> {
        let node = |id: u32| &self.scopes.graph.nodes[id as usize];
        let types = |id: &&u32| node(**id).kind.is_type() || node(**id).kind == Kind::TypeAlias;
        // What is in a type is of each one of it: by a name, only what is in the other is meant.
        let alone = |id: &&u32| {
            let parent = node(**id).parent.map(node);
            parent.is_none_or(|parent| !parent.kind.is_type())
        };
        if site.space == Some(Space::Type) && !left {
            return nodes.first().copied();
        }
        let mut others = nodes.iter().filter(|id| !types(id));
        let found = others.clone().find(alone).or_else(|| others.next());
        found.or_else(|| nodes.first()).copied()
    }

    /// The whole name of what is around `site`.
    pub(crate) fn here(&self, site: Site) -> Vec<String> {
        let mut around = self.scopes.outward(site);
        let module = |node: &&Node| matches!(node.kind, Kind::Module | Kind::Interface);
        around.find(module).map(|node| self.name(node)).unwrap_or_default()
    }

    /// The whole name of `node`; of a file, that of its namespace.
    fn name(&self, node: &Node) -> Vec<String> {
        let names = self.scopes.upward(node).filter(|node| node.parent.is_some());
        let mut names: Vec<String> = names.map(|node| node.name.clone()).collect();
        names.extend(self.scopes.names[node.file as usize].namespace.clone());
        names.reverse();
        names
    }

    /// What `parts` is in `space`, when that has the first of them: more than one file may, and then
    /// only its name is certain.
    pub(crate) fn right_in(&self, site: Site, space: &[String], parts: &[String]) -> Option<Led> {
        let first = [space, &parts[..1]].concat();
        let sight = self.sight(site);
        let has = match parts.len() {
            // Only the last of them is what is meant.
            1 => sight.is_space(&first) || !sight.fitting(&first).is_empty(),
            _ => sight.has(&first),
        };
        let name = || [space, parts].concat();
        has.then(|| self.one(site, space, parts).unwrap_or_else(|| (None, name())))
    }

    /// The whole name of the namespace `site` is in.
    pub(crate) fn space_of(&self, site: Site) -> Vec<String> {
        let separator = &site.language.imports().separator;
        let here = self.here(site).join(separator);
        let spaces = &self.scopes.names[self.scopes.file(site.node) as usize].namespace;
        let here = if here.is_empty() { spaces.clone().unwrap_or_default() } else { here };
        here.split(separator.as_str()).filter(|part| !part.is_empty()).map(str::to_owned).collect()
    }

    /// The files that are in the namespace `name`, or declare what is called so.
    pub(crate) fn files_of(&self, site: Site, name: &[String]) -> Vec<u32> {
        let sight = self.sight(site);
        let mut files: Vec<u32> =
            sight.fitting(name).iter().map(|node| self.scopes.file(*node)).collect();
        files.extend(sight.spaced(name));
        files.sort_unstable();
        files.dedup();
        files
    }
}
