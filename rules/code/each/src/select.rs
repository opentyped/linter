use kit::{Config, Kind, Node, Result};
use serde::Deserialize;

use crate::pattern::Pattern;

/// Which declarations are meant: `"function" name="get_*" public=#true`.
pub(crate) struct Select {
    /// The kind's word, as written; `*` is any.
    pub(crate) kind: String,
    name: Option<Pattern>,
    not: Option<Pattern>,
    attribute: Option<String>,
    public: Option<bool>,
    /// The files it is in.
    path: Option<String>,
}

/// What is asked of how many are found, beside which.
pub(crate) struct Asked {
    pub(crate) min: Option<usize>,
    pub(crate) max: Option<usize>,
    pub(crate) hint: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Props {
    name: Option<String>,
    not: Option<String>,
    attribute: Option<String>,
    public: Option<bool>,
    path: Option<String>,
    min: Option<usize>,
    max: Option<usize>,
    hint: Option<String>,
}

impl Select {
    /// Reads the argument and the properties of `config`.
    pub(crate) fn read(config: &Config) -> Result<(Self, Asked)> {
        let kind = config.word()?;
        let odd = kind.split('|').find(|kind| *kind != "*" && !Kind::WORDS.contains(kind));
        if let Some(odd) = odd {
            return Err(format!("`{odd}` is no kind: {}", Kind::WORDS.join(", ")));
        }
        let Props { name, not, attribute, public, path, min, max, hint } = config.props()?;
        let pattern = |text: Option<String>| text.as_deref().map(Pattern::read).transpose();
        let select =
            Self { kind, name: pattern(name)?, not: pattern(not)?, attribute, public, path };
        Ok((select, Asked { min, max, hint }))
    }

    /// Whether `node` is meant, in the file called `file`, inside `within`.
    pub(crate) fn is(&self, node: &Node, file: &str, within: Option<&Node>) -> bool {
        let within = within.map_or(node.name.as_str(), |node| &node.name);
        let like = |pattern: &Pattern| word::matches(&pattern.fill(file, within), &node.name);
        word::matches(&self.kind, node.kind.word())
            && self.name.as_ref().is_none_or(like)
            && !self.not.as_ref().is_some_and(like)
            && self.public.is_none_or(|public| public == node.public)
            && self.path.as_ref().is_none_or(|glob| word::matches(glob, &node.path))
            && self.attribute.as_ref().is_none_or(|glob| has_attribute(node, glob))
    }

    /// What is meant, for a message about `file` and `within`.
    pub(crate) fn describe(&self, file: &str, within: &Node) -> String {
        let access = match self.public {
            Some(true) => "public ",
            Some(false) => "private ",
            None => "",
        };
        let written = |pattern: &Pattern| pattern.fill(file, &within.name);
        let name = self.name.as_ref().map(|name| format!(" named `{}`", written(name)));
        let attribute = self.attribute.as_ref().map(|glob| format!(" with `{glob}`"));
        [access, &self.kind, &name.unwrap_or_default(), &attribute.unwrap_or_default()].concat()
    }
}

/// Whether one of `node`'s attributes is `glob`, its arguments left out or not.
pub(crate) fn has_attribute(node: &Node, glob: &str) -> bool {
    node.attributes.iter().any(|attribute| {
        let name = attribute.split(['(', '=', ' ']).next().unwrap_or_default();
        word::matches(glob, name) || word::matches(glob, attribute)
    })
}
