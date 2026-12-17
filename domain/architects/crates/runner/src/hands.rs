use std::{fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use source::Folder;
use team::Architect;
use tool::{Tool, Toolbox};

/// How many letters an answer has at most: what is longer is not read either, and is paid for.
const MOST: usize = 40_000;

/// What can be done with files.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Touch {
    /// Read a file, each line with its number.
    Read {
        /// Its path from the root.
        path: String,
        /// The first line, from 1.
        from: Option<u32>,
        /// The last.
        to: Option<u32>,
    },
    /// Write a file whole: a new one, or in the place of what is there.
    Write {
        /// Its path from the root.
        path: String,
        /// All that is in it then.
        text: String,
    },
    /// Replace a part of a file, which has to be in it once.
    Replace {
        /// Its path from the root.
        path: String,
        /// What is there.
        old: String,
        /// What is there then.
        new: String,
    },
}

/// What an architect can do: with its tools, and with the files that are its own.
pub(crate) struct Hands<'a> {
    toolbox: &'a Toolbox,
    folder: &'a Folder,
    architect: &'a Architect,
    tools: Vec<Tool>,
}

impl<'a> Hands<'a> {
    /// Those of `architect`.
    pub(crate) fn of(
        architect: &'a Architect,
        toolbox: &'a Toolbox,
        folder: &'a Folder,
    ) -> Result<Self> {
        let all = toolbox.tools();
        let wanted = &architect.definition.tools;
        for name in wanted {
            let there = all.iter().any(|tool| tool.name == *name);
            ensure!(
                there,
                "`{}` has a tool `{name}`, and there is none",
                architect.definition.name
            );
        }
        let changes = !architect.definition.writes.is_empty();
        let touch = Tool::of::<Touch>().into_iter().filter(|tool| changes || tool.name == "read");
        let tools = all.into_iter().filter(|tool| wanted.contains(&tool.name)).chain(touch);
        Ok(Self { toolbox, folder, architect, tools: tools.collect() })
    }

    /// Its tools, as an endpoint is told of them.
    pub(crate) fn tools(&self) -> Vec<Value> {
        self.tools.iter().map(Tool::function).collect()
    }

    /// What the tool called `name` answers; what went wrong is an answer too.
    pub(crate) fn call(&self, name: &str, arguments: Map<String, Value>) -> String {
        let answer = self.done(name, arguments);
        let answer = answer.unwrap_or_else(|error| format!("that did not work: {error:#}"));
        if answer.len() <= MOST {
            return answer;
        }
        let end = (0..=MOST).rev().find(|at| answer.is_char_boundary(*at)).unwrap_or_default();
        format!("{}\n… and {} letters more: ask for less", &answer[..end], answer.len() - end)
    }

    fn done(&self, name: &str, mut arguments: Map<String, Value>) -> Result<String> {
        ensure!(self.tools.iter().any(|tool| tool.name == name), "`{name}` is no tool of yours");
        if Tool::of::<Touch>().iter().any(|tool| tool.name == name) {
            return self.touch(&serde_json::from_value(json!({ name: arguments }))?);
        }
        if name == "note" {
            // Who says it is not for who says it to choose.
            arguments.insert("by".to_owned(), json!(self.architect.definition.name));
        }
        self.toolbox.call(name, arguments)
    }

    fn touch(&self, touch: &Touch) -> Result<String> {
        match touch {
            Touch::Read { path, from, to } => {
                let path = self.folder.existing(path)?;
                let from = from.unwrap_or(1).max(1);
                self.folder.numbered(&path, (from, to.unwrap_or(u32::MAX).max(from)))
            }
            Touch::Write { path, text } => {
                let full = self.own(path)?;
                fs::create_dir_all(full.parent().context("it has no directory")?)?;
                fs::write(&full, text).with_context(|| path.clone())?;
                Ok(format!("{path} is written"))
            }
            Touch::Replace { path, old, new } => {
                let full = self.own(path)?;
                let text = fs::read_to_string(&full).with_context(|| path.clone())?;
                let times = text.matches(old.as_str()).count();
                ensure!(times == 1, "that is in {path} {times} times, and not once");
                fs::write(&full, text.replacen(old.as_str(), new, 1))
                    .with_context(|| path.clone())?;
                Ok(format!("{path} is changed"))
            }
        }
    }

    /// Where the file at `path` is, when it is one it may change. What a link leads to may be another's.
    fn own(&self, path: &str) -> Result<std::path::PathBuf> {
        let path = self.folder.path(path)?;
        let own = &self.architect.definition.writes;
        ensure!(
            self.architect.may_write(&path),
            "you may change {}, and not {path}",
            own.join(", ")
        );
        let full = self.folder.root.join(&path);
        let links = full.ancestors().take_while(|above| *above != self.folder.root);
        ensure!(!links.into_iter().any(Path::is_symlink), "{path} leads elsewhere");
        Ok(full)
    }
}
