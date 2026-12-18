//! What is declared by its whole name, as far as it can be seen from where a name is written.

use lang::{Around, Space};

use crate::{
    borders::Borders,
    declarations::{Declarations, Namespace},
    scope::{Scope, Site, Wanted},
    whole::Whole,
};

/// The project from where a name is written.
pub(crate) struct Sight<'i> {
    borders: &'i Borders,
    site: Site<'i>,
}

impl<'i> Sight<'i> {
    pub(crate) const fn new(borders: &'i Borders, site: Site<'i>) -> Self {
        Self { borders, site }
    }

    const fn declarations(&self) -> &Declarations<'i> {
        &self.site.scope.code.declarations
    }

    fn sees(&self, file: u32) -> bool {
        self.borders.sees(self.site.scope.node.file, file)
    }

    /// Every node that `name` is the whole name of, and that can be what `site` names.
    fn named(&self, site: Site, name: &[String]) -> Vec<u32> {
        let mut named = self.declarations().wholes.named(site.language, name);
        named.retain(|node| {
            let scope = Scope::of(site.scope.code, *node);
            self.sees(scope.node.file) && site.fits(scope)
        });
        named
    }

    /// Whether `name` is a namespace some file is in, or one around that.
    pub(crate) fn is_space(&self, name: &[String]) -> bool {
        let space = self.declarations().namespaces.get(self.site.language, name);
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
        let space = self.declarations().namespaces.get(self.site.language, name);
        let mut files = space.map_or_else(Vec::new, |Namespace { own, inside }| {
            let own = visible(own);
            if own.is_empty() { visible(inside) } else { own }
        });
        let named = self.named(self.site, name);
        files.extend(named.into_iter().map(|node| self.site.scope.code.file(node)));
        files.sort_unstable();
        files.dedup();
        files
    }

    /// What `parts` is when `around`, in the same file, declares the first of them: that, or
    /// something of it that is not known.
    pub(crate) fn right_inside(&self, around: Scope, parts: &[String]) -> Option<Whole> {
        let of = around.code.parts.of(&around.node.id);
        let is = |node: &&u32| {
            let inner = Scope::of(around.code, **node);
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
    pub(crate) fn whole(&self, base: &[String], parts: &[String]) -> Whole {
        self.one(base, parts).unwrap_or_else(|| Whole::named([base, parts].concat()))
    }

    /// What `parts` is in `base`, whichever file that is in. Of what is declared several times, only its name is
    /// certain; and so is it of what is in a namespace that does not declare it.
    pub(crate) fn one(&self, base: &[String], parts: &[String]) -> Option<Whole> {
        let code = self.site.scope.code;
        self.longest(base, parts, |name, nodes| {
            let is_one = code.parts.found(code.graph, nodes).to.is_some();
            (is_one || nodes.is_empty() && !self.is_space(name)).then(|| nodes.to_vec())
        })
    }

    /// What `parts` is in `space`, when that has the first of them: more than one file may, and then
    /// only its name is certain.
    pub(crate) fn right_in(&self, space: &[String], parts: &[String]) -> Option<Whole> {
        let first = [space, &parts[..1]].concat();
        let has = match parts.len() {
            // Only the last of them is what is meant.
            1 => self.is_space(&first) || !self.named(self.site, &first).is_empty(),
            _ => self.has(&first),
        };
        has.then(|| self.whole(space, parts))
    }

    /// What the longest start of `parts` in `base` is, of the nodes `of` leaves of those with that name; where it
    /// leaves nothing to look for, nothing shorter is meant either. What is left
    /// over is a member of it: its code may not declare it, when a macro or what it extends does.
    fn longest(
        &self,
        base: &[String],
        parts: &[String],
        of: impl Fn(&[String], &[u32]) -> Option<Vec<u32>>,
    ) -> Option<Whole> {
        let site = self.site;
        // Where modules are in no other, a longer name is another module: only a last member
        // may be left.
        let flat = site.language.imports().scope.around == Around::Nothing;
        let value = site.wanted == Wanted::Name(Space::Value);
        let least = if flat { parts.len() - usize::from(value && parts.len() > 1) } else { 1 };
        (least..=parts.len()).rev().find_map(|used| {
            let name = [base, &parts[..used]].concat();
            let left = used < parts.len();
            let named = self.named(if left { site.around() } else { site }, &name);
            let Some(nodes) = of(&name, &named) else {
                let found = Whole::named([base, parts].concat());
                // One of these it is; but what a namespace does not declare here may be another's.
                let Whole { target, .. } =
                    site.scope.code.parts.found(site.scope.code.graph, &named);
                return Some(if self.is_space(&name) { found } else { Whole { target, ..found } });
            };
            let one = || site.scope.code.parts.found(site.scope.code.graph, &nodes).to;
            if !left && !nodes.is_empty() && one().is_none() {
                return Some(Whole::named(name));
            }
            let node = site.pick(&nodes, left)?;
            let found = Whole::named([base, parts].concat());
            let known = !left || site.wanted != Wanted::Name(Space::Type);
            let Whole { target, to, .. } =
                site.scope.code.parts.found(site.scope.code.graph, &[node]);
            Some(if known { Whole { target, to, ..found } } else { found })
        })
    }
}
