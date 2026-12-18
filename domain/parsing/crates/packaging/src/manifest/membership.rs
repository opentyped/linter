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
        let takes = |at: usize| {
            let paths = manifests.into_iter().map(|(path, _)| path.as_str());
            paths
                .filter(move |path| manifests.speaks(&workspaces[at]) && workspaces[at].takes(path))
        };
        // The workspace a member is, by its manifest's path.
        let nested = |at: &usize| {
            let members: Vec<&str> = takes(*at).collect();
            (0..workspaces.len()).filter(move |one| members.contains(&&*workspaces[*one].path))
        };
        let mut of: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for at in 0..workspaces.len() {
            let mut members: Vec<&str> = dfs_reach(at, nested).flat_map(takes).collect();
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
