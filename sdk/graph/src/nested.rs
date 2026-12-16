//! Names where what is in a namespace has what is in those around it, before what is imported:
//! `Shop.Models` has what is in `Shop`.

use lang::{Binding, Gives};

use crate::{
    Package,
    anywhere::{Led, kept, split},
    index::{Index, Site},
};

impl Index<'_> {
    /// What `parts` is at `site`, from outside its file: of the namespaces around it, the innermost
    /// first, or of what is imported; `used` are the imports that made it what it is.
    pub(crate) fn nested(&self, site: Site, parts: &[String], used: &[usize]) -> Led {
        let space = self.space_of(site);
        let mut around = (0..=space.len()).rev().filter_map(|end| {
            let found = self.right_in(site, &space[..end], parts)?;
            Some((end, found))
        });
        let near = around.next();
        if let Some((end, found)) = &near
            && *end == space.len()
            && end > &0
        {
            return found.clone();
        }
        let file = self.graph.files[self.file(site.node) as usize].nodes.start;
        let shared = self.imports_of_all(site);
        let opens = self.opening(site.node, &parts[0]).chain(shared.iter().copied());
        let opens =
            opens.filter(|one| matches!(one.gives, Gives::All) && !used.contains(&kept(one)));
        let (mut given, mut inner) = (Vec::new(), false);
        for open in opens {
            let source = self.source_of(site, open);
            // What is imported in a namespace comes before what is around that.
            inner |= open.within != file && self.file(open.within) == self.file(site.node);
            given.extend(self.right_in(site, &source, parts));
        }
        let Some((_, near)) = near else {
            // Of two that give it, neither is certain; one that is in several files has one name.
            let mut given = given.into_iter();
            let Some(first) = given.next() else { return (None, parts.to_vec()) };
            return if given.all(|other| other == first) { first } else { (None, parts.to_vec()) };
        };
        let same = given.iter().all(|(node, _)| *node == near.0);
        if inner && !same { (None, parts.to_vec()) } else { near }
    }

    /// What `parts` is in `space`, when that has the first of them: more than one file may, and then
    /// only its name is certain.
    fn right_in(&self, site: Site, space: &[String], parts: &[String]) -> Option<Led> {
        let first = [space, &parts[..1]].concat();
        let has =
            !self.named(site.language, &first).is_empty() || self.is_space(site.language, &first);
        let name = || [space, parts].concat();
        has.then(|| self.one(site, space, parts).unwrap_or_else(|| (None, name())))
    }

    /// The whole name of the namespace `site` is in.
    fn space_of(&self, site: Site) -> Vec<String> {
        let separator = &site.language.imports().separator;
        let here = self.here(site).join(separator);
        let spaces = &self.names[self.file(site.node) as usize].namespace;
        let here = if here.is_empty() { spaces.clone().unwrap_or_default() } else { here };
        here.split(separator.as_str()).filter(|part| !part.is_empty()).map(str::to_owned).collect()
    }

    /// The imports that every file of the package `site` is in has.
    pub(crate) fn imports_of_all(&self, site: Site) -> Vec<&Binding> {
        let package = |path: &str| {
            let holds = self.packages.iter().filter(|one| one.speaks(site.language));
            let holds = holds.filter(|one| one.holds(path)).map(Package::directory);
            holds.max_by_key(|directory| directory.len())
        };
        let own = package(&site.file.path);
        let all = self.declared.shared.iter().filter(|(file, _)| {
            *file != self.file(site.node) && package(&self.graph.files[*file as usize].path) == own
        });
        all.map(|(_, binding)| *binding).collect()
    }

    /// The files that are in the namespace `name`, or declare what is called so.
    pub(crate) fn files_of(&self, site: Site, name: &[String]) -> Vec<u32> {
        let whole = name.join(&site.language.imports().separator);
        let named = self.named(site.language, name);
        let mut files: Vec<u32> = named.iter().map(|node| self.file(*node)).collect();
        files.extend(self.spaced(site.language, &whole));
        files.sort_unstable();
        files.dedup();
        files
    }

    /// What `name` stands for in every file of the package `site` is in, in its parts.
    pub(crate) fn given_to_all(&self, site: Site, name: &str) -> Option<Vec<String>> {
        let is = |one: &&Binding| matches!(&one.gives, Gives::Name(own) if own == name);
        self.imports_of_all(site).into_iter().find(is).map(|one| split(site, &one.path))
    }
}
