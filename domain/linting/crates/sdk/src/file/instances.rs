use std::ops::Deref;

use super::Instance;
use crate::{Layer, contract::opentyped::linter::files};

/// The instances of the layers a file is in, the outermost first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Instances(Vec<Instance>);

impl Instances {
    /// The one nearest the path, the last; none where it is in no layer.
    #[must_use]
    pub fn innermost(&self) -> Option<&Instance> {
        self.0.last()
    }

    /// The layer the path is in: that of the innermost, or the top where it is in none.
    #[must_use]
    pub fn layer(&self) -> Layer {
        self.innermost().map(|instance| instance.layer.clone()).unwrap_or_default()
    }
}

impl Deref for Instances {
    type Target = [Instance];

    fn deref(&self) -> &[Instance] {
        &self.0
    }
}

/// As the linter tells them, the outermost first: each is of a layer inside that of the one before.
impl From<Vec<files::Instance>> for Instances {
    fn from(told: Vec<files::Instance>) -> Self {
        let mut around = Layer::default();
        let told = told.into_iter().map(|instance| {
            let instance = Instance::told(&around, instance);
            around = instance.layer.clone();
            instance
        });
        Self(told.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::Instances;
    use crate::{Layer, contract::opentyped::linter::files::Instance};

    #[test]
    fn each_is_of_a_layer_inside_the_one_before() {
        let told = |layer: &str, path: &str| Instance {
            layer: layer.to_owned(),
            path: path.to_owned(),
            level: None,
        };
        let instances =
            Instances::from(vec![told("runtime", "runtime"), told("host", "runtime/host")]);
        assert_eq!(instances[0].layer, Layer::from("runtime"));
        assert_eq!(instances.layer(), Layer::from("runtime/host"));
        assert_eq!(Instances::default().layer(), Layer::default());
    }
}
