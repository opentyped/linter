//! What the spec allows.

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
