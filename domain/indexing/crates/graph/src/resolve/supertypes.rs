//! What a type has from those it extends.

use std::collections::HashSet;

use lang::{Inherited, Kind, Path};

use crate::{
    resolve::Resolution,
    resolve::Role,
    resolve::Site,
    symbol::{Declaration, Table},
};

/// What the types around a name extend, up to the last that is here.
pub(crate) struct Supertypes<'i, 'a> {
    pub(crate) table: &'i Table<'a>,
    /// Where the name is written.
    pub(crate) site: Site<'i>,
    /// What a path is at a site.
    pub(crate) look: &'i dyn Fn(Site, &Path) -> Option<u32>,
}

impl Supertypes<'_, '_> {
    /// What `name` is of what the types around `node` inherit, the innermost first. It is not known
    /// when something they extend is not here, and may have it.
    pub(crate) fn above(&self, node: u32, name: &str) -> Option<Resolution> {
        let around = Declaration::of(self.table, node).upward().map(|one| one.node);
        for of in around.filter(|node| node.kind.is_type()) {
            let found = self.inherits(of.id, name, &mut HashSet::new());
            if found.is_some() {
                return found;
            }
        }
        None
    }

    /// What `name` is of what the type `of` inherits.
    pub(crate) fn inherits(
        &self,
        of: u32,
        name: &str,
        seen: &mut HashSet<u32>,
    ) -> Option<Resolution> {
        if !seen.insert(of) {
            return None;
        }
        surest(self.table.partial.of(&of).iter().map(|part| self.extended(*part, name, seen)))
    }

    /// The same, of what the part of it at `of` says it extends.
    fn extended(&self, of: u32, name: &str, seen: &mut HashSet<u32>) -> Option<Resolution> {
        let node = &self.table.files.nodes[of as usize];
        let file = &self.table.files.all[node.file as usize];
        let (Some(language), Some(parent)) = (&file.language, node.parent) else {
            return None;
        };
        let inherited = language.imports().scope.inherited;
        let extends = inherited.of(node.kind, &node.signature.implements).iter();
        surest(extends.map(|above| {
            let above = above.split('(').next().unwrap_or_default();
            let arity = language.imports().arity(above);
            let above = language.imports().plain(above);
            let (text, rooted) = language.imports().unrooted(above.trim());
            let path = Path { text: text.to_owned(), member: None, rooted };
            // What it extends is said outside it.
            let site = Site {
                role: Role::Type,
                arity,
                ..Site::new(Declaration::of(self.table, parent), language)
            };
            let above = (self.look)(site, &path);
            let above =
                above.filter(|above| self.table.files.nodes[*above as usize].kind.is_type());
            let Some(above) = above else {
                return Some(Resolution::named(Vec::new()));
            };
            let is = |id: u32| self.table.files.nodes[id as usize].kind;
            if inherited == Inherited::First
                && node.kind == Kind::Class
                && is(above) == Kind::Interface
            {
                return None;
            }
            let fits = |own: &u32| self.site.fits(Declaration::of(self.table, *own));
            let parts = self.table.partial.of(&above).iter();
            let own = parts.flat_map(|part| self.table.members.has(*part, name)).copied();
            let own: Vec<u32> = own.filter(fits).collect();
            if !own.is_empty() {
                return Some(Resolution::found(self.table, &own));
            }
            self.inherits(above, name, seen)
        }))
    }
}

/// The first of `all` that is certain, or else that it is not known, when one says so.
fn surest(all: impl Iterator<Item = Option<Resolution>>) -> Option<Resolution> {
    let mut unknown = None;
    for found in all.flatten() {
        if !found.lead.is_unknown() {
            return Some(found);
        }
        unknown = Some(found);
    }
    unknown
}
