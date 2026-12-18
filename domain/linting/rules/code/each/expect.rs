use sdk::{Area, Declaration, Refusal, Repository, Setting, Value, name::Bearer};

use crate::{
    name::Name,
    param::Param,
    select::{Select, has_attribute},
};

/// One thing expected of a declaration.
pub(crate) enum Expect {
    /// `name "get_*|find_*" not="*_impl" case="snake" words=3`
    Name(Name),
    /// `param 1 name="conn" type="&mut Conn"`
    Param(Param),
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
}

impl Expect {
    pub(crate) fn read(
        setting: &Setting,
        area: &Area,
        repository: &Repository,
    ) -> Result<Self, Refusal> {
        Ok(match setting.name() {
            "has" => Self::has(setting, area, repository)?,
            "name" => Self::Name(Name::read(setting)?),
            "param" => Self::Param(Param::read(setting)?),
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

    fn has(setting: &Setting, area: &Area, repository: &Repository) -> Result<Self, Refusal> {
        let select = Select::inner(setting, area, repository)?;
        let (min, max): (Option<usize>, Option<usize>) =
            (setting.property("min")?, setting.property("max")?);
        // With neither `min=` nor `max=`, `has` asks for one at least.
        let min = min.unwrap_or_else(|| usize::from(max.is_none()));
        Ok(Self::Has { select, min, max, hint: setting.property("hint")? })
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
            Self::Name(name) => name.fails(declaration, file),
            Self::Param(param) => param.fails(declaration),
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
                (!returns.is_named(glob)).then(|| format!("{what} does not return `{glob}`"))
            }
            Self::Avoids(globs) => {
                let taken =
                    declaration.signature.params.iter().filter_map(|param| param.type_.as_deref());
                let mut all = taken.chain(declaration.signature.returns.as_deref());
                let is = |kind: &&str| globs.iter().any(|glob| kind.is_named(glob));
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
        }
    }
}
