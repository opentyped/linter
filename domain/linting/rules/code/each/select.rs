use sdk::{Config, Declaration, Kinds, Place, Refusal, Repository};

use crate::pattern::Pattern;

/// Which declarations are meant: `"function" name="get_*" public=#true`.
pub(crate) struct Select {
    /// The kinds it is of; `*` is any.
    pub(crate) kinds: Kinds,
    name: Option<Pattern>,
    not: Option<Pattern>,
    attribute: Option<String>,
    public: Option<bool>,
    /// The files it is in.
    pub(crate) path: Option<String>,
}

/// What is asked of how many are found, beside which.
pub(crate) struct Asked {
    pub(crate) min: Option<usize>,
    pub(crate) max: Option<usize>,
    pub(crate) hint: Option<String>,
}

impl Select {
    /// Reads the argument and the properties of `config`.
    pub(crate) fn read(
        config: &Config,
        place: &Place,
        repository: &Repository,
    ) -> Result<(Self, Asked), Refusal> {
        let word = config.text()?;
        // `*` is any, and so of whatever language.
        let kinds = if word == "*" {
            Kinds::any()
        } else {
            let kinds = word.parse()?;
            repository.languages().admit(&kinds, place)?;
            kinds
        };
        let pattern = |key| {
            let text: Option<String> = config.prop(key)?;
            text.as_deref().map(Pattern::read).transpose()
        };
        let select = Self {
            kinds,
            name: pattern("name")?,
            not: pattern("not")?,
            attribute: config.prop("attribute")?,
            public: config.prop("public")?,
            path: config.prop("path")?,
        };
        let (min, max) = (config.prop("min")?, config.prop("max")?);
        Ok((select, Asked { min, max, hint: config.prop("hint")? }))
    }

    /// The same, of what is inside something, and so in the file of that.
    pub(crate) fn inner(
        config: &Config,
        place: &Place,
        repository: &Repository,
    ) -> Result<(Self, Asked), Refusal> {
        let (select, asked) = Self::read(config, place, repository)?;
        if select.path.is_some() {
            return Err("`path=` is for the outermost `each`".into());
        }
        Ok((select, asked))
    }

    /// Whether `declaration` is meant, in the file called `file`, inside `within`.
    pub(crate) fn is(
        &self,
        declaration: &Declaration,
        file: &str,
        within: Option<&Declaration>,
    ) -> bool {
        let within =
            within.map_or(declaration.symbol.name.as_str(), |declaration| &declaration.symbol.name);
        let like = |pattern: &Pattern| {
            word::matches(&pattern.fill(file, within), &declaration.symbol.name)
        };
        self.kinds.has(declaration.symbol.kind)
            && self.name.as_ref().is_none_or(like)
            && !self.not.as_ref().is_some_and(like)
            && self.public.is_none_or(|public| public == declaration.public)
            && self.attribute.as_ref().is_none_or(|glob| has_attribute(declaration, glob))
    }

    /// What is meant, for a message about `file` and `within`.
    pub(crate) fn describe(&self, file: &str, within: &Declaration) -> String {
        let access = match self.public {
            Some(true) => "public ",
            Some(false) => "private ",
            None => "",
        };
        let written = |pattern: &Pattern| pattern.fill(file, &within.symbol.name);
        let name = self.name.as_ref().map(|name| format!(" named `{}`", written(name)));
        let attribute = self.attribute.as_ref().map(|glob| format!(" with `{glob}`"));
        [access, &self.kinds.to_string(), &name.unwrap_or_default(), &attribute.unwrap_or_default()]
            .concat()
    }
}

/// Whether one of `declaration`'s attributes is `glob`, its arguments left out or not.
pub(crate) fn has_attribute(declaration: &Declaration, glob: &str) -> bool {
    declaration.signature.attributes.iter().any(|attribute| {
        let name = attribute.split(['(', '=', ' ']).next().unwrap_or_default();
        word::matches(glob, name) || word::matches(glob, attribute)
    })
}
