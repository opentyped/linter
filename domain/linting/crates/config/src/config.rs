use std::{collections::BTreeMap, sync::OnceLock};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::Value;

/// What was read, or what is wrong with it.
pub type Result<T> = std::result::Result<T, String>;

/// A node of the spec: `name arg… key=value… { children }`. It remembers what was read of
/// it, so that what nobody read can be refused.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// The node's name; the outermost is the rule's.
    pub name: String,
    args: Vec<Value>,
    props: BTreeMap<String, Property>,
    children: Vec<Self>,
    #[serde(skip)]
    read: Read,
}

/// The value of `key=value`, and whether it was asked for.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct Property {
    value: Value,
    #[serde(skip)]
    read: OnceLock<()>,
}

/// Which parts of a node were asked for.
#[derive(Clone, Debug, Default)]
struct Read {
    args: OnceLock<()>,
    children: OnceLock<()>,
}

impl Config {
    /// The node `name` with these parts.
    #[must_use]
    pub fn new(
        name: &str,
        args: Vec<Value>,
        props: BTreeMap<String, Value>,
        children: Vec<Self>,
    ) -> Self {
        let property = |(key, value)| (key, Property { value, read: OnceLock::new() });
        let props = props.into_iter().map(property).collect();
        Self { name: name.to_owned(), args, props, children, read: Read::default() }
    }

    /// Its arguments, in order.
    #[must_use]
    pub fn args(&self) -> &[Value] {
        self.read.args.get_or_init(|| ());
        &self.args
    }

    /// The nodes inside its braces.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        self.read.children.get_or_init(|| ());
        &self.children
    }

    /// Its property `key`; what may be left out is an `Option`.
    ///
    /// # Errors
    ///
    /// When it is not a `T`, or not there and has to be.
    pub fn prop<T: DeserializeOwned>(&self, key: &str) -> Result<T> {
        let Some(property) = self.props.get(key) else {
            // Only what may be left out takes nothing, as an `Option` is `None`: why else is not the
            // person's to read, who cannot write nothing.
            let absent = serde_json::from_value(serde_json::Value::Null).ok();
            return absent.ok_or_else(|| format!("`{}` takes `{key}=`", self.name));
        };
        property.read.get_or_init(|| ());
        serde_json::from_value(serde_json::Value::from(&property.value))
            .map_err(|error| format!("`{}`: `{key}` is something else: {error}", self.name))
    }

    /// Its arguments, all of them text.
    ///
    /// # Errors
    ///
    /// When one is not.
    pub fn words(&self) -> Result<Vec<String>> {
        let word = |value: &Value| match value {
            Value::Text(text) => Ok(text.clone()),
            other => Err(format!("`{}`: expected text, found {other}", self.name)),
        };
        self.args().iter().map(word).collect()
    }

    /// Its only argument.
    ///
    /// # Errors
    ///
    /// When there is none, more than one, or it is not text.
    pub fn word(&self) -> Result<String> {
        let word = self.words()?.try_into().ok();
        let [word] = word.ok_or_else(|| format!("`{}` takes one name", self.name))?;
        Ok(word)
    }

    /// Nothing, when all that is written was asked for: nothing is ignored in silence.
    ///
    /// # Errors
    ///
    /// With the first part of it, or of a node inside, that was not.
    pub fn spent(&self) -> Result<()> {
        let (name, read) = (&self.name, &self.read);
        if read.args.get().is_none() && !self.args.is_empty() {
            return Err(format!("`{name}` takes no argument: {}", self.args[0]));
        }
        let mut props = self.props.iter();
        if let Some((key, _)) = props.find(|(_, property)| property.read.get().is_none()) {
            return Err(format!("`{name}` has no property `{key}`"));
        }
        if let Some(child) = self.children.first().filter(|_| read.children.get().is_none()) {
            return Err(format!("`{name}` has nothing inside it, not `{}`", child.name));
        }
        self.children.iter().try_for_each(Self::spent)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::Config;
    use crate::Value;

    #[test]
    fn what_is_not_read_is_refused() {
        let child =
            Config::new("inner", vec![Value::Text("x".into())], BTreeMap::new(), Vec::new());
        let config = Config::new("outer", Vec::new(), BTreeMap::new(), vec![child]);
        assert!(config.spent().is_err_and(|error| error.contains("nothing inside")));
        let inner = &config.children()[0];
        assert!(config.spent().is_err_and(|error| error.contains("`inner` takes no argument")));
        assert_eq!(inner.word().as_deref(), Ok("x"));
        assert_eq!(config.spent(), Ok(()));
    }

    #[test]
    fn a_property_left_out_is_none_or_asked_for() {
        let config = Config::new("lines", Vec::new(), BTreeMap::new(), Vec::new());
        assert_eq!(config.prop::<Option<u32>>("max"), Ok(None));
        assert_eq!(config.prop::<u32>("max"), Err("`lines` takes `max=`".to_owned()));
    }
}
