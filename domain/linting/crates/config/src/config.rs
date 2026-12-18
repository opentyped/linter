use std::collections::BTreeMap;

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    Refusal, Value, arguments::Arguments, fault::Fault, mark::Mark, properties::PropertyMap,
};

/// A node of the spec: `name arg… key=value… { children }`. It remembers what was read of
/// it, so that what nobody read can be refused.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// The node's name; the outermost is the rule's.
    pub name: String,
    args: Arguments,
    props: PropertyMap,
    children: Vec<Self>,
    #[serde(skip)]
    asked: Mark,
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
        let (args, props) = (Arguments::from(args), PropertyMap::from(props));
        Self { name: name.to_owned(), args, props, children, asked: Mark::default() }
    }

    /// Its arguments, in order.
    #[must_use]
    pub fn args(&self) -> &[Value] {
        self.args.values()
    }

    /// The nodes inside its braces.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        self.asked.set();
        &self.children
    }

    /// Its property `key`; what may be left out is an `Option`.
    ///
    /// # Errors
    ///
    /// When it is not a `T`, or not there and has to be.
    pub fn prop<T: DeserializeOwned>(&self, key: &str) -> Result<T, Refusal> {
        self.props.get(key).map_err(|fault| self.refuse(fault))
    }

    /// Its arguments, all of them text.
    ///
    /// # Errors
    ///
    /// When one is not.
    pub fn words(&self) -> Result<Vec<String>, Refusal> {
        self.args.texts().map_err(|fault| self.refuse(fault))
    }

    /// Its only argument.
    ///
    /// # Errors
    ///
    /// When there is none, more than one, or it is not text.
    pub fn word(&self) -> Result<String, Refusal> {
        self.args.text().map_err(|fault| self.refuse(fault))
    }

    /// Nothing, when all that is written was asked for: nothing is ignored in silence.
    ///
    /// # Errors
    ///
    /// With the first part of it, or of a node inside, that was not.
    pub fn spent(&self) -> Result<(), Refusal> {
        if let Some(value) = self.args.unread() {
            return Err(self.refuse(Fault::UnreadArgument(value.clone())));
        }
        if let Some(key) = self.props.unread() {
            return Err(self.refuse(Fault::UnreadProperty(key.to_owned())));
        }
        if let Some(child) = self.children.first().filter(|_| !self.asked.is_set()) {
            return Err(self.refuse(Fault::UnreadInside(child.name.clone())));
        }
        self.children.iter().try_for_each(Self::spent)
    }

    fn refuse(&self, fault: Fault) -> Refusal {
        Refusal::new(&self.name, fault)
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
        let refused = || config.spent().map_err(|refusal| refusal.to_string());
        assert!(refused().is_err_and(|error| error.contains("nothing inside")));
        let inner = &config.children()[0];
        assert!(refused().is_err_and(|error| error.contains("`inner` takes no argument")));
        assert_eq!(inner.word().ok().as_deref(), Some("x"));
        assert_eq!(refused(), Ok(()));
    }

    #[test]
    fn a_property_left_out_is_none_or_asked_for() {
        let config = Config::new("lines", Vec::new(), BTreeMap::new(), Vec::new());
        assert_eq!(config.prop::<Option<u32>>("max").ok(), Some(None));
        let refusal = config.prop::<u32>("max").map_err(|refusal| refusal.to_string());
        assert_eq!(refusal, Err("`lines` takes `max=`".to_owned()));
    }
}
