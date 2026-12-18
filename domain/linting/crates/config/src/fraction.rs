use serde::{Deserialize, Deserializer, Serialize, de};

/// A number with a fraction, as `0.5`. It is finite: the spec writes no other.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(transparent)]
pub struct Fraction(f64);

impl Fraction {
    /// `number`, when it is finite.
    #[must_use]
    pub fn new(number: f64) -> Option<Self> {
        number.is_finite().then_some(Self(number))
    }
}

impl From<Fraction> for f64 {
    fn from(fraction: Fraction) -> Self {
        fraction.0
    }
}

impl<'de> Deserialize<'de> for Fraction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let number = f64::deserialize(deserializer)?;
        Self::new(number)
            .ok_or_else(|| de::Error::custom(format!("{number} is no finite fraction")))
    }
}
