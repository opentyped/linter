//! What a type has from those it extends.

use std::collections::HashSet;

use lang::{Inherited, Kind, Path, Space};

use crate::scopes::{Scopes, Site};

/// What a name is among what a type inherits.
pub(crate) enum Above {
    /// These: all of one name, as methods are that take other things.
    Is(Vec<u32>),
    /// Something it extends is not here, and may have it.
    Unknown,
    Nothing,
}

/// What types inherit.
pub(crate) struct Heirs<'i, 'a> {
    pub(crate) scopes: &'i Scopes<'a>,
    /// Where the name is written.
    pub(crate) site: Site<'i>,
    /// What a path is at a site.
    pub(crate) look: &'i dyn Fn(Site, &Path) -> Option<u32>,
}

impl Heirs<'_, '_> {
    /// What `name` is of what the types around `node` inherit, the innermost first.
    pub(crate) fn above(&self, node: u32, name: &str) -> Above {
        let around = self.scopes.upward(&self.scopes.graph.nodes[node as usize]);
        for of in around.filter(|node| node.kind.is_type()) {
            match self.inherits(of.id, name, &mut HashSet::new()) {
                Above::Nothing => {}
                found => return found,
            }
        }
        Above::Nothing
    }

    /// What `name` is of what the type `of` inherits.
    pub(crate) fn inherits(&self, of: u32, name: &str, seen: &mut HashSet<u32>) -> Above {
        if !seen.insert(of) {
            return Above::Nothing;
        }
        let mut unknown = false;
        for part in self.scopes.symbols.parts(&of) {
            match self.extended(*part, name, seen) {
                Above::Nothing => {}
                Above::Unknown => unknown = true,
                found @ Above::Is(_) => return found,
            }
        }
        if unknown { Above::Unknown } else { Above::Nothing }
    }

    /// The same, of what the part of it at `of` says it extends.
    fn extended(&self, of: u32, name: &str, seen: &mut HashSet<u32>) -> Above {
        let node = &self.scopes.graph.nodes[of as usize];
        let file = &self.scopes.graph.files[node.file as usize];
        let (Some(language), Some(parent)) = (&file.language, node.parent) else {
            return Above::Nothing;
        };
        let mut unknown = false;
        let inherited = language.imports().scope.inherited;
        for above in inherited.of(node.kind, &node.signature.implements) {
            let above = above.split('(').next().unwrap_or_default();
            let arity = language.imports().arity(above);
            let above = language.imports().plain(above);
            let (text, rooted) = language.imports().unrooted(above.trim());
            let path = Path { text: text.to_owned(), member: None, rooted };
            // What it extends is said outside it.
            let site =
                Site { space: Some(Space::Type), arity, ..Site::new(file, language, parent) };
            let above = (self.look)(site, &path);
            let above =
                above.filter(|above| self.scopes.graph.nodes[*above as usize].kind.is_type());
            let Some(above) = above else {
                unknown = true;
                continue;
            };
            let is = |id: u32| self.scopes.graph.nodes[id as usize].kind;
            if inherited == Inherited::First
                && node.kind == Kind::Class
                && is(above) == Kind::Interface
            {
                continue;
            }
            let fits = |own: &u32| self.site.fits(is(*own));
            let parts = self.scopes.symbols.parts(&above).iter();
            let own = parts.filter_map(|part| self.scopes.declared.has(*part, name));
            let own: Vec<u32> = own.filter(fits).collect();
            if !own.is_empty() {
                return Above::Is(own);
            }
            match self.inherits(above, name, seen) {
                Above::Nothing => {}
                Above::Unknown => unknown = true,
                found @ Above::Is(_) => return found,
            }
        }
        if unknown { Above::Unknown } else { Above::Nothing }
    }
}
