use sdk::{Declaration, Refusal, Setting, name::Bearer};
use text::Case;

use crate::template::Template;

/// What a declaration is to be called: `name "get_*|find_*" not="*_impl" case="snake" words=3`.
pub(crate) struct Name {
    templates: Vec<Template>,
    not: Option<Template>,
    case: Option<Case>,
    words: Option<usize>,
}

impl Name {
    pub(crate) fn read(setting: &Setting) -> Result<Self, Refusal> {
        let (not, case): (Option<Template>, Option<Case>) =
            (setting.property("not")?, setting.property("case")?);
        let texts = setting.texts()?;
        let words: Option<usize> = setting.property("words")?;
        if texts.is_empty() && not.is_none() && case.is_none() && words.is_none() {
            return Err("`name` says nothing of what a name is to be".into());
        }
        let templates = texts.iter().map(|text| text.parse()).collect::<Result<_, _>>()?;
        Ok(Self { templates, not, case, words })
    }

    /// What is wrong with how `declaration`, in the file called `file`, is called.
    pub(crate) fn fails(&self, declaration: &Declaration, file: &str) -> Option<String> {
        let name = &declaration.symbol.name;
        let what = format!("`{name}` is {}", one(declaration));
        let like = |template: &Template| name.is_named(&template.fill(file, name));
        if !self.templates.is_empty() && !self.templates.iter().any(like) {
            let templates: Vec<&str> = self.templates.iter().map(Template::text).collect();
            return Some(format!("{what} not named `{}`", templates.join("|")));
        }
        if let Some(not) = self.not.as_ref().filter(|not| like(not)) {
            return Some(format!("{what} named `{}`", not.text()));
        }
        if let Some(case) = self.case.filter(|case| !case.holds(name)) {
            return Some(format!("{what} not named `{}`", case.write(name)));
        }
        let count = text::words(name).len();
        let words = self.words.filter(|words| count > *words)?;
        Some(format!("{what} named with {count} words, more than {words}"))
    }
}

/// `a function`, `an enum`.
fn one(declaration: &Declaration) -> String {
    let word = declaration.symbol.kind.to_string();
    let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    format!("{article} {word}")
}
