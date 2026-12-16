//! What is declared by its whole name, as far as the code of one file sees it.

use lang::Kind;

use crate::{
    borders::Borders,
    declared::{Declared, Spaced},
    scopes::{Scopes, Site},
};

/// The project from where a name is written.
pub(crate) struct Sight<'i, 'a> {
    scopes: &'i Scopes<'a>,
    borders: &'i Borders,
    site: Site<'i>,
}

impl<'i, 'a> Sight<'i, 'a> {
    pub(crate) const fn new(scopes: &'i Scopes<'a>, borders: &'i Borders, site: Site<'i>) -> Self {
        Self { scopes, borders, site }
    }

    const fn declared(&self) -> &Declared<'a> {
        &self.scopes.declared
    }

    fn sees(&self, file: u32) -> bool {
        self.borders.sees(self.scopes.file(self.site.node), file)
    }

    /// Every node that `name` is the whole name of.
    pub(crate) fn named(&self, name: &[String]) -> Vec<u32> {
        let mut named = self.declared().named(self.site.language, name);
        named.retain(|node| self.sees(self.scopes.file(*node)));
        named
    }

    /// Those of them that can be what is named at the site.
    pub(crate) fn fitting(&self, name: &[String]) -> Vec<u32> {
        let mut named = self.named(name);
        named.retain(|node| self.site.fits(self.scopes.graph.nodes[*node as usize].kind));
        self.counted(named, self.site.arity)
    }

    /// Those of them that what is named may be a member of.
    pub(crate) fn around(&self, name: &[String]) -> Vec<u32> {
        self.counted(self.named(name), self.site.arity.map(|_| 0))
    }

    /// Those of `nodes` that are no type of another number of others than `arity`.
    fn counted(&self, mut nodes: Vec<u32>, arity: Option<usize>) -> Vec<u32> {
        let (graph, symbols) = (self.scopes.graph, &self.scopes.symbols);
        let is_type = |kind: Kind| kind.is_type() || kind == Kind::TypeAlias;
        nodes.retain(|node| {
            let counts = arity.filter(|_| is_type(graph.nodes[*node as usize].kind));
            counts.is_none_or(|arity| symbols.arity(*node) == arity)
        });
        nodes
    }

    /// Whether `name` is a namespace some file is in, or one around that.
    pub(crate) fn is_space(&self, name: &[String]) -> bool {
        let space = self.declared().space(self.site.language, name);
        space.is_some_and(|it| it.own.iter().chain(&it.inside).any(|file| self.sees(*file)))
    }

    /// Whether `name` is a namespace, or something declared.
    pub(crate) fn has(&self, name: &[String]) -> bool {
        self.is_space(name) || !self.named(name).is_empty()
    }

    /// The files right in the namespace `name`; those in any inside it, when none are.
    pub(crate) fn spaced(&self, name: &[String]) -> Vec<u32> {
        let space = self.declared().space(self.site.language, name);
        let Some(Spaced { own, inside }) = space else { return Vec::new() };
        let visible = |files: &[u32]| -> Vec<u32> {
            files.iter().copied().filter(|file| self.sees(*file)).collect()
        };
        let own = visible(own);
        if own.is_empty() { visible(inside) } else { own }
    }
}
