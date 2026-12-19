//! The lookup by qualified name, where no file is a module: what the code where a name is
//! written sees by its whole name, and what a name matches of that.

use lang::{DeclarationId, definition::scope::Nesting};

use super::{Environment, Resolution, Role, Site, Want};
use crate::{
    Declaration, FileId,
    symbol::{Namespace, PartialMap, QualifiedMap},
    unit::Units,
};

/// What a lookup by qualified name finds: the name in full, in its parts, and where it leads.
#[derive(Clone)]
pub(crate) struct Match {
    /// What it is called in full, in its parts.
    pub(crate) path: Vec<String>,
    pub(crate) resolution: Resolution,
}

impl Match {
    /// What `nodes` of `units` are, all of one name, and that in full; types in parts are as
    /// `partial` has them.
    pub(crate) fn found(units: Units, partial: &PartialMap, nodes: &[DeclarationId]) -> Self {
        let path = nodes.first().map(|node| QualifiedMap::name(units, *node)).unwrap_or_default();
        Self { path, resolution: Resolution::declared(units, partial, nodes) }
    }

    /// What is called `path`, and nothing else is known of.
    pub(crate) const fn named(path: Vec<String>) -> Self {
        Self { path, resolution: Resolution::UNKNOWN }
    }

    /// Something inside it, by the parts `rest`.
    pub(crate) fn inside(mut self, rest: &[String]) -> Self {
        self.path.extend_from_slice(rest);
        self
    }
}

/// What the code where a name is written sees of the project, by qualified name.
#[derive(Clone, Copy)]
pub(crate) struct View<'r, 'a> {
    pub(crate) env: &'r Environment<'a>,
    pub(crate) site: Site<'a>,
}

impl View<'_, '_> {
    /// Whether it sees what is in the file `file`.
    fn sees(self, file: FileId) -> bool {
        self.env.borders.sees(self.site.units.file_of(self.site.from), file)
    }

    /// Every declaration it sees that `name` is the qualified name of, and that can be what is
    /// wanted as `want`.
    fn named(self, want: Want, name: &[String]) -> Vec<DeclarationId> {
        let (units, table, language) = (self.env.units, &self.env.table, self.site.language);
        let mut named = table.qualified.named(language, name);
        named.retain(|node| {
            let node = units.declaration(*node);
            self.sees(node.file) && want.fits(node, &table.arity, language)
        });
        named
    }

    /// Whether `name` is a namespace some file it sees is in, or one around that.
    pub(crate) fn is_space(self, name: &[String]) -> bool {
        let space = self.env.table.namespaces.get(self.site.language, name);
        space.is_some_and(|it| it.own.iter().chain(&it.inside).any(|file| self.sees(*file)))
    }

    /// Whether `name` is a namespace it sees, or something declared that it sees and that has
    /// what `want` asks for inside it.
    pub(crate) fn has(self, want: Want, name: &[String]) -> bool {
        self.is_space(name) || !self.named(want.around(), name).is_empty()
    }

    /// The files it sees that declare what is called `name` and wanted as `want`, or are in the
    /// namespace: those in any inside it, when none is right in it.
    pub(crate) fn files(self, want: Want, name: &[String]) -> Vec<FileId> {
        let visible = |files: &[FileId]| -> Vec<FileId> {
            files.iter().copied().filter(|file| self.sees(*file)).collect()
        };
        let space = self.env.table.namespaces.get(self.site.language, name);
        let mut files = space.map_or_else(Vec::new, |Namespace { own, inside }| {
            let own = visible(own);
            if own.is_empty() { visible(inside) } else { own }
        });
        let named = self.named(want, name);
        files.extend(named.into_iter().map(|node| self.env.units.file_of(node)));
        files.sort_unstable();
        files.dedup();
        files
    }

    /// What `parts`, wanted as `want`, is, when `around`, in the same file, declares
    /// the first of them: that, or something of it that is not known.
    pub(crate) fn right_inside(
        self,
        want: Want,
        around: &Declaration,
        parts: &[String],
    ) -> Option<Match> {
        let (units, of) = (self.env.units, self.env.table.partial.of(&around.id));
        let is = |node: &&DeclarationId| match around.syntax.parent {
            None => units.file_of(**node) == around.file,
            Some(_) => units.upward(**node).any(|it| of.contains(&it.id)),
        };
        self.longest(want, &QualifiedMap::name(units, around.id), parts, |_, nodes| {
            Some(nodes.iter().filter(is).copied().collect())
        })
    }

    /// The same as [`Self::one`], or that it is not known.
    pub(crate) fn resolution(self, want: Want, base: &[String], parts: &[String]) -> Match {
        self.one(want, base, parts).unwrap_or_else(|| Match::named([base, parts].concat()))
    }

    /// What `parts`, wanted as `want`, is in `base`, whichever file that is in. Of
    /// what is declared several times, only its name is certain; and so is it of what is in a
    /// namespace that does not declare it.
    pub(crate) fn one(self, want: Want, base: &[String], parts: &[String]) -> Option<Match> {
        let (units, partial) = (self.env.units, &self.env.table.partial);
        self.longest(want, base, parts, |name, nodes| {
            let is_one = Resolution::declared(units, partial, nodes).declaration().is_some();
            (is_one || nodes.is_empty() && !self.is_space(name)).then(|| nodes.to_vec())
        })
    }

    /// What `parts`, wanted as `want`, is in `space`, when that has the first of
    /// them: more than one file may, and then only its name is certain.
    pub(crate) fn right_in(self, want: Want, space: &[String], parts: &[String]) -> Option<Match> {
        let first = [space, &parts[..1]].concat();
        let has = match parts.len() {
            // Only the last of them is what is meant.
            1 => self.is_space(&first) || !self.named(want, &first).is_empty(),
            _ => self.has(want, &first),
        };
        has.then(|| self.resolution(want, space, parts))
    }

    /// What the longest start of `parts` in `base`, wanted as `want`, is, of the
    /// declarations `of` leaves of those with that name; where it leaves nothing to look for, nothing
    /// shorter is meant either. What is left over is a member of it: its code may not declare it, when
    /// a macro or what it extends does.
    fn longest(
        self,
        want: Want,
        base: &[String],
        parts: &[String],
        of: impl Fn(&[String], &[DeclarationId]) -> Option<Vec<DeclarationId>>,
    ) -> Option<Match> {
        let (units, partial) = (self.env.units, &self.env.table.partial);
        // Where modules are in no other, a longer name is another module: only a last member
        // may be left.
        let flat = self.site.language.definition.modules.scope.nesting == Nesting::Nothing;
        let value = want.role == Role::Value;
        let least = if flat { parts.len() - usize::from(value && parts.len() > 1) } else { 1 };
        (least..=parts.len()).rev().find_map(|used| {
            let name = [base, &parts[..used]].concat();
            let left = used < parts.len();
            let named = self.named(if left { want.around() } else { want }, &name);
            let Some(nodes) = of(&name, &named) else {
                let found = Match::named([base, parts].concat());
                // One of these it is; but what a namespace does not declare here may be another's.
                let lead = Resolution::among(units, partial, &named);
                return Some(if self.is_space(&name) {
                    found
                } else {
                    Match { resolution: lead, ..found }
                });
            };
            let one = || Resolution::declared(units, partial, &nodes).declaration();
            if !left && !nodes.is_empty() && one().is_none() {
                return Some(Match::named(name));
            }
            let node = want.pick(units, &nodes, left)?;
            let found = Match::named([base, parts].concat());
            let known = !left || want.role != Role::Type;
            let lead = Resolution::declared(units, partial, &[node]);
            Some(if known { Match { resolution: lead, ..found } } else { found })
        })
    }
}
