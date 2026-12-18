//! Which manifests are worked on together.

use std::collections::BTreeMap;

use pathfinding::prelude::dfs_reach;

use super::Map;
use crate::{Workspace, answer::Answer};

/// Which of a family's manifests are members of which workspaces: those a workspace's globs take,
/// and those of a member that is a workspace itself, however deep.
pub(crate) struct Membership<'a> {
    workspaces: &'a [Workspace],
    /// The workspaces each manifest is a member of, by their place in `workspaces`.
    of: BTreeMap<&'a str, Vec<usize>>,
}

impl<'a> Membership<'a> {
    /// Who of `manifests` is a member of which of `workspaces`.
    pub(crate) fn of(manifests: &'a Map, workspaces: &'a [Workspace]) -> Self {
        let direct: Vec<Vec<&str>> = workspaces.iter().map(|one| taken(manifests, one)).collect();
        // The workspaces its members are, by their manifests' paths.
        let nested = |at: &usize| {
            let members = &direct[*at];
            (0..workspaces.len())
                .filter(move |one| members.contains(&workspaces[*one].path.as_str()))
        };
        let mut of: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for at in 0..workspaces.len() {
            let reached = dfs_reach(at, nested);
            let mut members: Vec<&str> =
                reached.flat_map(|one| direct[one].iter().copied()).collect();
            members.sort_unstable();
            members.dedup();
            for member in members {
                of.entry(member).or_default().push(at);
            }
        }
        Self { workspaces, of }
    }

    /// The workspaces the manifest at `path` is a member of, by their place.
    pub(crate) fn workspaces_of(&self, path: &str) -> &[usize] {
        self.of.get(path).map_or(&[], Vec::as_slice)
    }

    /// Whether the manifests at `path` and at `other` are members of one workspace.
    pub(crate) fn beside(&self, path: &str, other: &str) -> bool {
        self.workspaces_of(path).iter().any(|at| self.workspaces_of(other).contains(at))
    }

    /// Whether the workspaces of the manifest at `path` take a member where its version fits. Two
    /// that do not say the same are of two managers, and which is used is not known.
    pub(crate) fn links(&self, path: &str) -> Answer {
        let mut links = self.workspaces(path).map(|one| one.linking);
        match links.next() {
            Some(first) if links.all(|one| one == first) => Answer::from(first),
            _ => Answer::Unknown,
        }
    }

    /// The workspaces the manifest at `path` is a member of.
    pub(crate) fn workspaces(&self, path: &str) -> impl Iterator<Item = &'a Workspace> {
        self.workspaces_of(path).iter().map(|at| &self.workspaces[*at])
    }
}

/// The manifests of `manifests` that the globs of `workspace` take itself: none of another family.
fn taken<'a>(manifests: &'a Map, workspace: &Workspace) -> Vec<&'a str> {
    if !manifests.speaks(workspace) {
        return Vec::new();
    }
    let paths = manifests.into_iter().map(|(path, _)| path.as_str());
    paths.filter(|path| workspace.takes(path)).collect()
}
