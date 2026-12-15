//! The same commands for agents, over the Model Context Protocol: one JSON-RPC message on
//! each line of standard input and output.

use std::{
    io::{BufRead as _, stdin},
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result, bail, ensure};
use host::Programs;
use repo::Repo;
use serde_json::{Value, json};

use crate::{graph::Ask, offer, outline, output, overview, place, search};

/// The one tool that is about no repository.
const CATALOG: &str = "catalog";

/// The protocol's version these messages are of.
const VERSION: &str = "2025-06-18";

/// What an agent is told of all this before it asks for anything.
const ABOUT: &str = "\
`linter` holds a repository to the architecture its `arch.spec` writes down: which layers there are, \
what each may use, what code and files look like. It reads code as a graph.

Where there is an `arch.spec`: `overview` is the whole project, and `outline` a folder in signatures: \
read those before files. `search` finds code by what it does, and `like` what does the same already: \
ask before you write it again. `may be used by` is by name alone: look before you rely on it. Call \
`place` before you add or move a file, `find` and `show` rather \
than searching text, and `check` with the files you changed before you are done. Fix the code; change \
the spec only when the person asks for that.

Where there is none, and the person wants structure held: `describe` with `arch.spec` says how one is \
written, `init` writes one to begin with, `catalog` lists every rule, `describe` gives one whole and \
`add` takes it in. Propose the layers to the person before you write them. After each change of the \
spec, `lock`.";

/// Answers until the input ends, of the repository `directory` is in; without one, each question
/// has to say which. It is opened for each: the code and the spec change between them.
pub(crate) fn serve(directory: Option<&Path>, cache: &Path) -> Result<()> {
    for line in stdin().lock().lines() {
        let message: Value = match serde_json::from_str(&line?) {
            Ok(message) => message,
            Err(error) => {
                reply(&Value::Null, &failure(-32700, &error.to_string()));
                continue;
            }
        };
        // Without an id it is a notification: nothing is answered.
        let Some(id) = message.get("id") else { continue };
        let answer = match message["method"].as_str().unwrap_or_default() {
            "initialize" => success(&json!({
                "protocolVersion": VERSION,
                "capabilities": { "tools": {} },
                "instructions": ABOUT,
                // linter:allow once -- what builds the program has it from the same place
                "serverInfo": { "name": "linter", "version": env!("CARGO_PKG_VERSION") },
            })),
            "ping" => success(&json!({})),
            "tools/list" => success(&json!({ "tools": tools(directory.is_none()) })),
            "tools/call" => success(&call(directory, cache, &message["params"])),
            other => failure(-32601, &format!("no method `{other}`")),
        };
        reply(id, &answer);
    }
    Ok(())
}

fn reply(id: &Value, answer: &Value) {
    let mut reply = answer.clone();
    reply["jsonrpc"] = json!("2.0");
    reply["id"] = id.clone();
    output::line(&reply.to_string());
}

fn success(result: &Value) -> Value {
    json!({ "result": result })
}

fn failure(code: i32, message: &str) -> Value {
    json!({ "error": { "code": code, "message": message } })
}

/// What a question can say of where it is asked.
const DIRECTORY: &str = "directory";

/// Every tool; whether each has to be `told` where the repository is.
fn tools(told: bool) -> Value {
    let mut tools = [looks(), offers()].concat();
    for tool in tools.iter_mut().filter(|tool| tool["name"] != CATALOG) {
        let schema = &mut tool["inputSchema"];
        schema["properties"][DIRECTORY] = json!({
            "type": "string",
            "description": "The repository, or a directory in it: an absolute path",
        });
        if let Some(required) = schema["required"].as_array_mut().filter(|_| told) {
            required.push(json!(DIRECTORY));
        }
    }
    Value::Array(tools)
}

/// The directory `arguments` say, which is no longer in them; or else `directory`.
fn located(directory: Option<&Path>, arguments: &mut Value) -> Result<PathBuf> {
    let said = arguments.as_object_mut().and_then(|all| all.remove(DIRECTORY));
    let Some(said) = said else {
        let here = directory.context("which repository? `directory` is its absolute path")?;
        return Ok(here.to_owned());
    };
    let said = PathBuf::from(said.as_str().context("`directory` is a path")?);
    ensure!(said.is_absolute(), "`{}` is not an absolute path", said.display());
    Ok(said)
}

fn tool(name: &str, description: &str, properties: &Value, required: &[&str]) -> Value {
    let schema = json!({ "type": "object", "properties": properties, "required": required });
    json!({ "name": name, "description": description, "inputSchema": schema })
}

/// What can be asked of the repository.
fn looks() -> Vec<Value> {
    let text = json!({ "type": "string" });
    vec![
        tool(
            "place",
            "Before writing or moving a file: the layers it is in, what it may use there, and \
             every rule it is held to. The file need not exist",
            &json!({ "path": text }),
            &["path"],
        ),
        tool(
            "overview",
            "Call it first: the whole project at once, as its layers, what each is for, how large it is \
             and what it uses",
            &json!({}),
            &[],
        ),
        outline_tool(),
        search_tool(),
        like_tool(),
        tool(
            "check",
            "After changing files: what in them is not as arch.spec says, and how to fix it. \
             `unasked` are the rules that run programs of the repository, as its linters",
            &json!({
                "paths": {
                    "type": "array", "items": text,
                    "description": "Files or directories. All of it without them",
                },
                "run": {
                    "type": "boolean",
                    "description": "Ask those too: where the person trusts the repository",
                },
            }),
            &[],
        ),
        tool(
            "find",
            "Declarations by name: words in any order, or a glob",
            &json!({ "query": text, "max": { "type": "integer" } }),
            &["query"],
        ),
        tool(
            "show",
            "What a file or declaration names, and every place that names it, to the line",
            &json!({ "name": { "type": "string", "description": "A path, a name, or path:name" } }),
            &["name"],
        ),
    ]
}

fn search_tool() -> Value {
    tool(
        "search",
        "Code about something, asked in plain words: the best matches first, each with its code, what \
         uses it and what it uses. Words the code may have find more than others",
        &json!({ "question": { "type": "string" }, "max": { "type": "integer" } }),
        &["question"],
    )
}

fn like_tool() -> Value {
    tool(
        "like",
        "What is like a function or type already, and how much: ask before you write another, and \
         to find what could be one. The least of them may have only some words in common",
        &json!({
            "name": { "type": "string", "description": "A name, or path:name" },
            "max": { "type": "integer" },
        }),
        &["name"],
    )
}

/// The one that is asked first: what there is, before any of it is read.
fn outline_tool() -> Value {
    tool(
        "outline",
        "Code without what is inside of it, about a tenth of its size: files, and every type and \
         function in them with its line, what it takes and what it returns. Read a folder so \
         before you open its files",
        &json!({
            "at": { "type": "string", "description": "A file, a directory, or a layer of arch.spec" },
            "public": { "type": "boolean", "description": "Only what can be named from outside" },
        }),
        &["at"],
    )
}

/// What can be asked of the release, and had from it.
fn offers() -> Vec<Value> {
    let text = json!({ "type": "string" });
    vec![
        tool(
            "init",
            "Writes an arch.spec to begin with, for the languages that are here, where there is none",
            &json!({}),
            &[],
        ),
        tool(
            "lock",
            "After arch.spec was changed, as the person asked: accepts it as it is. Until then \
             `check` refuses it",
            &json!({}),
            &[],
        ),
        tool(
            CATALOG,
            "Every rule and language a spec can have, each on one line: to choose from when the \
             spec should hold something it does not yet",
            &json!({}),
            &[],
        ),
        tool(
            "describe",
            "All that a rule or language says of itself: what it is for, how arch.spec says it, \
             and what it finds. Read it before writing its line. `arch.spec` is how a spec is written",
            &json!({ "names": { "type": "array", "items": text } }),
            &["names"],
        ),
        tool(
            "add",
            "Has arch.spec name rules or languages of the catalog, so that lines can use them. When \
             it says `locked: false`, the spec was changed before: `lock`, if that is meant",
            &json!({ "names": { "type": "array", "items": text } }),
            &["names"],
        ),
    ]
}

/// The result of a tool; its failure is one too, for the agent to read.
fn call(directory: Option<&Path>, cache: &Path, params: &Value) -> Value {
    let answer = run(directory, cache, params);
    let text = match &answer {
        Ok(Value::String(text)) => text.clone(),
        Ok(answer) => answer.to_string(),
        Err(error) => format!("{error:#}"),
    };
    json!({ "content": [{ "type": "text", "text": text }], "isError": answer.is_err() })
}

/// The names that are asked of; one by itself, as `name`, will do.
fn names(arguments: &Value) -> Result<Vec<String>> {
    let names = arguments.get("names").or_else(|| arguments.get("name"));
    let names = names.context("which? `names` is a list of them")?;
    Ok(names
        .as_str()
        .map_or_else(|| serde_json::from_value(names.clone()), |name| Ok(vec![name.to_owned()]))?)
}

/// What can be asked where there is no spec yet: of the release, and for one to begin with.
fn offered(directory: &Path, cache: &Path, name: &str, arguments: &Value) -> Option<Result<Value>> {
    match name {
        "init" => Some(offer::init(directory, cache).map(Value::String)),
        "describe" => Some(describe(directory, cache, arguments)),
        _ => None,
    }
}

/// What each name that is asked of says of itself.
fn describe(directory: &Path, cache: &Path, arguments: &Value) -> Result<Value> {
    let repo = Repo::find(directory, cache)?;
    let one = |name: &String| offer::describe(repo.as_ref(), name);
    Ok(serde_json::to_value(names(arguments)?.iter().map(one).collect::<Result<Vec<_>>>()?)?)
}

/// What the tool called `name` shows of the code of `repo`, when it is one that does.
fn shown(repo: &Repo, name: &str, arguments: &Value) -> Option<Result<String>> {
    let said = |key: &str| {
        let said = arguments.get(key).and_then(Value::as_str);
        said.with_context(|| format!("`{name}` takes a `{key}`"))
    };
    Some(match name {
        "overview" => overview::answer(repo),
        "outline" => {
            let public = arguments.get("public").and_then(Value::as_bool) == Some(true);
            said("at").and_then(|at| outline::answer(repo, Some(at), public, Some(outline::MOST)))
        }
        "search" => said("question").and_then(|it| search::about(repo, it, most(arguments))),
        "like" => said("name").and_then(|it| search::like(repo, it, most(arguments))),
        _ => return None,
    })
}

/// The most that is asked for.
fn most(arguments: &Value) -> usize {
    let max = arguments.get("max").and_then(Value::as_u64);
    max.map_or(search::MAX, |max| max as usize)
}

fn run(directory: Option<&Path>, cache: &Path, params: &Value) -> Result<Value> {
    let name = params["name"].as_str().context("which tool?")?;
    if name == CATALOG {
        return Ok(offer::list(&offer::catalog()?));
    }
    let mut arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let directory = &located(directory, &mut arguments)?;
    if let Some(answer) = offered(directory, cache, name, &arguments) {
        return answer;
    }
    let mut repo = Repo::open(directory, cache)?;
    if let Some(shown) = shown(&repo, name, &arguments) {
        return shown.map(Value::String);
    }
    Ok(match name {
        "lock" => {
            offer::relock(&repo, false)?;
            json!("locked")
        }
        "add" => serde_json::to_value(offer::add(&mut repo, &names(&arguments)?)?)?,
        "place" => {
            let path = arguments["path"].as_str().context("`place` takes a `path`")?;
            place::answer(&repo, path)?
        }
        "check" => {
            let run = arguments.get("run").and_then(Value::as_bool) == Some(true);
            let programs = if run { Programs::Run } else { Programs::Leave };
            let mut found = repo.judge(programs)?.findings;
            let paths = arguments.get("paths").cloned().unwrap_or_else(|| json!([]));
            let paths: Vec<String> = serde_json::from_value(paths)?;
            let paths = paths.iter().map(|path| repo.existing(path)).collect::<Result<Vec<_>>>()?;
            found.narrow(&paths);
            // What is known or let off is nothing to do about.
            json!({ "findings": found.findings, "known": found.known.len(), "unasked": found.unasked })
        }
        "find" | "show" => {
            let ask: Ask = serde_json::from_value(json!({ name: arguments }))?;
            ask.answer(&repo.graph(&repo.locked()?)?)?
        }
        other => bail!("there is no tool `{other}`"),
    })
}
