//! A layer of the spec, and the instances of layers a path is in.

mod instance;
mod instances;
mod level;

use std::fmt;

pub use instance::Instance;
pub use instances::Instances;

/// How general a layer is, the most general least: `std`, `external`, `domain`, `entrypoint`.
pub use crate::bindings::opentyped::linter::files::Level;

/// A layer of the spec, named by the names of the layers it is in and its own, the outermost first:
/// `runtime/host`. The top of the spec has no name.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Layer(Vec<String>);

impl Layer {
    /// Whether `other` is it, or inside it: `runtime` has `runtime/host`, and `host` has not.
    #[must_use]
    pub fn contains(&self, other: &Self) -> bool {
        other.0.starts_with(&self.0)
    }

    /// How many layers it is in, itself among them: none at the top.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.0.len()
    }

    /// The layers inside the one `depth` deep, named from there: `host/wasm` of `runtime/host/wasm`, 1 deep.
    #[must_use]
    pub fn below(&self, depth: usize) -> Self {
        Self(self.0.get(depth..).unwrap_or_default().to_vec())
    }

    /// Its own name, the innermost: none at the top.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.0.last().map(String::as_str)
    }
}

impl fmt::Display for Layer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0.join("/"))
    }
}

/// As a spec writes it: `runtime/host`.
impl From<&str> for Layer {
    fn from(path: &str) -> Self {
        Self(path.split('/').map(str::to_owned).collect())
    }
}

impl FromIterator<String> for Layer {
    fn from_iter<T: IntoIterator<Item = String>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

/// The layer of the innermost of `instances`, named by the layers of all of them: `runtime/host`.
impl From<&Instances> for Layer {
    fn from(instances: &Instances) -> Self {
        Self(instances.iter().map(|instance| instance.layer.clone()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::Layer;

    #[test]
    fn has_what_is_inside_it() {
        let (runtime, host) = (Layer::from("runtime"), Layer::from("runtime/host"));
        assert!(runtime.contains(&host) && runtime.contains(&runtime));
        assert!(!host.contains(&runtime) && !Layer::from("host").contains(&host));
        assert_eq!(
            (host.to_string(), host.name(), host.depth()),
            ("runtime/host".into(), Some("host"), 2)
        );
    }
}
