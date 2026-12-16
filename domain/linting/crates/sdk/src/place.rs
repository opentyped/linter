//! Where in the layers something is, and what the spec allows there.

use std::fmt;

use crate::bindings::opentyped::linter::files::{Level, Place};

impl Place {
    /// Whether what is at `places` is in `layer`: `runtime`, or `runtime/host` inside it.
    #[must_use]
    pub fn are_in(places: &[Self], layer: &str) -> bool {
        let mut places = places.iter();
        layer.split('/').all(|name| places.next().is_some_and(|place| place.layer == name))
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // The same words, in the same order.
        f.write_str(config::Level::ALL[*self as usize].word())
    }
}

/// What the spec allows: what may be, and not what is there today.
#[derive(Debug)]
pub struct Allowed {
    /// What it is, as written.
    pub names: Vec<String>,
}

impl From<Vec<String>> for Allowed {
    fn from(names: Vec<String>) -> Self {
        Self { names }
    }
}

impl Allowed {
    /// Whether one of it `is` what is there.
    #[must_use]
    pub fn has(&self, is: impl Fn(&str) -> bool) -> bool {
        self.names.iter().any(|name| is(name))
    }

    /// All of it, to be read.
    #[must_use]
    pub fn listed(&self) -> String {
        self.names.join(", ")
    }
}
