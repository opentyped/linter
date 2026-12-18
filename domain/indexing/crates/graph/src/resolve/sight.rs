//! What is declared by its qualified name, as far as it can be seen from where a name is written.

use lang::{DeclarationId, definition::scope::Nesting};

use super::{Qualified, Resolution, Resolver, Role, Site, Want};
use crate::{
    Declaration,
    symbol::{Namespace, QualifiedMap},
};

/// What the code where a name is written sees of the project, by qualified name.
#[derive(Clone, Copy)]
pub(crate) struct Sight<'r, 'a> {
    pub(crate) resolver: &'r Resolver<'a>,
    pub(crate) site: Site<'a>,
}

impl Sight<'_, '_> {
    /// Whether it sees what is in the file `file`.
    fn sees(self, file: u32) -> bool {
        self.resolver.borders.sees(self.site.files.file_of(self.site.from), file)
    }

    /// Every declaration it sees that `name` is the qualified name of, and that can be what is
    /// wanted as `want`.
    fn named(self, want: Want, name: &[String]) -> Vec<DeclarationId> {
        let (files, table, language) =
            (self.resolver.files, &self.resolver.table, self.site.language);
        let mut named = table.qualified.named(language, name);
        named.retain(|node| {
            let node = files.declaration(*node);
            self.sees(node.file) && want.fits(node, &table.arity, language)
        });
        named
    }

    /// Whether `name` is a namespace some file it sees is in, or one around that.
    pub(crate) fn is_space(self, name: &[String]) -> bool {
        let space = self.resolver.table.namespaces.get(self.site.language, name);
        space.is_some_and(|it| it.own.iter().chain(&it.inside).any(|file| self.sees(*file)))
    }

    /// Whether `name` is a namespace it sees, or something declared that it sees and that has
    /// what `want` asks for inside it.
    pub(crate) fn has(self, want: Want, name: &[String]) -> bool {
        self.is_space(name) || !self.named(want.around(), name).is_empty()
    }

    /// The files it sees that declare what is called `name` and wanted as `want`, or are in the
    /// namespace: those in any inside it, when none is right in it.
    pub(crate) fn files(self, want: Want, name: &[String]) -> Vec<u32> {
        let visible = |files: &[u32]| -> Vec<u32> {
            files.iter().copied().filter(|file| self.sees(*file)).collect()
        };
        let space = self.resolver.table.namespaces.get(self.site.language, name);
        let mut files = space.map_or_else(Vec::new, |Namespace { own, inside }| {
            let own = visible(own);
            if own.is_empty() { visible(inside) } else { own }
        });
        let named = self.named(want, name);
        files.extend(named.into_iter().map(|node| self.resolver.files.file_of(node)));
        files.sort_unstable();
        files.dedup();
        files
    }
}

/// What `parts`, wanted as `want`, is where `sight` is, when `around`, in the same file, declares
/// the first of them: that, or something of it that is not known.
pub(crate) fn right_inside(
    sight: Sight,
    want: Want,
    around: &Declaration,
    parts: &[String],
) -> Option<Qualified> {
    let (files, of) = (sight.resolver.files, sight.resolver.table.partial.of(&around.id));
    let is = |node: &&DeclarationId| match around.syntax.parent {
        None => files.file_of(**node) == around.file,
        Some(_) => files.upward(**node).any(|it| of.contains(&it.id)),
    };
    longest(sight, want, &QualifiedMap::name(files, around.id), parts, |_, nodes| {
        Some(nodes.iter().filter(is).copied().collect())
    })
}

/// The same as [`one`], or that it is not known.
pub(crate) fn resolution(sight: Sight, want: Want, base: &[String], parts: &[String]) -> Qualified {
    one(sight, want, base, parts).unwrap_or_else(|| Qualified::named([base, parts].concat()))
}

/// What `parts`, wanted as `want`, is in `base` where `sight` is, whichever file that is in. Of
/// what is declared several times, only its name is certain; and so is it of what is in a
/// namespace that does not declare it.
pub(crate) fn one(
    sight: Sight,
    want: Want,
    base: &[String],
    parts: &[String],
) -> Option<Qualified> {
    let (files, partial) = (sight.resolver.files, &sight.resolver.table.partial);
    longest(sight, want, base, parts, |name, nodes| {
        let is_one = Resolution::declared(files, partial, nodes).declaration().is_some();
        (is_one || nodes.is_empty() && !sight.is_space(name)).then(|| nodes.to_vec())
    })
}

/// What `parts`, wanted as `want`, is in `space` where `sight` is, when that has the first of
/// them: more than one file may, and then only its name is certain.
pub(crate) fn right_in(
    sight: Sight,
    want: Want,
    space: &[String],
    parts: &[String],
) -> Option<Qualified> {
    let first = [space, &parts[..1]].concat();
    let has = match parts.len() {
        // Only the last of them is what is meant.
        1 => sight.is_space(&first) || !sight.named(want, &first).is_empty(),
        _ => sight.has(want, &first),
    };
    has.then(|| resolution(sight, want, space, parts))
}

/// What the longest start of `parts` in `base`, wanted as `want` where `sight` is, is, of the
/// declarations `of` leaves of those with that name; where it leaves nothing to look for, nothing
/// shorter is meant either. What is left over is a member of it: its code may not declare it, when
/// a macro or what it extends does.
fn longest(
    sight: Sight,
    want: Want,
    base: &[String],
    parts: &[String],
    of: impl Fn(&[String], &[DeclarationId]) -> Option<Vec<DeclarationId>>,
) -> Option<Qualified> {
    let (files, partial) = (sight.resolver.files, &sight.resolver.table.partial);
    // Where modules are in no other, a longer name is another module: only a last member
    // may be left.
    let flat = sight.site.language.definition.modules.scope.nesting == Nesting::Nothing;
    let value = want.role == Role::Value;
    let least = if flat { parts.len() - usize::from(value && parts.len() > 1) } else { 1 };
    (least..=parts.len()).rev().find_map(|used| {
        let name = [base, &parts[..used]].concat();
        let left = used < parts.len();
        let named = sight.named(if left { want.around() } else { want }, &name);
        let Some(nodes) = of(&name, &named) else {
            let found = Qualified::named([base, parts].concat());
            // One of these it is; but what a namespace does not declare here may be another's.
            let lead = Resolution::among(files, partial, &named);
            return Some(if sight.is_space(&name) {
                found
            } else {
                Qualified { resolution: lead, ..found }
            });
        };
        let one = || Resolution::declared(files, partial, &nodes).declaration();
        if !left && !nodes.is_empty() && one().is_none() {
            return Some(Qualified::named(name));
        }
        let node = want.pick(files, &nodes, left)?;
        let found = Qualified::named([base, parts].concat());
        let known = !left || want.role != Role::Type;
        let lead = Resolution::declared(files, partial, &[node]);
        Some(if known { Qualified { resolution: lead, ..found } } else { found })
    })
}
