use serde::{Deserialize, Serialize};

use crate::{Value, mark::Mark, refusal::Fault};

/// The values written after a line's name, in order. They are read as a whole: asking for any is asking for all.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Arguments {
    values: Vec<Value>,
    #[serde(skip)]
    mark: Mark,
}

impl From<Vec<Value>> for Arguments {
    fn from(values: Vec<Value>) -> Self {
        Self { values, mark: Mark::default() }
    }
}

impl Arguments {
    /// All of them, as written.
    pub(crate) fn values(&self) -> &[Value] {
        self.mark.set();
        &self.values
    }

    /// All of them, each a text.
    pub(crate) fn texts(&self) -> Result<Vec<String>, Fault> {
        let text = |value: &Value| match value {
            Value::Text(text) => Ok(text.clone()),
            other => Err(Fault::NotText(other.clone())),
        };
        self.values().iter().map(text).collect()
    }

    /// The one argument there is, a text.
    pub(crate) fn one(&self) -> Result<String, Fault> {
        let [text] = self.texts()?.try_into().ok().ok_or(Fault::NotOneArgument)?;
        Ok(text)
    }

    /// The first of them, when they were never asked for.
    pub(crate) fn unread(&self) -> Option<&Value> {
        self.values.first().filter(|_| !self.mark.is_set())
    }
}
