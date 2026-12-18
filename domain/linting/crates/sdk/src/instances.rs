use std::ops::Deref;

use crate::{Instance, Layer, bindings::opentyped::linter::files};

/// The instances of layers a path is in, the outermost first.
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
impl From<Vec<files::Place>> for Instances {
    fn from(places: Vec<files::Place>) -> Self {
        let mut around = Layer::default();
        let told = places.into_iter().map(|place| {
            let instance = Instance::told(&around, place);
            around = instance.layer.clone();
            instance
        });
        Self(told.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::Instances;
    use crate::{Layer, bindings::opentyped::linter::files::Place};

    #[test]
    fn each_is_of_a_layer_inside_the_one_before() {
        let place = |layer: &str, instance: &str| Place {
            layer: layer.to_owned(),
            instance: instance.to_owned(),
            level: None,
        };
        let instances =
            Instances::from(vec![place("runtime", "runtime"), place("host", "runtime/host")]);
        assert_eq!(instances[0].layer, Layer::from("runtime"));
        assert_eq!(instances.layer(), Layer::from("runtime/host"));
        assert_eq!(Instances::default().layer(), Layer::default());
    }
}
