use crate::{
    line::Line, module::Module, name::Name, node::Node, permission::Permission, refusal::Refusal,
    source::Source, word::Word,
};

/// What judges checks: the name they call it by, where its module is, and what it may run.
#[derive(Clone, Debug)]
pub struct Rule {
    name: Name,
    source: Source,
    permissions: Vec<Permission>,
}

impl Rule {
    /// What `node`, a `rule` line, declares.
    ///
    /// # Errors
    ///
    /// When it is not two texts, the first a word of the spec, or has a property or a line inside but `run`.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let texts = node.texts()?.try_into().ok();
        let [name, source]: [&str; 2] =
            texts.ok_or_else(|| node.refuse("rule \"<name>\" \"<url>\""))?;
        if Word::of(name).is_some() {
            return Err(node.refuse(format!("`{name}` is the spec's own word")));
        }
        node.properties_only(&[])?;
        let permissions =
            node.inside().into_iter().map(Self::run).collect::<Result<Vec<_>, _>>()?;
        let (name, source) = (Name::from(name), Source::new(source, node.line()));
        Ok(Self { name, source, permissions: permissions.concat() })
    }

    /// The permissions of `node`, a `run` line inside a rule.
    fn run(node: Node) -> Result<Vec<Permission>, Refusal> {
        if node.word() != "run" {
            return Err(
                node.refuse(format!("a rule may only be allowed to `run`, not `{}`", node.word()))
            );
        }
        let permissions = node.texts()?.into_iter().map(Permission::read);
        let permissions = permissions.collect::<Option<Vec<_>>>().filter(|all| !all.is_empty());
        let permissions =
            permissions.ok_or_else(|| node.refuse("`run` takes the commands the rule may run"))?;
        node.only(&[])?;
        Ok(permissions)
    }

    /// What checks call it.
    #[must_use]
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// Where its module is.
    #[must_use]
    pub fn source(&self) -> &Source {
        &self.source
    }

    /// What it may run.
    #[must_use]
    pub fn permissions(&self) -> &[Permission] {
        &self.permissions
    }

    /// It as a module the spec names.
    #[must_use]
    pub fn module(&self) -> Module<'_> {
        Module::Rule(self.name.as_str(), self.source.as_str())
    }

    /// Its line in the spec, where its source is written.
    #[must_use]
    pub fn line(&self) -> Line {
        self.source.line()
    }
}
