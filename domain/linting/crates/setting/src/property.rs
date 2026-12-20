use std::sync::OnceLock;

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::Value;

/// The value written after a key, as in `max=40`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Property {
    value: Value,
    /// Set once it is asked for, and never taken back.
    #[serde(skip)]
    asked: OnceLock<()>,
}

impl From<Value> for Property {
    fn from(value: Value) -> Self {
        Self { value, asked: OnceLock::new() }
    }
}

impl Property {
    /// Its value as a `T`. Asking reads it, whether it is one or not.
    pub(crate) fn read<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        self.asked.get_or_init(|| ());
        serde_json::from_value(serde_json::Value::from(&self.value))
    }

    /// Whether it was asked for.
    pub(crate) fn is_read(&self) -> bool {
        self.asked.get().is_some()
    }
}
