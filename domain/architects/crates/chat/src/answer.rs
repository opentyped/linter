use anyhow::{Context as _, Result, bail};
use serde::Deserialize;
use serde_json::{Map, Value};

/// What was said next.
#[derive(Debug)]
pub struct Answer {
    /// All of it, to be sent back as it is: some have more in it than is read here.
    pub message: Value,
    /// Its words.
    pub text: String,
    /// The tools it wants called.
    pub calls: Vec<Call>,
    /// How many tokens that took, what was sent included.
    pub tokens: u64,
}

/// A tool that is to be called.
#[derive(Debug)]
pub struct Call {
    /// What its answer is known by.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// What it is given; why not, when that does not read.
    pub arguments: Result<Map<String, Value>, String>,
}

#[derive(Deserialize)]
struct Said {
    #[serde(default)]
    choices: Vec<Choice>,
    usage: Option<Usage>,
    /// Some say so with a status that is well.
    error: Option<Value>,
}

#[derive(Deserialize)]
struct Choice {
    message: Value,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    total_tokens: u64,
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
    tool_calls: Option<Vec<Wanted>>,
}

#[derive(Deserialize)]
struct Wanted {
    id: String,
    function: Function,
}

#[derive(Deserialize)]
struct Function {
    name: String,
    /// JSON, as text.
    arguments: String,
}

impl Answer {
    /// Reads what an endpoint sent.
    pub(crate) fn read(text: &[u8]) -> Result<Self> {
        let said: Said = serde_json::from_slice(text).context("it answers something else")?;
        if let Some(error) = said.error {
            bail!(
                "it says: {}",
                error["message"].as_str().map_or_else(|| error.to_string(), str::to_owned)
            );
        }
        let choice = said.choices.into_iter().next().context("it says nothing")?;
        if choice.finish_reason.as_deref() == Some("length") {
            bail!("the answer was cut: there is no room for more");
        }
        let Message { content, tool_calls } = serde_json::from_value(choice.message.clone())?;
        let call = |Wanted { id, function: Function { name, arguments } }| {
            // One that takes nothing may be given nothing.
            let given = if arguments.trim().is_empty() { "{}" } else { &arguments };
            let arguments = serde_json::from_str(given)
                .map_err(|error| format!("this is no JSON object: {error}"));
            Call { id, name, arguments }
        };
        Ok(Self {
            message: choice.message,
            text: content.unwrap_or_default(),
            calls: tool_calls.into_iter().flatten().map(call).collect(),
            tokens: said.usage.map_or(0, |usage| usage.total_tokens),
        })
    }
}
