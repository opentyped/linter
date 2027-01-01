//! The resolution of a dependency: where what a manifest takes is taken from.

use std::{cell::LazyCell, collections::BTreeMap};

use anyhow::Result;

use crate::{
    Dependency, Linking, Name, Pack, Reach, Replacement, Requirement, Source, Version, Workspace,
    contract::manifests::{Fit, Manifest},
    manifests::ManifestMap,
    membership::Membership,
};

/// Dependencies can refer to a package by name or by local directory. Keep every
/// match in manifest order. Names can be ambiguous and directories can be shared.
pub(crate) struct Resolver<'a> {
    manifests: &'a ManifestMap,
    membership: &'a Membership<'a>,
    pack: &'a Pack,
    names: BTreeMap<&'a str, Vec<(&'a str, &'a Version)>>,
    directories: BTreeMap<&'a str, Vec<&'a Manifest>>,
}

impl<'a> Resolver<'a> {
    pub(crate) fn new(
        manifests: &'a ManifestMap,
        membership: &'a Membership,
        pack: &'a Pack,
    ) -> Self {
        let mut names = BTreeMap::<_, Vec<_>>::new();
        let mut directories = BTreeMap::<_, Vec<_>>::new();
        for (path, manifest) in manifests {
            if let Some(name) = manifest.name.as_deref() {
                names.entry(name).or_default().push((path.as_str(), &manifest.version));
            }
            directories.entry(path::directory(path)).or_default().push(manifest);
        }
        Self { manifests, membership, pack, names, directories }
    }

    /// Resolve dependencies and replacements against the same inherited manifests.
    /// They share the requester's rules, no matter how many registry packages it names.
    pub(crate) fn resolve(&self, path: &str, manifest: &mut Manifest) -> Result<()> {
        let rules = LazyCell::new(|| self.replacements(path));
        for one in manifest.stated() {
            if matches!(one.source, Source::Member | Source::Linked) {
                one.source = self.named(path, one)?;
            }
            if matches!(one.source, Source::Registry | Source::Unknown)
                && let Some(source) = self.replacement(path, one, &rules)?
            {
                one.source = source;
            }
            if let (Source::Local(directory), Name::Own(_)) = (&one.source, &one.called)
                && let Some(here) = self.directory(directory).first()
            {
                one.called = here.called.clone().map_or(Name::Namespaced, Name::Own);
            }
        }
        Ok(())
    }

    fn directory(&self, path: &str) -> &[&Manifest] {
        self.directories.get(path).map_or(&[], Vec::as_slice)
    }

    fn named(&self, path: &str, one: &Dependency) -> Result<Source> {
        let all = self.names.get(one.package.as_str()).into_iter().flatten().copied();
        let (near, far): (Vec<_>, Vec<_>) =
            all.partition(|(it, _)| self.membership.shares_workspace(it, path));
        Ok(match (&one.source, near.as_slice(), far.as_slice()) {
            (Source::Linked, [peer], _) => self.linked(path, *peer, &one.requirement)?,
            (Source::Linked, [], _) => Source::Registry,
            (Source::Member, [(it, _)], _) | (Source::Member, [], [(it, _)]) => {
                Source::Local(path::directory(it).to_owned())
            }
            _ => Source::Unknown,
        })
    }

    /// Link a workspace member only when its version fits and the workspace permits it.
    fn linked(
        &self,
        path: &str,
        (found, version): (&str, &Version),
        requirement: &Requirement,
    ) -> Result<Source> {
        let own = match version {
            Version::Said(version) => Some(version.as_str()),
            Version::Unsaid => None,
            Version::Unknown => return Ok(Source::Unknown),
        };
        let Requirement::Said(requirement) = requirement else { return Ok(Source::Unknown) };
        let linked = match self.membership.linking(path) {
            Linking::WhenFits => Fit::Yes,
            Linking::Never => Fit::No,
            Linking::Unknown => Fit::Unknown,
        };
        Ok(match self.pack.fits(own, requirement)?.and(linked) {
            Fit::Yes => Source::Local(path::directory(found).to_owned()),
            Fit::No => Source::Registry,
            Fit::Unknown => Source::Unknown,
        })
    }

    /// The first applicable replacement decides the source, even when its fit is uncertain.
    fn replacement(
        &self,
        path: &str,
        one: &Dependency,
        rules: &[&Replacement],
    ) -> Result<Option<Source>> {
        for it in rules.iter().filter(|it| it.by.package == one.package) {
            let source = match &it.by.source {
                Source::Member => self.named(path, &it.by)?,
                source => source.clone(),
            };
            if !matches!(source, Source::Local(_) | Source::Address(_)) {
                continue;
            }
            let of = match (&it.version, &one.requirement) {
                (Version::Unsaid, _) => Fit::Yes,
                (Version::Said(of), Requirement::Said(requirement)) if of == requirement => {
                    Fit::Yes
                }
                (Version::Said(_), _) => Fit::No,
                (Version::Unknown, _) => Fit::Unknown,
            };
            let fits =
                if it.when_fits { self.fits(&it.by.source, &one.requirement)? } else { Fit::Yes };
            match of.and(fits) {
                Fit::No => {}
                Fit::Yes => return Ok(Some(source)),
                Fit::Unknown => return Ok(Some(Source::Unknown)),
            }
        }
        Ok(None)
    }

    /// The nearest workspaces' replacements, then their roots', then fellow members' for a
    /// joint workspace. Outside a workspace, only the declaring manifest's replacements apply.
    fn replacements(&self, path: &str) -> Vec<&Replacement> {
        let around: Vec<&Workspace> = self.membership.workspaces(path).collect();
        let nearest = around.iter().map(|one| one.directory()).max_by_key(|it| it.len());
        let Some(nearest) = nearest else {
            let own = self.manifests.get(path);
            return own.into_iter().flat_map(|one| &one.replacements).collect();
        };
        let there: Vec<&Workspace> =
            around.into_iter().filter(|one| one.directory() == nearest).collect();
        let said = there.iter().flat_map(|one| &one.replacements);
        let roots = self.directory(nearest).iter().flat_map(|one| &one.replacements);
        let joint = there.iter().any(|one| one.reach == Reach::Workspace);
        let mut rules: Vec<_> = said.chain(roots).collect();
        if joint {
            for (other, manifest) in self.manifests {
                if !manifest.replacements.is_empty()
                    && self.membership.shares_workspace(other, path)
                {
                    rules.extend(&manifest.replacements);
                }
            }
        }
        rules
    }

    /// Whether the replacement's declared local source satisfies the requested version.
    fn fits(&self, source: &Source, requirement: &Requirement) -> Result<Fit> {
        let Source::Local(directory) = source else { return Ok(Fit::Unknown) };
        let there = self.directory(directory);
        match (there.first().map(|it| &it.version), requirement) {
            (Some(Version::Said(own)), Requirement::Said(requirement)) => {
                self.pack.fits(Some(own), requirement)
            }
            _ => Ok(Fit::Unknown),
        }
    }
}
