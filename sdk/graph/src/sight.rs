//! What is declared by its whole name, as far as the code of one file sees it.

use lang::Language;

use crate::{
    borders::Borders,
    declared::{Declared, Spaced},
    scopes::{Scopes, Site},
};

/// The project from where a name is written.
pub(crate) struct Sight<'i, 'a> {
    scopes: &'i Scopes<'a>,
    borders: &'i Borders,
    file: u32,
    language: &'i Language,
}

impl<'i, 'a> Sight<'i, 'a> {
    pub(crate) fn new(scopes: &'i Scopes<'a>, borders: &'i Borders, site: Site<'i>) -> Self {
        Self { scopes, borders, file: scopes.file(site.node), language: site.language }
    }

    const fn declared(&self) -> &Declared<'a> {
        &self.scopes.declared
    }

    fn sees(&self, file: u32) -> bool {
        self.borders.sees(self.file, file)
    }

    /// Every node that `name` is the whole name of.
    pub(crate) fn named(&self, name: &[String]) -> Vec<u32> {
        let mut named = self.declared().named(self.language, name);
        named.retain(|node| self.sees(self.scopes.file(*node)));
        named
    }

    /// Whether `name` is a namespace some file is in, or one around that.
    pub(crate) fn is_space(&self, name: &[String]) -> bool {
        let space = self.declared().space(self.language, name);
        space.is_some_and(|it| it.own.iter().chain(&it.inside).any(|file| self.sees(*file)))
    }

    /// Whether `name` is a namespace, or something declared.
    pub(crate) fn has(&self, name: &[String]) -> bool {
        self.is_space(name) || !self.named(name).is_empty()
    }

    /// The files right in the namespace `name`; those in any inside it, when none are.
    pub(crate) fn spaced(&self, name: &[String]) -> Vec<u32> {
        let space = self.declared().space(self.language, name);
        let Some(Spaced { own, inside }) = space else { return Vec::new() };
        let visible = |files: &[u32]| -> Vec<u32> {
            files.iter().copied().filter(|file| self.sees(*file)).collect()
        };
        let own = visible(own);
        if own.is_empty() { visible(inside) } else { own }
    }
}
