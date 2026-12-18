use sdk::{File, Finding, Modules, Place, Refusal, Setting};

/// How large what is in a circle is: a file, an instance of the layer, or a module a path names.
pub(crate) enum Grain {
    Files,
    /// Of the layer this deep.
    Instances(usize),
    Modules(Modules),
}

impl Grain {
    /// The one the line says, at `place`.
    pub(crate) fn read(setting: &Setting, place: &Place) -> Result<Self, Refusal> {
        let mut texts = setting.texts()?.into_iter();
        let grain = texts.next().unwrap_or_default();
        let paths: Vec<String> = texts.collect();
        let depth = place.layer.depth();
        match (grain.as_str(), paths.is_empty()) {
            ("files", true) => Ok(Self::Files),
            ("instances", true) if depth == 0 => Err("only a layer has instances".into()),
            ("instances", true) => Ok(Self::Instances(depth)),
            ("modules", false) => Modules::try_from(paths).map(Self::Modules),
            ("modules", true) => Err("`cycles \"modules\"` names them: \"src/*\"".into()),
            _ => {
                Err("`cycles` is of \"files\", of \"instances\", or of \"modules\" and their paths"
                    .into())
            }
        }
    }

    /// What `file` is counted as: nothing for one that is in no module named.
    pub(crate) fn of(&self, file: &File) -> Option<String> {
        match self {
            Self::Files => Some(file.unit()),
            Self::Instances(depth) => {
                let instance = file.instances.get(depth - 1);
                Some(instance.map_or_else(|| file.unit(), |instance| instance.path.to_string()))
            }
            Self::Modules(modules) => modules.of(file).map(|module| module.to_string()),
        }
    }

    /// What is wrong with the spec, of `files`: each path that names no module of them.
    pub(crate) fn faults(&self, files: &[File]) -> Vec<Finding> {
        match self {
            Self::Modules(modules) => modules.faults(files),
            Self::Files | Self::Instances(_) => Vec::new(),
        }
    }
}
