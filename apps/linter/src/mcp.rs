//! The same commands for agents, over the Model Context Protocol: one JSON-RPC message on
//! each line of standard input and output.

use std::{
    io::{BufRead as _, stdin},
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result, bail, ensure};
use arch::Arch;
use architect::Architect;
use host::Programs;
use serde_json::{Value, json};
use source::Cache;

use crate::{
    architects, gaps,
    graph::Ask,
    offer, outline,
    outline::{HIDDEN, Sees, may_see},
    output, overview, place, search,
    tools::{self, ARCHITECTS, CATALOG, DIRECTORY},
};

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
spec, `lock`. `gaps` is what is left to describe, and empty of files when all have a layer.";

/// Who is answered, and about what.
#[derive(Clone, Copy)]
struct Asked<'a> {
    /// The repository is the one this is in; without it, each question has to say which.
    directory: Option<&'a Path>,
    cache: &'a Cache,
    /// Who it is for alone: it has its own tools and no other.
    architect: Option<&'a Architect>,
}

impl Asked<'_> {
    fn has(&self, tool: &str) -> bool {
        self.architect.is_none_or(|one| one.definition.tools.iter().any(|name| name == tool))
    }

    /// Every tool it has; where the repository is not known, each has to be told.
    fn tools(&self) -> Value {
        let mut all = tools::all(self.directory.is_none());
        all.retain(|tool| tool["name"].as_str().is_some_and(|name| self.has(name)));
        Value::Array(all)
    }

    /// What is not as the spec says, of what it may see: and how much there is beside that.
    fn check(&self, arch: &Arch, arguments: &Value) -> Result<Value> {
        let run = arguments.get("run").and_then(Value::as_bool) == Some(true);
        let programs = if run { Programs::Run } else { Programs::Leave };
        let mut found = arch.judge(programs)?.findings;
        let paths = arguments.get("paths").cloned().unwrap_or_else(|| json!([]));
        let paths: Vec<String> = serde_json::from_value(paths)?;
        let paths =
            paths.iter().map(|path| arch.folder.existing(path)).collect::<Result<Vec<_>>>()?;
        found.narrow(&paths);
        let all = found.findings.len();
        found.findings.retain(|one| self.sees(&one.path));
        // What is known or let off is nothing to do about.
        let (known, elsewhere) = (found.known.len(), all - found.findings.len());
        let mut answer = json!({
            "findings": found.findings, "known": known, "unasked": found.unasked,
        });
        if elsewhere > 0 {
            answer[HIDDEN] = json!(elsewhere);
        }
        Ok(answer)
    }

    fn sees(&self, path: &str) -> bool {
        self.architect.is_none_or(|one| one.sees(path))
    }
}

/// The same as [`serve`], for the architect called `name` alone when there is one.
pub(crate) fn start(directory: Option<&Path>, cache: &Cache, name: Option<&str>) -> Result<()> {
    let Some(name) = name else { return serve(directory, cache, None) };
    let team = architects::team(directory.unwrap_or_else(|| Path::new(".")), cache)?;
    serve(directory, cache, Some(team.ready(name)?))
}

/// Answers until the input ends, of the repository `directory` is in; without one, each question
/// has to say which. It is opened for each: the code and the spec change between them. For an
/// `architect` alone, that has its tools and no others.
fn serve(directory: Option<&Path>, cache: &Cache, architect: Option<&Architect>) -> Result<()> {
    let asked = Asked { directory, cache, architect };
    let all = tools::all(false);
    for tool in architect.iter().flat_map(|one| &one.definition.tools) {
        ensure!(all.iter().any(|one| one["name"] == **tool), "there is no tool `{tool}`");
    }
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
            "tools/list" => success(&json!({ "tools": asked.tools() })),
            "tools/call" => success(&call(asked, &message["params"])),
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

/// The result of a tool; its failure is one too, for the agent to read.
fn call(asked: Asked, params: &Value) -> Value {
    let answer = run(asked, params);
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
fn offered(
    directory: &Path,
    cache: &Cache,
    name: &str,
    arguments: &Value,
) -> Option<Result<Value>> {
    match name {
        "init" => Some(offer::init(directory, cache).map(Value::String)),
        ARCHITECTS => Some(architects::list(directory, cache).map(Value::String)),
        "architect" => {
            let name = arguments["name"].as_str().context("`architect` takes a `name`");
            Some(name.and_then(|name| architects::told(directory, cache, name)).map(Value::String))
        }
        "describe" => Some(describe(directory, cache, arguments)),
        _ => None,
    }
}

/// What each name that is asked of says of itself.
fn describe(directory: &Path, cache: &Cache, arguments: &Value) -> Result<Value> {
    let arch = Arch::find(directory, cache)?;
    let one = |name: &String| offer::describe(arch.as_ref(), name);
    Ok(serde_json::to_value(names(arguments)?.iter().map(one).collect::<Result<Vec<_>>>()?)?)
}

/// What the tool called `name` shows of the code of `arch`, when it is one that does.
fn shown(arch: &Arch, name: &str, arguments: &Value, sees: Sees) -> Option<Result<String>> {
    let said = |key: &str| {
        let said = arguments.get(key).and_then(Value::as_str);
        said.with_context(|| format!("`{name}` takes a `{key}`"))
    };
    Some(match name {
        "overview" => overview::answer(arch, sees),
        "gaps" => gaps::answer(arch, most(arguments, gaps::MAX), sees),
        "outline" => {
            let public = arguments.get("public").and_then(Value::as_bool) == Some(true);
            said("at")
                .and_then(|at| outline::answer(arch, Some(at), public, Some(outline::MOST), sees))
        }
        "search" => said("question")
            .and_then(|it| search::about(arch, it, most(arguments, search::MAX), sees)),
        "like" => {
            said("name").and_then(|it| search::like(arch, it, most(arguments, search::MAX), sees))
        }
        _ => return None,
    })
}

/// The most that is asked for, or `usual`.
fn most(arguments: &Value, usual: usize) -> usize {
    let max = arguments.get("max").and_then(Value::as_u64);
    max.map_or(usual, |max| max as usize)
}

fn run(asked: Asked, params: &Value) -> Result<Value> {
    let Asked { directory, cache, .. } = asked;
    let name = params["name"].as_str().context("which tool?")?;
    ensure!(asked.has(name), "`{name}` is not a tool of yours");
    if name == CATALOG {
        return Ok(offer::list(&offer::catalog()?));
    }
    let mut arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let directory = &located(directory, &mut arguments)?;
    if let Some(answer) = offered(directory, cache, name, &arguments) {
        return answer;
    }
    let mut arch = Arch::open(directory, cache)?;
    if let Some(shown) = shown(&arch, name, &arguments, &|path| asked.sees(path)) {
        return shown.map(Value::String);
    }
    Ok(match name {
        "lock" => {
            offer::relock(&arch, false)?;
            json!("locked")
        }
        "add" => serde_json::to_value(offer::add(&mut arch, &names(&arguments)?)?)?,
        "place" => {
            let path = arguments["path"].as_str().context("`place` takes a `path`")?;
            may_see(&|path| asked.sees(path), &arch.folder.path(path)?, path)?;
            place::answer(&arch, path)?
        }
        "check" => asked.check(&arch, &arguments)?,
        "find" | "show" => {
            let ask: Ask = serde_json::from_value(json!({ name: arguments }))?;
            ask.of(&arch, &|path| asked.sees(path))?
        }
        other => bail!("there is no tool `{other}`"),
    })
}
