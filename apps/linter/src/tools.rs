//! The tools an agent has, as it is told of them.

use serde_json::{Value, json};

/// The one that is about no repository.
pub(crate) const CATALOG: &str = "catalog";

/// The one that lists who judges.
pub(crate) const ARCHITECTS: &str = "architects";

/// What a question can say of where it is asked.
pub(crate) const DIRECTORY: &str = "directory";

/// Every one; whether each has to be `told` where the repository is.
pub(crate) fn all(told: bool) -> Vec<Value> {
    let mut tools = [looks(), offers(), judges()].concat();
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
    tools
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
        overview_tool(),
        gaps_tool(),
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

fn overview_tool() -> Value {
    tool(
        "overview",
        "Call it first: the whole project at once, as its layers, what each is for, how large it is \
         and what it uses",
        &json!({}),
        &[],
    )
}

fn gaps_tool() -> Value {
    tool(
        "gaps",
        "What is left to write in arch.spec: every file that is not ignored, held against its layers, \
         and only the difference. Directories no layer has, layers that do not say what they are, \
         that no rule holds or that have no file. Work through it, `lock`, and ask again",
        &json!({ "max": { "type": "integer", "description": "The most of each kind" } }),
        &[],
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

/// Who judges.
fn judges() -> Vec<Value> {
    let text = json!({ "type": "string" });
    vec![
        tool(
            ARCHITECTS,
            "Agents that each judge one thing of an architecture, in the order they work, and whose work \
             holds: the linter says so, and not who did it",
            &json!({}),
            &[],
        ),
        tool(
            "architect",
            "All that one of them is told: what to do, with what, and when it is done. Give it to an \
             agent of its own. Refused while one before it is not done",
            &json!({ "name": text }),
            &["name"],
        ),
    ]
}
