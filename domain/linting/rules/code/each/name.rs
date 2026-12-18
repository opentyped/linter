use sdk::{Declaration, Refusal, Setting, pattern::Subject};
use text::Case;

use crate::pattern::Pattern;

/// What a declaration is to be called: `name "get_*|find_*" not="*_impl" case="snake" words=3`.
pub(crate) struct Name {
    globs: Vec<Pattern>,
    not: Option<Pattern>,
    case: Option<Case>,
    words: Option<usize>,
}

impl Name {
    pub(crate) fn read(setting: &Setting) -> Result<Self, Refusal> {
        let (not, case): (Option<Pattern>, Option<Case>) =
            (setting.property("not")?, setting.property("case")?);
        let globs = setting.texts()?;
        let words: Option<usize> = setting.property("words")?;
        if globs.is_empty() && not.is_none() && case.is_none() && words.is_none() {
            return Err("`name` says nothing of what a name is to be".into());
        }
        let globs = globs.iter().map(|glob| glob.parse()).collect::<Result<_, _>>()?;
        Ok(Self { globs, not, case, words })
    }

    /// What is wrong with how `declaration`, in the file called `file`, is called.
    pub(crate) fn fails(&self, declaration: &Declaration, file: &str) -> Option<String> {
        let name = &declaration.symbol.name;
        let what = format!("`{name}` is {}", one(declaration));
        let like = |glob: &Pattern| name.is_named(&glob.fill(file, name));
        if !self.globs.is_empty() && !self.globs.iter().any(like) {
            let globs: Vec<&str> = self.globs.iter().map(Pattern::text).collect();
            return Some(format!("{what} not named `{}`", globs.join("|")));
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
