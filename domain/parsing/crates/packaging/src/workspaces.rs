//! The workspaces of a project.

use std::{
    ops::{Deref, Index},
    slice,
};

use crate::Workspace;

/// What says which packages of a project are worked on together: its manifests that say so, and
/// its workspace files.
#[derive(Clone, Debug, Default)]
pub struct Workspaces(Vec<Workspace>);

/// Which of a project's Workspaces one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkspaceId(usize);

impl Workspaces {
    /// Which each of them is, in order.
    pub(crate) fn ids(&self) -> impl Iterator<Item = WorkspaceId> + use<> {
        (0..self.0.len()).map(WorkspaceId)
    }

    /// Those whose file is at `path`.
    pub fn find_by_path<'a>(&'a self, path: &'a str) -> impl Iterator<Item = &'a Workspace> {
        self.0.iter().filter(move |one| one.path == path)
    }
}

impl Extend<Workspace> for Workspaces {
    fn extend<I: IntoIterator<Item = Workspace>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

impl Index<WorkspaceId> for Workspaces {
    type Output = Workspace;

    fn index(&self, index: WorkspaceId) -> &Workspace {
        &self.0[index.0]
    }
}

impl Deref for Workspaces {
    type Target = [Workspace];

    fn deref(&self) -> &[Workspace] {
        &self.0
    }
}

impl<'a> IntoIterator for &'a Workspaces {
    type Item = &'a Workspace;
    type IntoIter = slice::Iter<'a, Workspace>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
