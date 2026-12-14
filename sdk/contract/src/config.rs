use std::sync::OnceLock;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};

/// What was read, or what is wrong with it.
pub type Result<T> = std::result::Result<T, String>;

/// A node of the spec: `name arg… key=value… { children }`. It remembers what was read of
/// it, so that what nobody read can be refused.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// The node's name; the outermost is the rule's.
    pub name: String,
    args: Vec<Value>,
    props: Map<String, Value>,
    children: Vec<Config>,
    #[serde(skip)]
    read: Read,
}

/// Which parts of a node were asked for.
#[derive(Clone, Debug, Default)]
struct Read {
    args: OnceLock<()>,
    props: OnceLock<()>,
    children: OnceLock<()>,
}

impl Config {
    /// The node `name` with these parts.
    #[must_use]
    pub fn new(
        name: &str,
        args: Vec<Value>,
        props: Map<String, Value>,
        children: Vec<Self>,
    ) -> Self {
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

    /// Its properties as a `T`, which has to refuse the ones it does not know:
    /// `#[serde(deny_unknown_fields)]`.
    ///
    /// # Errors
    ///
    /// When they are not a `T`.
    pub fn props<T: DeserializeOwned>(&self) -> Result<T> {
        self.read.props.get_or_init(|| ());
        let props = Value::Object(self.props.clone());
        serde_json::from_value(props).map_err(|error| format!("`{}`: {error}", self.name))
    }

    /// Its arguments, all of them text.
    ///
    /// # Errors
    ///
    /// When one is not.
    pub fn words(&self) -> Result<Vec<String>> {
        let word = |value: &Value| {
            let text = value.as_str().map(str::to_owned);
            text.ok_or_else(|| format!("`{}`: expected text, found {value}", self.name))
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
        if let Some(key) = self.props.keys().next().filter(|_| read.props.get().is_none()) {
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
    use super::Config;

    #[test]
    fn what_is_not_read_is_refused() {
        let child = Config::new("inner", vec!["x".into()], serde_json::Map::new(), Vec::new());
        let config = Config::new("outer", Vec::new(), serde_json::Map::new(), vec![child]);
        assert!(config.spent().is_err_and(|error| error.contains("nothing inside")));
        let inner = &config.children()[0];
        assert!(config.spent().is_err_and(|error| error.contains("`inner` takes no argument")));
        assert_eq!(inner.word().as_deref(), Ok("x"));
        assert!(config.spent().is_ok());
    }
}
