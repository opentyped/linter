//! What is declared by its qualified name, as far as it can be seen from where a name is written.

use lang::Around;

use crate::{
    package::Packages,
    resolve::Role,
    resolve::Site,
    resolve::{Lead, Resolution},
    symbol::{Declaration, Namespace, Table},
};

/// The project from where a name is written.
pub(crate) struct Visibility<'i> {
    packages: &'i Packages<'i>,
    site: Site<'i>,
}

impl<'i> Visibility<'i> {
    pub(crate) const fn new(packages: &'i Packages<'i>, site: Site<'i>) -> Self {
        Self { packages, site }
    }

    const fn table(&self) -> &Table<'i> {
        self.site.from.table
    }

    fn sees(&self, file: u32) -> bool {
        self.packages.sees(self.site.from.node.file, file)
    }

    /// Every node that `name` is the qualified name of, and that can be what `site` names.
    fn named(&self, site: Site, name: &[String]) -> Vec<u32> {
        let mut named = self.table().qualified.named(site.language, name);
        named.retain(|node| {
            let scope = Declaration::of(site.from.table, *node);
            self.sees(scope.node.file) && site.fits(scope)
        });
        named
    }

    /// Whether `name` is a namespace some file is in, or one around that.
    pub(crate) fn is_space(&self, name: &[String]) -> bool {
        let space = self.table().namespaces.get(self.site.language, name);
        space.is_some_and(|it| it.own.iter().chain(&it.inside).any(|file| self.sees(*file)))
    }

    /// Whether `name` is a namespace, or something declared.
    pub(crate) fn has(&self, name: &[String]) -> bool {
        self.is_space(name) || !self.named(self.site.around(), name).is_empty()
    }

    /// The files that declare what is called `name`, or are in the namespace: those in any inside
    /// it, when none is right in it.
    pub(crate) fn files(&self, name: &[String]) -> Vec<u32> {
        let visible = |files: &[u32]| -> Vec<u32> {
            files.iter().copied().filter(|file| self.sees(*file)).collect()
        };
        let space = self.table().namespaces.get(self.site.language, name);
        let mut files = space.map_or_else(Vec::new, |Namespace { own, inside }| {
            let own = visible(own);
            if own.is_empty() { visible(inside) } else { own }
        });
        let named = self.named(self.site, name);
        files.extend(named.into_iter().map(|node| self.site.from.table.file(node)));
        files.sort_unstable();
        files.dedup();
        files
    }

    /// What `parts` is when `around`, in the same file, declares the first of them: that, or
    /// something of it that is not known.
    pub(crate) fn right_inside(&self, around: Declaration, parts: &[String]) -> Option<Resolution> {
        let of = around.table.partial.of(&around.node.id);
        let is = |node: &&u32| {
            let inner = Declaration::of(around.table, **node);
            match around.node.parent {
                None => inner.node.file == around.node.file,
                Some(_) => inner.upward().any(|it| of.contains(&it.node.id)),
            }
        };
        self.longest(&around.name(), parts, |_, nodes| {
            Some(nodes.iter().filter(is).copied().collect())
        })
    }

    /// The same as [`Self::one`], or that it is not known.
    pub(crate) fn resolution(&self, base: &[String], parts: &[String]) -> Resolution {
        self.one(base, parts).unwrap_or_else(|| Resolution::named([base, parts].concat()))
    }

    /// What `parts` is in `base`, whichever file that is in. Of what is declared several times, only its name is
    /// certain; and so is it of what is in a namespace that does not declare it.
    pub(crate) fn one(&self, base: &[String], parts: &[String]) -> Option<Resolution> {
        let table = self.site.from.table;
        self.longest(base, parts, |name, nodes| {
            let is_one = Lead::declared(table, nodes).declaration().is_some();
            (is_one || nodes.is_empty() && !self.is_space(name)).then(|| nodes.to_vec())
        })
    }

    /// What `parts` is in `space`, when that has the first of them: more than one file may, and then
    /// only its name is certain.
    pub(crate) fn right_in(&self, space: &[String], parts: &[String]) -> Option<Resolution> {
        let first = [space, &parts[..1]].concat();
        let has = match parts.len() {
            // Only the last of them is what is meant.
            1 => self.is_space(&first) || !self.named(self.site, &first).is_empty(),
            _ => self.has(&first),
        };
        has.then(|| self.resolution(space, parts))
    }

    /// What the longest start of `parts` in `base` is, of the nodes `of` leaves of those with that name; where it
    /// leaves nothing to look for, nothing shorter is meant either. What is left
    /// over is a member of it: its code may not declare it, when a macro or what it extends does.
    fn longest(
        &self,
        base: &[String],
        parts: &[String],
        of: impl Fn(&[String], &[u32]) -> Option<Vec<u32>>,
    ) -> Option<Resolution> {
        let site = self.site;
        // Where modules are in no other, a longer name is another module: only a last member
        // may be left.
        let flat = site.language.imports().scope.around == Around::Nothing;
        let value = site.role == Role::Value;
        let least = if flat { parts.len() - usize::from(value && parts.len() > 1) } else { 1 };
        (least..=parts.len()).rev().find_map(|used| {
            let name = [base, &parts[..used]].concat();
            let left = used < parts.len();
            let named = self.named(if left { site.around() } else { site }, &name);
            let Some(nodes) = of(&name, &named) else {
                let found = Resolution::named([base, parts].concat());
                // One of these it is; but what a namespace does not declare here may be another's.
                let lead = Lead::among(site.from.table, &named);
                return Some(if self.is_space(&name) {
                    found
                } else {
                    Resolution { lead, ..found }
                });
            };
            let one = || Lead::declared(site.from.table, &nodes).declaration();
            if !left && !nodes.is_empty() && one().is_none() {
                return Some(Resolution::named(name));
            }
            let node = site.pick(&nodes, left)?;
            let found = Resolution::named([base, parts].concat());
            let known = !left || site.role != Role::Type;
            let lead = Lead::declared(site.from.table, &[node]);
            Some(if known { Resolution { lead, ..found } } else { found })
        })
    }
}
