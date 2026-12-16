//! What people and agents ask of the graph, answered as JSON.

use std::collections::BTreeSet;

use anyhow::{Result, bail};
use arch::Arch;
use clap::Subcommand;
use graph::{Clusters, Graph, Kind, Node, Reference, Search, Target, Uses};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::outline::{HIDDEN, Sees, may_see};

/// How many declarations are answered when nobody says.
const MAX: usize = 30;

#[derive(Deserialize, Subcommand)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Ask {
    /// Declarations by name: words in any order, or a glob.
    Find {
        query: String,
        /// The most to answer.
        #[arg(long, default_value_t = MAX)]
        #[serde(default = "max")]
        max: usize,
    },
    /// What a file or declaration names, and what names it.
    Show {
        /// A path, a name, or `path:name`.
        name: String,
    },
    /// Files that belong together by what they name, whatever directory they are in.
    Clusters {},
}

const fn max() -> usize {
    MAX
}

impl Ask {
    /// What the code of `arch` answers.
    pub(crate) fn of(&self, arch: &Arch, sees: Sees) -> Result<Value> {
        self.answer(&arch.project(&arch.kept.locked()?)?.graph, sees)
    }

    /// The answer, of what `sees` says is to be shown.
    fn answer(&self, graph: &Graph, sees: Sees) -> Result<Value> {
        Ok(match self {
            Self::Find { query, max } => {
                let found = Search(graph).find(query).into_iter();
                let found = found.filter(|node| sees(graph.path(node))).take(*max);
                found.map(|node| describe(graph, node)).collect()
            }
            Self::Show { name } => {
                let node = one(graph, name)?;
                may_see(sees, graph.path(node), name)?;
                show(graph, node, sees)
            }
            Self::Clusters {} => clusters(graph)?,
        })
    }
}

/// The node `name` is of: a path, a name, or both when several share the name.
pub(crate) fn one<'a>(graph: &'a Graph, name: &str) -> Result<&'a Node> {
    let file = |path: &str| graph.file(path).filter(|file| !file.nodes.is_empty());
    if let Some(file) = file(name) {
        return Ok(&graph.nodes_of(file)[0]);
    }
    let within = name.rsplit_once(':').and_then(|(path, name)| Some((file(path)?, name)));
    let (nodes, name) =
        within.map_or((graph.nodes.as_slice(), name), |(file, name)| (graph.nodes_of(file), name));
    let called = nodes.iter().filter(|node| node.name == name && node.kind != Kind::Impl);
    let mut called: Vec<&Node> = called.collect();
    if called.len() > 1 {
        // A file is often called as what it declares, and has a path to be asked for by.
        called.retain(|node| node.kind != Kind::File);
    }
    match called.as_slice() {
        [node] => Ok(node),
        [] => bail!("nothing is called `{name}`"),
        many => {
            let places = many.iter().map(|node| format!("{}:{name}", graph.path(node)));
            bail!("several are called `{name}`:\n{}", places.collect::<Vec<_>>().join("\n"))
        }
    }
}

/// Where `node` starts.
pub(crate) fn place(graph: &Graph, node: &Node) -> String {
    at(graph, node, node.span.first)
}

/// `line` in the file `node` is in.
fn at(graph: &Graph, node: &Node, line: u32) -> String {
    format!("{}:{line}", graph.path(node))
}

fn describe(graph: &Graph, node: &Node) -> Value {
    json!({ "name": node.name, "kind": node.kind.as_str(), "at": place(graph, node) })
}

/// The path of the file `reference` leads to, when that is here.
pub(crate) fn leads<'a>(graph: &'a Graph, reference: &Reference) -> Option<&'a str> {
    match reference.target {
        Target::File(file) => Some(&graph.files[file as usize].path),
        Target::Several(_) | Target::External(_) | Target::Unknown => None,
    }
}

/// Those of `all` that `is` says may be seen, and how many others there are.
pub(crate) fn seen<T>(all: Vec<T>, is: impl Fn(&T) -> bool) -> (Vec<T>, usize) {
    let count = all.len();
    let seen: Vec<T> = all.into_iter().filter(is).collect();
    let hidden = count - seen.len();
    (seen, hidden)
}

fn show(graph: &Graph, node: &Node, sees: Sees) -> Value {
    let names = |reference: &Reference| {
        let text = &reference.name.text;
        Some(match (&reference.target, reference.to.map(|to| &graph.nodes[to as usize])) {
            (_, Some(to)) => format!("{text} in {}", at(graph, to, to.span.first)),
            (Target::File(file), None) => format!("{text} in {}", graph.files[*file as usize].path),
            (Target::Several(files), None) => format!("{text} in {} files", files.len()),
            (Target::External(name), None) => format!("{text} in the package {name}"),
            (Target::Unknown, None) => return None,
        })
    };
    let named_by = |reference: &Reference| {
        let from = &graph.nodes[reference.from as usize];
        format!("{} {} in {}", from.kind, from.name, at(graph, from, reference.line))
    };
    let (to, hidden_to) =
        seen(Uses(graph).dependencies(node), |it| leads(graph, it).is_none_or(sees));
    let from = |node: u32| sees(graph.path(&graph.nodes[node as usize]));
    let (by, hidden_by) = seen(Uses(graph).dependents(node), |it| from(it.from));
    let (maybe, hidden_maybe) = seen(Uses(graph).maybe(node), |(from, _)| sees(graph.path(from)));
    let names: BTreeSet<_> = to.into_iter().filter_map(names).collect();
    let named_by: BTreeSet<_> = by.into_iter().map(named_by).collect();
    let mut answer = describe(graph, node);
    answer["names"] = json!(names);
    answer["named by"] = json!(named_by);
    let maybe = maybe.into_iter();
    let maybe = maybe.map(|(from, line)| format!("{} in {}", from.name, at(graph, from, line)));
    let maybe: Vec<String> = maybe.collect();
    if !maybe.is_empty() {
        answer["may be named by"] = json!(maybe);
    }
    let hidden = hidden_to + hidden_by + hidden_maybe;
    if hidden > 0 {
        answer[HIDDEN] = json!(hidden);
    }
    answer
}

fn clusters(graph: &Graph) -> Result<Value> {
    let clusters = Clusters(graph).clusters()?;
    let one = |(at, cluster): (usize, &graph::Cluster)| {
        let central: Vec<&str> = cluster.central.iter().map(|node| &*node.name).collect();
        let uses: Vec<&usize> = cluster.uses.keys().collect();
        json!({ "cluster": at, "central": central, "uses": uses, "files": cluster.files })
    };
    Ok(clusters.iter().enumerate().map(one).collect())
}

/// An answer for people: indented, one thing on a line.
pub(crate) fn text(answer: &Value, depth: usize) -> Vec<String> {
    let indent = "  ".repeat(depth);
    let plain = |value: &Value| value.as_str().map_or_else(|| value.to_string(), str::to_owned);
    match answer {
        Value::Array(list) => list.iter().flat_map(|one| text(one, depth)).collect(),
        Value::Object(object) => {
            let (lists, rest): (Vec<_>, Vec<_>) = object.iter().partition(|one| one.1.is_array());
            let first = rest.iter().map(|(_, value)| plain(value)).collect::<Vec<_>>().join(" ");
            let list = |(key, value): (&String, &Value)| {
                let mut lines = vec![format!("{indent}  {key}:")];
                lines.extend(text(value, depth + 2));
                lines
            };
            let lists = lists.into_iter().flat_map(list);
            std::iter::once(format!("{indent}{first}")).chain(lists).collect()
        }
        value => vec![format!("{indent}{}", plain(value))],
    }
}
