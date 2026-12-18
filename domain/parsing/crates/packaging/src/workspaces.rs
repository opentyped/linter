//! The workspaces of a project.

use std::{ops::Deref, slice};

use crate::Workspace;

/// What says which packages of a project are worked on together: its manifests that say so, and
/// its workspace files.
#[derive(Clone, Debug, Default)]
pub struct Workspaces(Vec<Workspace>);

impl Workspaces {
    /// Those whose file is at `path`.
    pub fn find_by_path<'a>(&'a self, path: &'a str) -> impl Iterator<Item = &'a Workspace> {
        self.0.iter().filter(move |one| one.path == path)
    }
}

impl From<Vec<Workspace>> for Workspaces {
    fn from(all: Vec<Workspace>) -> Self {
        Self(all)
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
