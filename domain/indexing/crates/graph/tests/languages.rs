//! One program, written in every language: rules have to see the same thing in each.

use std::{collections::HashSet, fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use git2::Repository;
use graph::{Declaration, DeclarationId, FileId, Graph, Kind, Reference, Shape, Target};
use position::Line;
use source::{Code, Languages, Root, Selection};
use wasm::runtime::{self, Engine};

/// The shapes of `save`, in order; each part is there when the language has what it starts with.
/// Literals and comments differ with the syntax around them.
const CODE: [&str; 4] =
    ["branch return arm call arm call", "loop", "match arm call arm call", "closure call"];

/// What every one ends with; where there is nothing to match, the loop calls by itself.
const LAST: &str = "call";

/// The graph of the program in each language there is a file for.
fn graphs() -> Result<Vec<(String, Graph)>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (cache, runtime) = (Cache::locate()?, runtime::start()?);
    let mut graphs = Vec::new();
    for language in fs::read_dir(root.join("../../../../domain/parsing/languages"))? {
        let path = language?.path();
        let name = path.file_stem().and_then(|name| name.to_str()).unwrap_or_default().to_owned();
        let program = root.join("tests/programs").join(&name);
        ensure!(program.is_dir(), "no program in {name} proves that it is read as the others are");
        graphs.push((name, read(&program, &cache, &runtime)?));
    }
    Ok(graphs)
}

/// The graph of the repository at `directory`, read in the languages this program was built with,
/// as the index reads it.
fn read(directory: &Path, cache: &Cache, runtime: &Engine) -> Result<Graph> {
    let files = source::Repository::open(directory)?.entries(directory)?.all;
    let root = Root { directory: directory.to_owned(), here: directory.to_owned() };
    let languages = Languages::builtin(&files, &root, cache, runtime)?;
    let selection = Selection::written(&files, &root, &languages);
    Ok(Code::read(&root, &languages, selection, &|_| false, runtime)?.into())
}

fn node<'a>(graph: &'a Graph, name: &str) -> Result<&'a Declaration> {
    let mut nodes = graph.declarations.iter();
    // Where no file is a module, what is around a module is in its name.
    let last =
        |node: &Declaration| node.syntax.name.rsplit('.').next().unwrap_or_default().to_owned();
    let named = |node: &&Declaration| {
        last(node).eq_ignore_ascii_case(name) && node.syntax.kind != Kind::File
    };
    let found = nodes.find(|node| named(node) && node.syntax.kind != Kind::Impl);
    found.with_context(|| format!("no `{name}`"))
}

/// What `node` and everything in it names outside itself, each once.
fn dependencies<'a>(graph: &'a Graph, node: &Declaration) -> Vec<&'a Reference> {
    let file = &graph.files[node.file.index()];
    let mut inside = HashSet::from([node.id]);
    for other in graph.declarations_of(file) {
        if other.syntax.parent.is_some_and(|parent| inside.contains(&parent)) {
            inside.insert(other.id);
        }
    }
    let mut seen = HashSet::new();
    let named = graph.references_of(file).iter().filter(|one| inside.contains(&one.from));
    let outside =
        named.filter(|one| !one.target.declaration().is_some_and(|to| inside.contains(&to)));
    outside.filter(|one| seen.insert((one.from, one.name.text.as_str()))).collect()
}

/// Whether the language `node` is in says that it has no `word`.
fn lacks(graph: &Graph, node: &Declaration, word: &str) -> bool {
    let language = graph.files[node.file.index()].language.as_ref();
    language.is_some_and(|language| language.definition.lacks(word))
}

#[test]
fn declarations_are_the_same() -> Result<()> {
    for (language, graph) in graphs()? {
        let save = node(&graph, "save")?;
        assert!(graph.files.iter().all(|file| file.broken.is_none()), "{language}");
        let plain = lacks(&graph, save, "method");
        let of = Some("Wallet").filter(|_| !plain);
        let kind = if plain { Kind::Function } else { Kind::Method };
        assert_eq!(
            (save.syntax.kind, save.syntax.signature.owner.as_deref()),
            (kind, of),
            "{language}"
        );
        let params: Vec<&str> = save.syntax.signature.params.iter().map(|one| &*one.name).collect();
        assert_eq!(params, ["conn", "count"], "{language}");
        assert_eq!(node(&graph, "total")?.syntax.signature.owner.as_deref(), of, "{language}");
        assert_eq!(node(&graph, "Wallet")?.syntax.kind.is_type(), of.is_some(), "{language}");
        assert!(save.syntax.public, "{language}");
        let mut hide = graph
            .declarations
            .iter()
            .filter(|node| node.syntax.name.to_lowercase().ends_with("hide"));
        assert!(hide.all(|node| !node.syntax.public && node.syntax.kind == kind), "{language}");
        if !lacks(&graph, save, "constant") {
            assert!(matches!(node(&graph, "LIMIT")?.syntax.kind, Kind::Constant | Kind::Variable));
        }
    }
    Ok(())
}

/// Each starts where the comment right above `save` starts: `Keeps it.`.
#[test]
fn a_declaration_starts_with_its_comments() -> Result<()> {
    for (language, graph) in graphs()? {
        let save = &node(&graph, "save")?.syntax;
        assert_eq!(Some(save.lead), save.lines.first.previous(), "{language}");
    }
    Ok(())
}

#[test]
fn code_is_the_same() -> Result<()> {
    for (language, graph) in graphs()? {
        let save = node(&graph, "save")?;
        let pieces = &graph.files[save.file.index()].pieces;
        let inside = pieces.iter().filter(|one| one.declaration == save.id);
        let plain = inside.filter(|one| !matches!(one.shape, Shape::Literal | Shape::Comment));
        let shapes: Vec<&str> = plain.map(|one| one.shape.into()).collect();
        let mut code: Vec<&str> = Vec::new();
        for part in CODE {
            let first = part.split(' ').next().unwrap_or_default();
            match lacks(&graph, save, first) {
                true if first == "match" => code.push(LAST),
                true => {}
                false => code.push(part),
            }
        }
        code.push(LAST);
        let code = code.join(" ");
        let code = if lacks(&graph, save, "return") { code.replace("return ", "") } else { code };
        assert_eq!(shapes.join(" "), code, "{language}");
        // Both arms are right under the branch, however the language nests them.
        let branch = pieces.iter().position(|one| one.shape == Shape::Branch);
        let arms = pieces.iter().filter(|one| one.parent.map(|at| at as usize) == branch);
        assert_eq!(arms.filter(|one| one.shape == Shape::Arm).count(), 2, "{language}");
    }
    Ok(())
}

#[test]
fn references_are_the_same() -> Result<()> {
    for (language, graph) in graphs()? {
        // The parameter `conn` of `save` hides the import; in `check` it is the import.
        for (from, to) in [("save", "Conn"), ("check", "open"), ("save", "check")] {
            if language == "javascript" && (from, to) == ("save", "Conn") {
                continue; // It has no types to name it with.
            }
            let to = node(&graph, to)?;
            let found = dependencies(&graph, node(&graph, from)?);
            let found =
                found.iter().find(|reference| reference.target.declaration() == Some(to.id));
            let target = found.map(|reference| reference.target.file());
            assert_eq!(target, Some(Some(to.file)), "{language}: {from} uses {}", to.syntax.name);
        }
    }
    Ok(())
}

/// In these, a name is known after the statement that gives it, and not in it.
#[test]
fn a_name_hides_from_where_it_is_given() -> Result<()> {
    for (language, graph) in graphs()? {
        if !["rust", "go"].contains(&language.as_str()) {
            continue;
        }
        let open = node(&graph, "open")?;
        for (from, uses) in [("again", true), ("never", false)] {
            let found = dependencies(&graph, node(&graph, from)?);
            let found =
                found.iter().any(|reference| reference.target.declaration() == Some(open.id));
            assert_eq!(found, uses, "{language}: {from}");
        }
    }
    Ok(())
}

/// Where a type is meant, neither what makes it nor a field called so is it; and what a type
/// extends is meant as outside of it.
#[test]
fn a_type_is_meant_where_one_is_expected() -> Result<()> {
    let (_, graph) = graphs()?.into_iter().find(|(name, _)| name == "csharp").context("csharp")?;
    let size = node(&graph, "size")?;
    assert_eq!(size.syntax.kind, Kind::Class);
    for from in [node(&graph, "pool")?, node(&graph, "room")?] {
        let found = dependencies(&graph, from);
        let found: Vec<Option<DeclarationId>> =
            found.iter().map(|it| it.target.declaration()).collect();
        assert_eq!(found, [Some(size.id)], "{}", from.syntax.name);
    }
    Ok(())
}

/// A type is one thing in however many files; of another number of others it is another one; and
/// what is called as its type may be either.
#[test]
fn a_type_is_one_thing() -> Result<()> {
    let (_, graph) = graphs()?.into_iter().find(|(name, _)| name == "csharp").context("csharp")?;
    let lines = |from: &str| -> Result<Vec<String>> {
        let place = |id: DeclarationId| {
            let node = &graph.declarations[id.index()];
            let file = graph.files[node.file.index()].path.rsplit('/').next();
            format!("{}:{}", file.unwrap_or_default(), node.syntax.lines.first)
        };
        let found = dependencies(&graph, node(&graph, from)?);
        Ok(found
            .iter()
            .map(|it| match (&it.target, it.target.declaration()) {
                (_, Some(to)) => place(to),
                (Target::Several(files), _) => format!("{} in {} files", it.name.text, files.len()),
                _ => it.name.text.clone(),
            })
            .collect())
    };
    // In the other file of its type, and not in the generic one.
    assert_eq!(lines("first")?, ["Part.cs:5"]);
    assert_eq!(lines("take")?, ["Parts.cs:11", "System.Console.Write", "Parts.cs:3"]);
    assert_eq!(lines("plain")?, ["App.Db.Part in 2 files"]);
    Ok(())
}

/// A value that is taken apart gives each of its names to others.
#[test]
fn what_is_taken_apart_is_declared() -> Result<()> {
    for (language, graph) in graphs()? {
        if !["javascript", "typescript"].contains(&language.as_str()) {
            continue;
        }
        let found = dependencies(&graph, node(&graph, "all")?);
        for name in ["near", "far", "size", "rest", "first"] {
            let given = node(&graph, name)?;
            assert!(
                given.syntax.public && given.syntax.kind == Kind::Constant,
                "{language}: {name}"
            );
            assert!(
                found.iter().any(|it| it.target.declaration() == Some(given.id)),
                "{language}: {name}"
            );
        }
    }
    Ok(())
}

/// A lambda or a function that is given something has that one's members before what is around it:
/// what a name is there, only a type says.
#[test]
fn a_name_is_open_where_something_is_given() -> Result<()> {
    let (_, graph) = graphs()?.into_iter().find(|(name, _)| name == "kotlin").context("kotlin")?;
    let note = node(&graph, "note")?;
    for (from, uses) in [("sure", true), ("lambda", false), ("receiver", false)] {
        let found = dependencies(&graph, node(&graph, from)?);
        assert_eq!(found.iter().any(|it| it.target.declaration() == Some(note.id)), uses, "{from}");
        assert!(found.iter().any(|it| it.name.text.ends_with("note")), "{from}");
    }
    Ok(())
}

/// Each is said in one line, the same way in every language, however many it was written on.
#[test]
fn what_is_declared_is_said() -> Result<()> {
    let said = |language: &str, name: &str| -> Result<String> {
        let (_, graph) =
            graphs()?.into_iter().find(|(one, _)| one == language).context("no program")?;
        Ok(graph.signature(node(&graph, name)?))
    };
    assert_eq!(said("rust", "save")?, "pub method save(conn: &Conn, count: u32): u32");
    assert_eq!(said("typescript", "save")?, "pub method save(conn: Conn, count: number): number");
    assert_eq!(said("go", "Save")?, "pub method Save(conn: *conn.Conn, count: int): int");
    Ok(())
}

/// The graph of `files`, in a repository called `name`.
fn graph(name: &str, files: &[(&str, &str)]) -> Result<Graph> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if place.exists() {
        fs::remove_dir_all(&place)?;
    }
    fs::create_dir_all(&place)?;
    Repository::init(&place)?;
    for (path, text) in files {
        let file = place.join(path);
        fs::create_dir_all(file.parent().context("missing fixture directory")?)?;
        fs::write(file, text)?;
    }
    read(&place, &Cache::locate()?, &runtime::start()?)
}

/// What runs tests knows one by its mark: so is it known here, and what it names is named by a test.
#[test]
fn a_test_is_known_by_its_mark() -> Result<()> {
    let java = "class Shop {\n  @Test void sells() { pay(); }\n  @Deprecated void pay() {}\n}\n";
    let kotlin = "@Test\nfun buys() { give() }\n\n@Testing\nfun give() {}\n";
    let csharp = "class Bank {\n  [Theory, Skip]\n  void Lends() { Keep(); }\n  [Obsolete]\n  void Keep() {}\n}\n";
    let graph = graph("marked", &[("Shop.java", java), ("Buys.kt", kotlin), ("Bank.cs", csharp)])?;
    for (test, plain) in [("sells", "pay"), ("buys", "give"), ("Lends", "Keep")] {
        let (test, plain) = (node(&graph, test)?, node(&graph, plain)?);
        assert!(test.test && !plain.test, "{}", test.syntax.name);
        let mut named =
            graph.references.iter().filter(|one| one.target.declaration() == Some(plain.id));
        assert!(named.all(|one| one.test), "{}", plain.syntax.name);
    }
    Ok(())
}

/// Which branch is built, a build says: what any of them uses is used.
#[test]
fn every_branch_is_read() -> Result<()> {
    let csharp = "class One {}\nclass Two {}\nclass Three {}\nclass Shop {\n  object Make() {\n#if A\n    return new One();\n#elif B\n    return new Two();\n#else\n    return new Three();\n#endif\n  }\n}\n";
    let graph = graph("branches", &[("Shop.cs", csharp)])?;
    for name in ["One", "Two", "Three"] {
        let one = node(&graph, name)?;
        assert!(
            graph.references.iter().any(|it| it.target.declaration() == Some(one.id)),
            "{name}"
        );
    }
    Ok(())
}

/// What comes with the language is its own, whatever the manifest has; what only starts as it does is not.
#[test]
fn the_language_has_its_own() -> Result<()> {
    let rust = "use std::fs;\nuse core::fmt;\nuse stdx::Thing;\n\nfn main() {}\n";
    let java = "import java.util.List;\nimport javax.swing.JFrame;\n\nclass Shop {}\n";
    let graph = graph("library", &[("main.rs", rust), ("Shop.java", java)])?;
    let target = |name: &str| -> Result<&Target> {
        let mut all = graph.references.iter().filter(|one| one.name.text == name);
        Ok(&all.next().with_context(|| format!("nothing names {name}"))?.target)
    };
    let library = |root: &str| Target::Library(root.to_owned());
    assert_eq!(target("std::fs")?, &library("std"));
    assert_eq!(target("core::fmt")?, &library("core"));
    assert_eq!(target("stdx::Thing")?, &Target::Unknown);
    assert_eq!(target("java.util.List")?, &library("java"));
    assert_eq!(target("javax.swing.JFrame")?, &Target::Unknown);
    Ok(())
}

/// A namespace is open: what nobody here declares in it is another's, however many files are in it.
#[test]
fn a_namespace_may_have_more() -> Result<()> {
    let own = "namespace Shop {\n  class One {}\n}\n";
    let more = "namespace Shop {\n  class Two {}\n}\n";
    let used = "using Shop.Contrib;\n\nclass Three {}\n";
    let graph = graph("open", &[("One.cs", own), ("Two.cs", more), ("Three.cs", used)])?;
    let mut all = graph.references.iter().filter(|one| one.name.text.contains("Contrib"));
    assert_eq!(all.next().context("it names nothing")?.target, Target::Unknown);
    Ok(())
}

/// Of what is declared several times, all of them may be meant, and nothing that has a shorter name: `cats` is
/// another's here.
#[test]
fn what_is_ambiguous_is_nothing_shorter() -> Result<()> {
    let graph = graph(
        "ambiguous",
        &[
            ("cats.scala", "package object cats {\n  def all = 1\n}\n"),
            ("old.scala", "package cats.kernel.compat\n\nobject Both {\n  def one = 1\n}\n"),
            ("new.scala", "package cats.kernel.compat\n\nobject Both {\n  def one = 2\n}\n"),
            (
                "eq.scala",
                "package cats.kernel\n\nimport cats.kernel.compat.Both.*\nimport cats.kernel.compat.Gone\nimport cats.kernel.compat.Both.one.more\n\nclass Eq\n",
            ),
        ],
    )?;
    let file = graph.file("eq.scala").context("no file")?;
    let of = |name: &str| {
        let mut all = graph.references_of(file).iter().filter(|one| one.name.text.contains(name));
        all.next().map(|one| one.target.clone()).with_context(|| name.to_owned())
    };
    let at = |path: &str| graph.files.iter().position(|file| file.path == path);
    let both: Vec<FileId> = ["new.scala", "old.scala"]
        .iter()
        .filter_map(|path| Some(FileId::from(u32::try_from(at(path)?).ok()?)))
        .collect();
    assert_eq!(of("Both")?, Target::Several(both.clone()));
    // What is in one of them is in one of their files.
    assert_eq!(of("more")?, Target::Several(both));
    assert_eq!(of("Gone")?, Target::Unknown);
    Ok(())
}

/// What a function declares may be meant in it, or something of that name outside: the block it is in and
/// where it is written say, and are not known. So it is neither; a name nothing around declares is what is
/// outside.
#[test]
fn what_is_in_a_function_is_taken_for_nothing_else() -> Result<()> {
    let rust = "struct One;\n\nfn run(x: One) {\n    struct One;\n    take(One);\n}\n\nfn other() {\n    take(One);\n}\n";
    let script = "export function run() {\n  class Two {}\n  return new Two();\n}\n\nexport function other() {\n  return new Two();\n}\n";
    let python = "def helper():\n    return 1\n\n\ndef run(x=helper()):\n    def helper():\n        return 2\n    return helper()\n";
    let graph = graph("local", &[("one.rs", rust), ("two.ts", script), ("three.py", python)])?;
    let used = |path: &str, line: u32, name: &str| {
        let file = graph.file(path).with_context(|| path.to_owned())?;
        let mut all = graph.references_of(file).iter();
        let found = all.find(|one| one.line == Line::from(line) && one.name.text == name);
        Ok::<_, anyhow::Error>(found.with_context(|| format!("{path}:{line}"))?.target.clone())
    };
    for (path, line, name) in [
        ("one.rs", 3, "One"),
        ("one.rs", 5, "One"),
        ("two.ts", 3, "Two"),
        ("three.py", 5, "helper"),
        ("three.py", 8, "helper"),
    ] {
        assert_eq!(used(path, line, name)?, Target::Unknown, "{path}:{line}");
    }
    let one = graph.file("one.rs").context("no file")?;
    assert_eq!(
        used("one.rs", 9, "One")?.file(),
        Some(FileId::from(
            graph.files.iter().position(|it| std::ptr::eq(it, one)).context("")? as u32
        ))
    );
    Ok(())
}

/// Of functions of one name, which is called the types of what is passed say: none is certain.
#[test]
fn an_overload_is_not_guessed() -> Result<()> {
    let java = "class Util {\n  static int max(int x, int y) { return x; }\n  static double max(double x, double y) { return x; }\n  double two() { return max(1.5, 2.5); }\n  int one() { return once(); }\n  static int once() { return 1; }\n}\n";
    let kotlin =
        "fun area(x: Int): Int = x\nfun area(x: Double): Double = x\nfun use() = area(2.0)\n";
    let graph = graph("overloaded", &[("Util.java", java), ("two.kt", kotlin)])?;
    let to = |name: &str| {
        graph
            .references
            .iter()
            .find(|one| one.name.text == name)
            .map(|one| one.target.declaration())
    };
    assert_eq!((to("max"), to("area")), (Some(None), Some(None)));
    assert!(to("once").flatten().is_some());
    Ok(())
}

#[test]
fn inline_callbacks_do_not_supply_the_enclosing_return_type() -> Result<()> {
    let source = r"
        export async function load(): Promise<Repo> {
            return records.map((record): File => record);
        }
        function infer() {
            function inner(): Set<string> { return new Set(); }
            return records.map(function (record): File { return record; });
        }
        const arrow = (): string => records.map((v): File => v).join();
        const expression = function (): number { return 1; };
        class Reader {
            read = (): Repo => records.map(function (v): File { return v; });
            size = function (): number { return 0; };
            count(): number { return records.filter((v): boolean => !!v).length; }
        }
        export default (): Result => records.map((v): File => v);
    ";
    let project = graph("callbacks", &[("callbacks.ts", source)])?;
    for (name, expected) in [
        ("load", Some("Promise<Repo>")),
        ("infer", None),
        ("inner", Some("Set<string>")),
        ("size", Some("number")),
        ("arrow", Some("string")),
        ("expression", Some("number")),
        ("read", Some("Repo")),
        ("count", Some("number")),
        ("default", Some("Result")),
    ] {
        let signature = &node(&project, name)?.syntax.signature;
        assert_eq!(signature.returns.as_deref(), expected, "{name}");
    }
    Ok(())
}

#[test]
fn anonymous_default_function_preserves_its_return_type() -> Result<()> {
    let source = "export default function (): string { return items.map((x): A | B => x).join(); }";
    let project = graph("anonymous", &[("anonymous.ts", source)])?;
    assert_eq!(node(&project, "default")?.syntax.signature.returns.as_deref(), Some("string"));
    Ok(())
}

mod python {
    use super::*;

    #[test]
    fn overload_signatures_leave_one_implementation() -> Result<()> {
        let api = r"from typing import overload
import typing

@overload
def convert(x: int) -> int: ...
@overload
def convert(x: str) -> str: ...
def convert(x): return x

def local(): return convert(1)

class Reader:
    @typing.overload
    def read(self, x: int) -> int: ...
    @typing.overload
    def read(self, x: str) -> str: ...
    def read(self, x): return x

def method(reader): return Reader.read(reader, 1)
";
        let client = "from api import convert\ndef remote(): return convert(2)\n";
        let project = graph("python-overloads", &[("api.py", api), ("client.py", client)])?;
        for (caller, name) in [("local", "convert"), ("remote", "convert"), ("method", "read")] {
            let definitions: Vec<_> =
                project.declarations.iter().filter(|d| d.syntax.name == name).collect();
            assert_eq!(definitions.len(), 3);
            let from = node(&project, caller)?.id;
            let call = project
                .references
                .iter()
                .find(|r| r.from == from && r.name.text.ends_with(name))
                .with_context(|| format!("missing call in {caller}"))?;
            assert_eq!(call.target.declaration(), Some(definitions[2].id), "{caller}");
        }
        Ok(())
    }

    #[test]
    fn ambiguous_definitions_have_no_chosen_target() -> Result<()> {
        let source = r"from typing import overload
@overload
def missing(x: int) -> int: ...
@overload
def missing(x: str) -> str: ...

@overload
def repeated(x: int) -> int: ...
def repeated(x): return x
def repeated(x): return x + 1

def use(): return missing(1), repeated(1)
";
        let other = "from custom import overload\n@overload\ndef custom_call(x): ...\ndef custom_call(x): return x\ndef run(): return custom_call(1)\n";
        let shadow = r"from typing import overload
def overload(fn): return fn
@overload
def shadowed(x): ...
def shadowed(x): return x
def caller(): return shadowed(2)
";
        let project = graph(
            "python-ambiguous",
            &[("one.py", source), ("other.py", other), ("shadow.py", shadow)],
        )?;
        for name in ["missing", "repeated", "custom_call", "shadowed"] {
            let call =
                project.references.iter().find(|r| r.name.text == name).context("missing call")?;
            assert_eq!(call.target.declaration(), None, "{name}");
        }
        Ok(())
    }
}

mod go {
    use super::*;

    #[test]
    fn selectors_follow_the_parameter_type_across_files() -> Result<()> {
        let types = "package shop\ntype Wallet struct { Total int }\ntype Card struct{}\n";
        let methods = "package shop\nfunc (w *Wallet) Save() {}\nfunc (c Card) Save() {}\n";
        let calls = r"package shop
func pay(p *Wallet) {
    p.Save()
    {
        p := Card{}
        p.Save()
    }
    p.Save()
    _ = p.Total
    _ = p
    p.Missing()
}
func (w Wallet) charge(p Card) { p.Save() }
func unknown(p Missing) { p.Save() }
";
        let graph = graph(
            "go-parameter-methods",
            &[("types.go", types), ("methods.go", methods), ("calls.go", calls)],
        )?;
        let mut calls = Vec::new();
        for reference in &graph.references {
            if reference.name.text == "p" || reference.name.text.starts_with("p.") {
                assert_eq!(reference.name.text, "p.Save");
                let id = reference.target.declaration().context("missing method")?;
                let method = &graph.declarations[id.index()];
                assert_eq!(method.syntax.kind, Kind::Method);
                assert_eq!(method.syntax.name, "Save");
                calls.push((reference.line, reference.from, method.types.owner));
            }
        }
        let pay = node(&graph, "pay")?.id;
        let wallet = Some(node(&graph, "Wallet")?.id);
        let card = (Line::from(13u32), node(&graph, "charge")?.id, Some(node(&graph, "Card")?.id));
        assert_eq!(calls, [(Line::from(3u32), pay, wallet), (Line::from(8u32), pay, wallet), card]);
        Ok(())
    }

    #[test]
    fn imported_parameter_uses_the_defining_package() -> Result<()> {
        let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join("go-imported-parameter");
        if place.exists() {
            fs::remove_dir_all(&place)?;
        }
        fs::create_dir_all(place.join("db"))?;
        Repository::init(&place)?;
        fs::write(place.join("go.mod"), "module example.com/app\n\ngo 1.24\n")?;
        fs::write(place.join("db/type.go"), "package conn\ntype Conn struct{}\n")?;
        fs::write(
            place.join("db/save.go"),
            "package conn\nfunc (c Conn) Save() {}\nfunc (c Conn) hide() {}\n",
        )?;
        fs::write(
            place.join("use.go"),
            r#"package app
import "example.com/app/db"
type Conn struct{}
func (c Conn) Save() {}
func run(conn *conn.Conn) { conn.Save(); conn.hide() }
"#,
        )?;
        let graph = read(&place, &Cache::locate()?, &runtime::start()?)?;
        assert!(!graph.references.iter().any(|r| r.name.text == "conn.hide"));
        let calls: Vec<_> =
            graph.references.iter().filter(|r| r.name.text == "conn.Save").collect();
        assert_eq!(calls.len(), 1);
        let id = calls[0].target.declaration().context("missing imported method")?;
        let method = &graph.declarations[id.index()];
        assert_eq!(method.syntax.name, "Save");
        assert_eq!(graph.files[method.file.index()].path, "db/save.go");
        Ok(())
    }
}

#[test]
fn inline_modules_respect_import_boundaries_and_alias_progress() -> Result<()> {
    let code = r"mod inner;
pub mod a {
    pub use crate::a as again;
    pub use crate::inner::leaf;
    use crate::inner::leaf as hidden;
    pub( self ) use crate::inner::leaf as mine;
    pub(in crate::a) use crate::inner::leaf as local;
    pub mod b {
        pub use crate::inner::leaf as run;
        pub(super) use crate::inner::leaf as restricted;
        pub fn child() { super::hidden(); }
        pub fn descendant() { super::mine(); }
        pub fn within() { super::local(); }
    }
    pub fn nested() { b::run(); }
    pub fn parent() { b::restricted(); }
    pub fn qualified() { self::mine(); }
}
mod left { pub use crate::right::item; }
mod right { pub use crate::left::item; }
pub fn mutual() { left::item(); }
pub fn repeated() { a::again::again::leaf(); }
pub fn alias_private() { a::again::hidden(); }
pub fn forbidden() { a::b::restricted(); }
pub fn outside() { a::local(); }
pub fn spaced() { a::mine(); }
pub fn file_private() { inner::private(); }
pub fn file_self() { inner::own(); }
pub fn file_crate() { inner::visible(); }
";
    let inner = r"pub fn leaf() {}
use self::leaf as private;
pub(self) use self::leaf as own;
pub(crate) use self::leaf as visible;
";
    let manifest = "[package]\nname='scopes'\nversion='0.1.0'\nedition='2024'\n";
    let project = graph(
        "inline-boundaries",
        &[("Cargo.toml", manifest), ("src/lib.rs", code), ("src/inner.rs", inner)],
    )?;
    let leaf = node(&project, "leaf")?.id;
    let calls = |name: &str| -> Result<bool> {
        let from = node(&project, name)?.id;
        Ok(project
            .references
            .iter()
            .any(|r| r.from == from && r.target.declaration() == Some(leaf)))
    };
    for name in
        ["child", "descendant", "within", "nested", "parent", "qualified", "repeated", "file_crate"]
    {
        assert!(calls(name)?, "{name}");
    }
    for name in
        ["mutual", "forbidden", "outside", "spaced", "file_private", "file_self", "alias_private"]
    {
        assert!(!calls(name)?, "{name}");
    }
    Ok(())
}

#[test]
fn inline_modules_child_files_use_private_parent_imports_without_back_edges() -> Result<()> {
    let manifest = "[package]\nname='family'\nversion='0.1.0'\nedition='2024'\n";
    let project = graph(
        "inline-parent",
        &[
            ("Cargo.toml", manifest),
            ("src/lib.rs", "mod parent;\n"),
            (
                "src/parent.rs",
                "mod child; mod page; mod matches;\nuse page::Item;\nuse self::{matches::Matches};\n",
            ),
            ("src/parent/page.rs", "pub struct Item;\n"),
            ("src/parent/matches.rs", "pub struct Matches;\n"),
            (
                "src/parent/child.rs",
                "use super::Item;\nuse super::{Matches};\nfn read(_: Item, _: Matches) {}\n",
            ),
        ],
    )?;
    let path = |id: FileId| project.files[id.index()].path.as_str();
    let mut targets = HashSet::new();
    for (from, to, reference) in graph::Ties::references(&project) {
        if path(from) == "src/parent/child.rs" {
            assert_ne!(path(to), "src/parent.rs", "{reference:?}");
            if reference.imported {
                targets.insert(path(to));
            }
        }
    }
    assert_eq!(targets, HashSet::from(["src/parent/page.rs", "src/parent/matches.rs"]));
    Ok(())
}

#[test]
fn inline_modules_forward_only_their_own_exports() -> Result<()> {
    let code = r"mod inner;
pub mod raw { pub use crate::inner::leaf; }
pub mod alias { pub use crate::raw::leaf as run; }
pub mod empty {}
pub mod hidden { use crate::inner::leaf; }
pub mod only { pub(self) use crate::inner::leaf as mine; pub fn inside() { mine(); } }
pub mod nested { pub mod all { pub use crate::inner::*; } }
pub mod grouped { pub use crate::inner::{leaf as alias}; }
pub mod cycle { pub use crate::cycle::leaf::more as leaf; }
pub mod ambiguous { pub use crate::inner::*; pub use crate::other::*; }
mod other { pub fn leaf() {} }
pub use crate::inner::leaf;
pub fn caller() { raw::leaf(); }
pub fn rooted() { crate::raw::leaf(); }
pub fn chained() { alias::run(); }
pub fn glob() { nested::all::leaf(); }
pub fn grouped_call() { grouped::alias(); }
pub fn absent() { empty::leaf(); }
pub fn private() { hidden::leaf(); }
pub fn restricted() { only::mine(); }
pub fn conflict() { ambiguous::leaf(); }
pub fn looping() { cycle::leaf(); }
";
    let manifest = "[package]\nname='demo'\nversion='0.1.0'\nedition='2024'\n";
    let project = graph(
        "inline-exports",
        &[("Cargo.toml", manifest), ("src/lib.rs", code), ("src/inner.rs", "pub fn leaf() {}\n")],
    )?;
    let implementation = project.file("src/inner.rs").context("missing source")?;
    let leaf = project
        .declarations
        .iter()
        .find(|d| {
            project.files[d.file.index()].path == implementation.path && d.syntax.name == "leaf"
        })
        .context("missing declaration")?
        .id;
    for name in ["caller", "rooted", "chained", "glob", "grouped_call", "inside"] {
        let from = node(&project, name)?.id;
        let calls = project.references.iter().filter(|r| r.from == from);
        let targets: Vec<_> = calls.filter_map(|r| r.target.declaration()).collect();
        assert_eq!(targets, [leaf], "{name}");
    }
    for name in ["absent", "private", "restricted", "conflict", "looping"] {
        let from = node(&project, name)?.id;
        let calls = project.references.iter().filter(|r| r.from == from);
        for id in calls.filter_map(|r| r.target.declaration()) {
            assert_ne!(project.declarations[id.index()].syntax.name, "leaf", "{name}");
        }
    }
    Ok(())
}

#[test]
fn java_static_calls_prefer_a_local_method_and_preserve_overload_ambiguity() -> Result<()> {
    let project = graph(
        "static-imports",
        &[
            (
                "A.java",
                "package a; public class A { public static int value(){return 1;} public static int pick(){return 2;} public static int pick(int n){return n;} }",
            ),
            (
                "B.java",
                "package b; import static a.A.value; class B { int explicit(){return value();} }",
            ),
            (
                "C.java",
                "package b; import static a.A.*; class C { int wildcard(){return value();} int ambiguous(){return pick();} }",
            ),
            ("Base.java", "package b; class Base { int value(){return 4;} }"),
            (
                "Child.java",
                "package b; import static a.A.value; class Child extends Base { int inherited(){return value();} }",
            ),
            (
                "Other.java",
                "package a; public class Other { public static int value(int n){return n;} }",
            ),
            (
                "Mix.java",
                "package b; import static a.A.value; import static a.Other.value; class Mix { int competing(){return value(1);} }",
            ),
            (
                "D.java",
                "package b; import static a.A.value; class D { int value(){return 3;} int local(){return value();} int qualified(){return this.value();} }",
            ),
        ],
    )?;
    let target = |caller: &str| -> Result<Option<DeclarationId>> {
        let from = node(&project, caller)?.id;
        let call = project
            .references
            .iter()
            .find(|r| r.from == from)
            .with_context(|| format!("missing reference in {caller}"))?;
        Ok(call.target.declaration())
    };
    for (caller, file) in [
        ("explicit", "A.java"),
        ("wildcard", "A.java"),
        ("local", "D.java"),
        ("qualified", "D.java"),
        ("inherited", "Base.java"),
    ] {
        let id = target(caller)?.with_context(|| format!("unresolved {caller}"))?;
        let declaration = &project.declarations[id.index()];
        assert_eq!(declaration.syntax.name, "value", "{caller}");
        assert_eq!(project.files[declaration.file.index()].path, file, "{caller}");
    }
    assert_eq!(target("ambiguous")?, None);
    assert_eq!(target("competing")?, None);
    Ok(())
}

#[test]
fn static_imports_require_callable_members() -> Result<()> {
    let project = graph(
        "static-members",
        &[
            (
                "A.java",
                "package a; public class A { public static int value(){return 1;} public int abs(int n){return n;} public static int max(){return 0;} public static int sum(int... n){return n.length;} }",
            ),
            ("value.java", "package a; public class value {}"),
            (
                "Field.java",
                "package b; import static a.A.value; class Field { int value; int fieldCall(){return value();} }",
            ),
            (
                "Param.java",
                "package b; import static a.A.value; class Param { int paramCall(int value){return value();} }",
            ),
            (
                "Collision.java",
                "package b; import a.value; import static a.A.*; class Collision { int typeCall(){return value();} }",
            ),
            ("Parent.java", "package b; class Parent { private int value(){return 0;} }"),
            (
                "Child.java",
                "package b; import static a.A.value; class Child extends Parent { int privateCall(){return value();} }",
            ),
            (
                "Variadic.java",
                "package b; import static a.A.sum; class Variadic { int spreadCall(){return sum(1, /* skip */ 2, 3);} int emptyCall(){return sum();} }",
            ),
            (
                "Maths.java",
                "package b; import static a.A.*; import static java.lang.Math.*; class Maths { int instance(){return abs(-1);} int arity(){return max(1,2);} }",
            ),
        ],
    )?;
    for name in [
        "fieldCall",
        "paramCall",
        "typeCall",
        "privateCall",
        "spreadCall",
        "emptyCall",
        "instance",
        "arity",
    ] {
        let from = node(&project, name)?.id;
        let mut calls = project.references.iter().filter(|r| r.from == from);
        let target =
            calls.find_map(|r| r.target.declaration()).map(|id| &project.declarations[id.index()]);
        if matches!(name, "instance" | "arity") {
            assert!(target.is_none(), "{name}");
        } else {
            let target = target.with_context(|| format!("missing call {name}"))?;
            assert_eq!(project.files[target.file.index()].path, "A.java", "{name}");
            assert_eq!(target.syntax.kind, Kind::Method);
        }
    }
    Ok(())
}
