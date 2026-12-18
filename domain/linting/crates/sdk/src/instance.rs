//! Where in the layers something is.

use std::fmt;

use crate::bindings::opentyped::linter::files::{Level, Place as Instance};

impl Instance {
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
