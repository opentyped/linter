//! What was asked already.

use std::{cell::RefCell, collections::HashMap};

use crate::bindings::opentyped::linter::{
    files::{self, Place as Instance},
    packages::{self, Package},
};

/// The answers about files, by path: it is asked of few, and often.
#[derive(Debug, Default)]
pub(crate) struct Known {
    places: RefCell<HashMap<String, Vec<Instance>>>,
    packages: RefCell<HashMap<String, Option<Package>>>,
}

impl Known {
    pub(crate) fn places(&self, path: &str) -> Vec<Instance> {
        let mut known = self.places.borrow_mut();
        known.entry(path.to_owned()).or_insert_with(|| files::places(path)).clone()
    }

    pub(crate) fn package(&self, path: &str) -> Option<Package> {
        let mut known = self.packages.borrow_mut();
        known.entry(path.to_owned()).or_insert_with(|| packages::packaged(path)).clone()
    }
}
