use sdk::{Area, Declaration, Refusal, Repository, Setting, declaration::Kinds, name::Bearer};

use crate::template::Template;

/// Which declarations are meant: `"function" name="get_*" public=#true`.
pub(crate) struct Select {
    /// The kinds it is of; `*` is any.
    pub(crate) kinds: Kinds,
    name: Option<Template>,
    not: Option<Template>,
    attribute: Option<String>,
    public: Option<bool>,
    /// The files it is in.
    pub(crate) path: Option<String>,
}

impl Select {
    /// Reads the argument of `setting`, and the properties that say which.
    pub(crate) fn read(
        setting: &Setting,
        area: &Area,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        let word = setting.argument()?;
        // `*` is any, and so of whatever language.
        let kinds = if word == "*" {
            Kinds::any()
        } else {
            let kinds = word.parse()?;
            repository.languages().admit(&kinds, area)?;
            kinds
        };
        Ok(Self {
            kinds,
            name: setting.property("name")?,
            not: setting.property("not")?,
            attribute: setting.property("attribute")?,
            public: setting.property("public")?,
            path: setting.property("path")?,
        })
    }

    /// The same, of what is inside something, and so in the file of that.
    pub(crate) fn inner(
        setting: &Setting,
        area: &Area,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        let select = Self::read(setting, area, repository)?;
        if select.path.is_some() {
            return Err("`path=` is for the outermost `each`".into());
        }
        Ok(select)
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
        let like =
            |template: &Template| declaration.symbol.name.is_named(&template.fill(file, within));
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
        let written = |template: &Template| template.fill(file, &within.symbol.name);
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
        name.is_named(glob) || attribute.is_named(glob)
    })
}
