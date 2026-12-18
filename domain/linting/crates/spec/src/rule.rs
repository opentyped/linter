use crate::{
    command::Command, line::Line, location::Location, module::Module, name::Name, node::Node,
    refusal::Refusal, word::Word,
};

/// What judges checks: the name they call it by, where its module is, and the commands it may run.
#[derive(Clone, Debug)]
pub struct Rule {
    name: Name,
    location: Location,
    commands: Vec<Command>,
    line: Line,
}

impl Rule {
    /// What `node`, a `rule` line, declares.
    ///
    /// # Errors
    ///
    /// When it is not two texts, the first a word of the spec, or has a property or a line inside but `run`.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let texts = node.texts()?.try_into().ok();
        let [name, location]: [&str; 2] =
            texts.ok_or_else(|| node.refuse("rule \"<name>\" \"<url>\""))?;
        if Word::of(name).is_some() {
            return Err(node.refuse(format!("`{name}` is the spec's own word")));
        }
        node.properties_only(&[])?;
        let commands = node.inside().into_iter().map(Self::run).collect::<Result<Vec<_>, _>>()?;
        let (name, location) = (Name::from(name), Location::from(location));
        Ok(Self { name, location, commands: commands.concat(), line: node.line() })
    }

    /// The commands of `node`, a `run` line inside a rule.
    fn run(node: Node) -> Result<Vec<Command>, Refusal> {
        if node.word() != "run" {
            return Err(
                node.refuse(format!("a rule may only be allowed to `run`, not `{}`", node.word()))
            );
        }
        let commands = node.texts()?.into_iter().map(Command::read).collect::<Option<Vec<_>>>();
        let commands = commands.filter(|commands| !commands.is_empty());
        let commands =
            commands.ok_or_else(|| node.refuse("`run` takes the commands the rule may run"))?;
        node.only(&[])?;
        Ok(commands)
    }

    /// What checks call it.
    #[must_use]
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// Where its module is.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// The commands it may run.
    #[must_use]
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// It as a module the spec names.
    #[must_use]
    pub fn module(&self) -> Module<'_> {
        Module::Rule(self.name.as_str(), self.location.as_str())
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}
