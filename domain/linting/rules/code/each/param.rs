use sdk::{Declaration, Refusal, Setting, Value, pattern::Subject};

/// What a declaration takes at one place: `param 1 name="conn" type="&mut Conn"`.
pub(crate) struct Param {
    /// Where: 1 is the first.
    at: usize,
    name: Option<String>,
    kind: Option<String>,
}

impl Param {
    pub(crate) fn read(setting: &Setting) -> Result<Self, Refusal> {
        let at = match setting.arguments() {
            [Value::Integer(at)] => usize::try_from(*at).ok().filter(|at| *at > 0),
            _ => None,
        };
        let at = at.ok_or("`param` takes its place: 1 is the first")?;
        Ok(Self { at, name: setting.property("name")?, kind: setting.property("type")? })
    }

    /// What is wrong with what `declaration` takes there.
    pub(crate) fn fails(&self, declaration: &Declaration) -> Option<String> {
        let Self { at, name, kind } = self;
        let mut wanted: Vec<String> = name.iter().map(|name| format!("`{name}`")).collect();
        wanted.extend(kind.iter().map(|kind| format!("a `{kind}`")));
        let like = |glob: &Option<String>, text: &str| {
            glob.as_ref().is_none_or(|glob| text.is_named(glob))
        };
        let param = declaration.signature.params.get(at - 1);
        let is = param.is_some_and(|param| {
            like(name, &param.name) && like(kind, param.type_.as_deref().unwrap_or_default())
        });
        (!is).then(|| {
            format!("parameter {at} of `{}` is not {}", declaration.symbol.name, wanted.join(", "))
        })
    }
}
