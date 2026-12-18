use std::collections::BTreeMap;

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Value, fault::Fault, property::Property};

/// The properties written on a line, by their keys.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct PropertyMap(BTreeMap<String, Property>);

impl From<BTreeMap<String, Value>> for PropertyMap {
    fn from(values: BTreeMap<String, Value>) -> Self {
        Self(values.into_iter().map(|(key, value)| (key, Property::from(value))).collect())
    }
}

impl PropertyMap {
    /// The property `key` as a `T`. One not written is taken only by what may be left out: an `Option`.
    pub(crate) fn get<T: DeserializeOwned>(&self, key: &str) -> Result<T, Fault> {
        let Some(property) = self.0.get(key) else {
            // Why else nothing is no `T` is not the person's to read, who cannot write nothing.
            let absent = serde_json::from_value(serde_json::Value::Null).ok();
            return absent.ok_or_else(|| Fault::MissingProperty(key.to_owned()));
        };
        property.read().map_err(|error| Fault::WrongKind { key: key.to_owned(), error })
    }

    /// The key of a property never asked for: the first in order, so the same each time.
    pub(crate) fn unread(&self) -> Option<&str> {
        let mut unread = self.0.iter().filter(|(_, property)| !property.is_read());
        unread.next().map(|(key, _)| key.as_str())
    }
}
