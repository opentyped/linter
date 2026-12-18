//! What manifests have of one another: what one inherits, which of them another means.

use std::collections::{BTreeSet, HashSet};

use anyhow::{Context as _, Result};

use word::path::within;

use crate::answer::Answer;
use crate::{Dependency, Manifest, Offer, Pack, Parent, Purpose, Replacement, Source, Version};
use crate::{Ecosystem, Package, Workspace};

/// Fills in what each of `packages` has from others and from `workspaces`. After it each
/// [`Source`] is one that is certain, or [`Source::Unknown`]; only what nobody says is
/// [`Source::Inherited`].
pub(crate) fn settle(
    packages: &mut [Package],
    workspaces: &[Workspace],
    ecosystems: &[Ecosystem],
) -> Result<()> {
    let inherited: Vec<Inherited> =
        (0..packages.len()).map(|at| Inherited::of(packages, workspaces, at)).collect();
    for (package, inherited) in packages.iter_mut().zip(&inherited) {
        stated(&mut package.manifest).for_each(|one| inherited.fill(one));
        package.inherits.clone_from(&inherited.workspaces);
    }
    group(packages, workspaces)?;
    let known = packages.to_vec();
    for (package, own) in packages.iter_mut().zip(&known) {
        let of = ecosystems.iter().find(|one| package.speaks(&one.language));
        let reader = &of.context("nothing knows its packages")?.pack;
        let others = known.iter().filter(|one| one.speaks(&package.language)).collect();
        let instead = instead(own, &known, workspaces);
        let others = Neighbors { own, packages: others, instead, pack: reader };
        stated(&mut package.manifest).try_for_each(|one| others.mean(one))?;
    }
    Ok(())
}

/// Everything `manifest` says of packages it takes.
fn stated(manifest: &mut Manifest) -> impl Iterator<Item = &mut Dependency> {
    manifest.dependencies.iter_mut().chain(manifest.instead.iter_mut().map(|one| &mut one.by))
}

/// Says which of `workspaces` each of `packages` is in.
fn group(packages: &mut [Package], workspaces: &[Workspace]) -> Result<()> {
    let inside: Vec<Vec<usize>> = workspaces.iter().map(|one| one.packages(packages)).collect();
    let roots = |package: &Package| {
        let path = package.path.clone();
        (0..workspaces.len()).filter(move |at| workspaces[*at].path == path)
    };
    for at in 0..workspaces.len() {
        // What is in one that is itself in another is in both.
        let (mut next, mut seen) = (vec![at], HashSet::from([at]));
        while let Some(one) = next.pop() {
            let own = inside[one].iter().flat_map(|member| roots(&packages[*member]));
            next.extend(own.filter(|own| seen.insert(*own)));
        }
        let members: BTreeSet<usize> = seen.iter().flat_map(|one| &inside[*one]).copied().collect();
        for member in members {
            packages[member].workspaces.push(at);
        }
    }
    for package in packages {
        let mut links = package.workspaces.iter().map(|at| workspaces[*at].says.links);
        // Two that do not say the same are of two managers: which is used is not known.
        package.links = links.next().flatten().filter(|first| links.all(|it| it == Some(*first)));
    }
    Ok(())
}

/// What `package` takes instead of what it asks for: what the nearest workspace it is in says,
/// and the package that is its root; itself when it is in none.
fn instead(package: &Package, known: &[Package], workspaces: &[Workspace]) -> Vec<Replacement> {
    let around: Vec<&Workspace> = package.workspaces.iter().map(|at| &workspaces[*at]).collect();
    let Some(nearest) = around.iter().map(|one| one.directory()).max_by_key(|it| it.len()) else {
        return package.manifest.instead.clone();
    };
    let said =
        around.iter().filter(|one| one.directory() == nearest).flat_map(|one| &one.says.instead);
    let of = |one: &&Package| one.speaks(&package.language);
    let roots = known.iter().filter(of).filter(|one| one.directory() == nearest);
    let joint = around.iter().any(|one| one.directory() == nearest && one.says.joint);
    let beside = known.iter().filter(of).filter(|one| joint && one.is_beside(package));
    let own = roots.chain(beside).flat_map(|one| &one.manifest.instead);
    said.chain(own).cloned().collect()
}

/// The packages beside one, of its language, and which of them it means.
struct Neighbors<'a> {
    own: &'a Package,
    packages: Vec<&'a Package>,
    /// What it takes instead of what it asks for.
    instead: Vec<Replacement>,
    pack: &'a Pack,
}

impl Neighbors<'_> {
    /// Says which of them `one` is, if any.
    fn mean(&self, one: &mut Dependency) -> Result<()> {
        if matches!(one.source, Source::Project | Source::Together) {
            one.source = self.named(one)?;
        }
        if matches!(one.source, Source::Registry | Source::Unknown) {
            self.replace(one)?;
        }
        let Source::Directory(path) = &one.source else { return Ok(()) };
        let here = self.packages.iter().find(|it| it.directory() == path);
        // Its own name is what code uses, when the manifest gives it no other.
        if let Some(here) = here.filter(|_| !one.renamed && one.called.is_some()) {
            one.called.clone_from(&here.manifest.called);
        }
        Ok(())
    }

    /// Where the package of the project that `one` is by its name is, if it is one.
    fn named(&self, one: &Dependency) -> Result<Source> {
        let all = self.packages.iter().copied();
        let all = all.filter(|it| it.manifest.name.as_ref() == Some(&one.package));
        let (near, far): (Vec<_>, Vec<_>) = all.partition(|it| it.is_beside(self.own));
        Ok(match (&one.source, near.as_slice(), far.as_slice()) {
            (Source::Together, [it], _) => self.together(it, &one.version)?,
            (Source::Together, [], _) => Source::Registry,
            (Source::Project, [it], _) | (Source::Project, [], [it]) => {
                Source::Directory(it.directory().to_owned())
            }
            _ => Source::Unknown,
        })
    }

    /// Has `one` be from where it is taken instead.
    fn replace(&self, one: &mut Dependency) -> Result<()> {
        for it in self.instead.iter().filter(|it| it.by.package == one.package) {
            let source = match &it.by.source {
                Source::Project => self.named(&it.by)?,
                source => source.clone(),
            };
            if !matches!(source, Source::Directory(_) | Source::Address(_)) {
                continue;
            }
            let of = match &it.of {
                Version::Unsaid => Answer::Yes,
                Version::Is(_) if it.of == one.version => Answer::Yes,
                Version::Is(_) => Answer::No,
                Version::Unknown => Answer::Unknown,
            };
            let is = if it.fitting { self.suits(&it.by, &one.version)? } else { Answer::Yes };
            match of.and(is) {
                Answer::No => continue,
                Answer::Yes => one.source = source,
                Answer::Unknown => one.source = Source::Unknown,
            }
            break;
        }
        Ok(())
    }

    /// Whether what `by` is here is what `needed` asks for, when that is known.
    fn suits(&self, by: &Dependency, needed: &Version) -> Result<Answer> {
        let Source::Directory(path) = &by.source else { return Ok(Answer::Unknown) };
        let here = self.packages.iter().find(|it| it.directory() == path);
        match (here.map(|it| &it.manifest.version), needed) {
            (Some(Version::Is(own)), Version::Is(needed)) => self.pack.fits(Some(own), needed),
            _ => Ok(Answer::Unknown),
        }
    }

    /// Where a package that is called as `it` is taken from, when `needed` is what will do.
    fn together(&self, it: &Package, needed: &Version) -> Result<Source> {
        let own = match &it.manifest.version {
            Version::Is(version) => Some(version.as_str()),
            Version::Unsaid => None,
            Version::Unknown => return Ok(Source::Unknown),
        };
        let Version::Is(needed) = needed else { return Ok(Source::Unknown) };
        Ok(match self.pack.fits(own, needed)?.and(Answer::from(self.own.links)) {
            Answer::Yes => Source::Directory(it.directory().to_owned()),
            Answer::No => Source::Registry,
            Answer::Unknown => Source::Unknown,
        })
    }
}

/// What a package may inherit, and whether nothing is missing.
struct Inherited {
    /// Where from.
    workspaces: Vec<usize>,
    offers: Vec<Offer>,
    whole: bool,
}

impl Inherited {
    /// What the package at `at` inherits: of two that say the same, the nearer comes first.
    fn of(packages: &[Package], workspaces: &[Workspace], at: usize) -> Self {
        let mut found = Self { workspaces: Vec::new(), offers: Vec::new(), whole: true };
        let (mut package, mut seen) = (&packages[at], HashSet::new());
        loop {
            // What a manifest has for others is for itself too.
            let own = (0..workspaces.len()).filter(|at| workspaces[*at].path == package.path);
            found.extend(workspaces, own);
            let next = match &package.manifest.parent {
                Parent::None => return found,
                Parent::Nearest => {
                    let around = nearest(workspaces, package);
                    found.whole &= !around.is_empty();
                    found.extend(workspaces, around);
                    return found;
                }
                Parent::At(place) => package.find(packages, place),
                Parent::Elsewhere => None,
            };
            let Some(next) = next.filter(|_| seen.insert(&package.path)) else {
                // It is not in the project: what it says is not known.
                found.whole = false;
                return found;
            };
            package = &packages[next];
        }
    }

    fn extend(&mut self, workspaces: &[Workspace], more: impl IntoIterator<Item = usize>) {
        for at in more {
            let says = &workspaces[at].says;
            self.workspaces.push(at);
            self.offers.extend(says.offers.iter().cloned());
            self.whole &= says.whole;
        }
    }

    /// Fills in what `one` does not say itself.
    fn fill(&self, one: &mut Dependency) {
        let inherited = matches!(one.source, Source::Inherited(_));
        let name = if let Source::Inherited(name) = &one.source { name } else { &one.package };
        let name = name.clone();
        if let Some(Offer { what, .. }) = self.offers.iter().find(|offer| offer.name == name) {
            if inherited {
                one.source = what.source.clone();
                one.package.clone_from(&what.package);
                one.renamed |= what.renamed;
                one.inherited = Some(name);
            }
            if one.version == Version::Unsaid {
                one.version.clone_from(&what.version);
            }
            one.purpose = one.purpose.or(what.purpose);
        } else if !self.whole {
            if inherited {
                one.source = Source::Unknown;
            }
            if one.version == Version::Unsaid {
                one.version = Version::Unknown;
            }
        }
        one.purpose = one.purpose.or(Some(Purpose::Use));
    }
}

/// The workspaces around `package` in the nearest directory that has one, but its own.
fn nearest(workspaces: &[Workspace], package: &Package) -> Vec<usize> {
    let around = |at: &usize| {
        let one = &workspaces[*at];
        let other = one.path != package.path && package.speaks(&one.language);
        other && within(one.directory(), package.directory())
    };
    let around: Vec<usize> = (0..workspaces.len()).filter(around).collect();
    let depth = |at: &usize| workspaces[*at].directory().len();
    let nearest = around.iter().map(depth).max();
    around.into_iter().filter(|at| Some(depth(at)) == nearest).collect()
}
