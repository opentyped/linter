use serde::{Deserialize, Deserializer, Serialize, de};

/// A number written with a point, as `0.5` or `2.0`. It is finite: the spec writes no other.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(transparent)]
pub struct Float(f64);

impl Float {
    /// `number`, when it is finite.
    #[must_use]
    pub fn new(number: f64) -> Option<Self> {
        number.is_finite().then_some(Self(number))
    }
}

impl From<Float> for f64 {
    fn from(float: Float) -> Self {
        float.0
    }
}

impl<'de> Deserialize<'de> for Float {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let number = f64::deserialize(deserializer)?;
        Self::new(number).ok_or_else(|| de::Error::custom(format!("{number} is no finite float")))
    }
}
