// linter:allow-file cycles -- an `each` is one of the things an `each` expects
use sdk::{Declaration, Place, Refusal, Repository, Setting, Value};
use word::Case;

use crate::{
    pattern::Pattern,
    requirement::Requirement,
    select::{Asked, Select, has_attribute},
};

/// One thing expected of a declaration.
pub(crate) enum Expect {
    /// `name "get_*|find_*" not="*_impl" case="snake" words=3`
    Name { globs: Vec<Pattern>, not: Option<Pattern>, case: Option<Case>, words: Option<usize> },
    /// `param 1 name="conn" type="&mut Conn"`
    Param { at: usize, name: Option<String>, kind: Option<String> },
    /// `params max=5`
    Params { max: usize },
    /// `returns "Result<*"`
    Returns(String),
    /// `avoids "(*" "&[[]String]"`: no type it takes or returns is so.
    Avoids(Vec<String>),
    /// `attribute "must_use"`
    Attribute(String),
    /// `lines max=50`
    Lines { max: u32 },
    /// `public #true`
    Public(bool),
    /// `has "method" name="new" min=1 max=1`: how many are directly inside it.
    Has { select: Select, min: usize, max: Option<usize>, hint: Option<String> },
    /// `each "function" { … }`: what those directly inside it look like.
    Requirement(Requirement),
}

impl Expect {
    pub(crate) fn read(
        setting: &Setting,
        place: &Place,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        Ok(match setting.name() {
            "each" => Self::Requirement(Requirement::inner(setting, place, repository)?),
            "has" => Self::has(setting, place, repository)?,
            "name" => Self::name(setting)?,
            "param" => {
                let at = match setting.arguments() {
                    [Value::Integer(at)] => usize::try_from(*at).ok().filter(|at| *at > 0),
                    _ => None,
                };
                let at = at.ok_or("`param` takes its place: 1 is the first")?;
                Self::Param { at, name: setting.property("name")?, kind: setting.property("type")? }
            }
            "params" => Self::Params { max: setting.property("max")? },
            "lines" => Self::Lines { max: setting.property("max")? },
            "returns" => Self::Returns(setting.argument()?),
            "avoids" => Self::Avoids(setting.texts()?),
            "attribute" => Self::Attribute(setting.argument()?),
            "public" => match setting.arguments() {
                [Value::Flag(public)] => Self::Public(*public),
                _ => return Err("`public` takes #true or #false".into()),
            },
            other => {
                return Err(
                    format!("`{other}` is nothing a declaration can be expected to be").into()
                );
            }
        })
    }

    fn name(setting: &Setting) -> Result<Self, Refusal> {
        let (not, case): (Option<Pattern>, Option<Case>) =
            (setting.property("not")?, setting.property("case")?);
        let globs = setting.texts()?;
        let words: Option<usize> = setting.property("words")?;
        if globs.is_empty() && not.is_none() && case.is_none() && words.is_none() {
            return Err("`name` says nothing of what a name is to be".into());
        }
        Ok(Self::Name {
            globs: globs.iter().map(|glob| glob.parse()).collect::<Result<_, _>>()?,
            not,
            case,
            words,
        })
    }

    fn has(setting: &Setting, place: &Place, repository: &Repository) -> Result<Self, Refusal> {
        let (select, Asked { min, max, hint }) = Select::inner(setting, place, repository)?;

        Ok(Self::Has { select, min: min.unwrap_or_else(|| usize::from(max.is_none())), max, hint })
    }

    /// What to do when it is not so, in the spec's words.
    pub(crate) fn hint(&self) -> Option<&String> {
        if let Self::Has { hint, .. } = self { hint.as_ref() } else { None }
    }

    /// What is wrong with `declaration`, in the file called `file`.
    pub(crate) fn fails(
        &self,
        repository: &Repository,
        file: &str,
        declaration: &Declaration,
    ) -> Option<String> {
        let what = format!("`{}`", declaration.symbol.name);
        match self {
            Self::Name { .. } => self.misnamed(declaration, file),
            Self::Param { .. } => self.wrong(declaration),
            Self::Params { max } => {
                let count = declaration.signature.params.len();
                (count > *max).then(|| format!("{what} takes {count} parameters, more than {max}"))
            }
            Self::Lines { max } => {
                let lines = declaration.span.lines;
                (lines > *max).then(|| format!("{what} is {lines} lines, more than {max}"))
            }
            Self::Returns(glob) => {
                let returns = declaration.signature.returns.as_deref().unwrap_or_default();
                (!word::matches(glob, returns)).then(|| format!("{what} does not return `{glob}`"))
            }
            Self::Avoids(globs) => {
                let taken =
                    declaration.signature.params.iter().filter_map(|param| param.type_.as_deref());
                let mut all = taken.chain(declaration.signature.returns.as_deref());
                let is = |kind: &&str| globs.iter().any(|glob| word::matches(glob, kind));
                all.find(is)
                    .map(|kind| format!("{what} says `{kind}`, which says nothing of what it is"))
            }
            Self::Attribute(glob) => {
                (!has_attribute(declaration, glob)).then(|| format!("{what} has no `{glob}`"))
            }
            Self::Public(public) => (*public != declaration.public).then(|| {
                format!("{what} is {}public", if declaration.public { "" } else { "not " })
            }),
            Self::Has { select, min, max, .. } => {
                let inside = repository.members(declaration);
                let meant = |inner: &&Declaration| select.is(inner, file, Some(declaration));
                let count = inside.iter().filter(meant).count();
                let wanted = select.describe(file, declaration);
                if count < *min {
                    return Some(format!("{what} has {count} {wanted}, fewer than {min}"));
                }
                let max = max.filter(|max| count > *max)?;
                Some(format!("{what} has {count} {wanted}, more than {max}"))
            }
            Self::Requirement(_) => None,
        }
    }

    fn wrong(&self, declaration: &Declaration) -> Option<String> {
        let Self::Param { at, name, kind } = self else { return None };
        let mut wanted: Vec<String> = name.iter().map(|name| format!("`{name}`")).collect();
        wanted.extend(kind.iter().map(|kind| format!("a `{kind}`")));
        let like = |glob: &Option<String>, text: &str| {
            glob.as_ref().is_none_or(|glob| word::matches(glob, text))
        };
        let param = declaration.signature.params.get(at - 1);
        let is = param.is_some_and(|param| {
            like(name, &param.name) && like(kind, param.type_.as_deref().unwrap_or_default())
        });
        (!is).then(|| {
            format!("parameter {at} of `{}` is not {}", declaration.symbol.name, wanted.join(", "))
        })
    }

    fn misnamed(&self, declaration: &Declaration, file: &str) -> Option<String> {
        let Self::Name { globs, not, case, words } = self else { return None };
        let name = &declaration.symbol.name;
        let what = format!("`{name}` is {}", one(declaration));
        let like = |glob: &Pattern| word::matches(&glob.fill(file, name), name);
        if !globs.is_empty() && !globs.iter().any(like) {
            let globs: Vec<&str> = globs.iter().map(Pattern::text).collect();
            return Some(format!("{what} not named `{}`", globs.join("|")));
        }
        if let Some(not) = not.as_ref().filter(|not| like(not)) {
            return Some(format!("{what} named `{}`", not.text()));
        }
        if let Some(case) = case.filter(|case| !case.is(name)) {
            return Some(format!("{what} not named `{}`", case.of(name)));
        }
        let count = word::split(name).len();
        let words = words.filter(|words| count > *words)?;
        Some(format!("{what} named with {count} words, more than {words}"))
    }
}

/// `a function`, `an enum`.
fn one(declaration: &Declaration) -> String {
    let word = declaration.symbol.kind.to_string();
    let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    format!("{article} {word}")
}
