use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Value, tick::Tick};

/// The value written after a key, as in `max=40`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Property {
    value: Value,
    #[serde(skip)]
    read: Tick,
}

impl From<Value> for Property {
    fn from(value: Value) -> Self {
        Self { value, read: Tick::default() }
    }
}

impl Property {
    /// Its value as a `T`. Asking reads it, whether it is one or not.
    pub(crate) fn read<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        self.read.set();
        serde_json::from_value(serde_json::Value::from(&self.value))
    }

    /// Whether it was asked for.
    pub(crate) fn is_read(&self) -> bool {
        self.read.is_set()
    }
}
