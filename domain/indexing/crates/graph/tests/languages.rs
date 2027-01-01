//! One program, written in every language: rules have to see the same thing in each.

use std::{collections::HashSet, fs, path::Path};

use anyhow::{Context as _, Result, ensure};
use download::Cache;
use git2::Repository;
use graph::{Declaration, DeclarationId, FileId, Graph, Kind, Reference, Shape, Target};
use itertools::Itertools as _;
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
        assert!(save.syntax.is_public(), "{language}");
        let mut hide = graph
            .declarations
            .iter()
            .filter(|node| node.syntax.name.to_lowercase().ends_with("hide"));
        assert!(
            hide.all(|node| !node.syntax.is_public() && node.syntax.kind == kind),
            "{language}"
        );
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
        let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs").join(&language);
        for file in graph.files.iter().filter(|file| file.has_code()) {
            let code = fs::read_to_string(programs.join(&file.path))?;
            let declarations = graph.declarations_of(file);
            assert_eq!(declarations[0].syntax.source.span, (0..code.len()).into(), "{}", file.path);
            for declaration in declarations {
                let span = declaration.syntax.source.span;
                assert!(code.get(span.start..span.end).is_some(), "{}", file.path);
            }
        }
        let save = &node(&graph, "save")?.syntax;
        assert_eq!(Some(save.source.lead), save.lines.first.previous(), "{language}");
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
                given.syntax.is_public() && given.syntax.kind == Kind::Constant,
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
    let programs = graphs()?;
    let signature = |language: &str, name: &str| -> Result<String> {
        let (_, graph) = programs.iter().find(|(one, _)| one == language).context("no program")?;
        Ok(graph.signature(node(graph, name)?))
    };
    assert_eq!(signature("rust", "save")?, "pub method save(conn: &Conn, count: u32): u32");
    assert_eq!(
        signature("typescript", "save")?,
        "pub method save(conn: Conn, count: number): number"
    );
    assert_eq!(signature("go", "Save")?, "pub method Save(conn: *conn.Conn, count: int): int");
    Ok(())
}

/// Read a generated example in its own temporary Git repository.
fn graph(name: &str, files: &[(&str, &str)]) -> Result<Graph> {
    let place =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}-{}", std::process::id()));
    fs::create_dir(&place)?;
    let result = write_and_read_repository(&place, files);
    let cleanup = fs::remove_dir_all(&place);
    let graph = result?;
    cleanup?;
    Ok(graph)
}

fn write_and_read_repository(place: &Path, files: &[(&str, &str)]) -> Result<Graph> {
    Repository::init(place)?;
    for (path, text) in files {
        let file = place.join(path);
        fs::create_dir_all(file.parent().context("missing fixture directory")?)?;
        fs::write(file, text)?;
    }
    read(place, &Cache::locate()?, &runtime::start()?)
}

/// What runs tests knows one by its mark: so is it known here, and what it names is named by a test.
#[test]
fn a_test_is_known_by_its_mark() -> Result<()> {
    let java = "class Shop {\n  @Test void sells() { pay(); }\n  @Deprecated void pay() {}\n}\n";
    let kotlin = "@Test\nfun buys() { give() }\n\n@Testing\nfun give() {}\n";
    let csharp = "class Bank {\n  [Theory, Skip]\n  void Lends() { Keep(); }\n  [Obsolete]\n  void Keep() {}\n}\n";
    let graph = graph(
        "marked",
        &[
            ("Shop.java", java),
            ("Buys.kt", kotlin),
            ("Bank.cs", csharp),
            ("src/lib.rs", "#[cfg(test)] mod helpers;"),
            ("src/helpers.rs", "mod data; fn fixture() {}"),
            ("src/helpers/data.rs", "fn sample() {}"),
            ("src/helpers.py", "def produce(): pass"),
            ("src/helpers/data.ts", "export function deliver() {}"),
            ("src/helpers2.rs", "fn normal() {}"),
            ("mixed.rs", "#[test] fn one() {} #[test] fn two() {}\nfn production() {}\n"),
        ],
    )?;
    let mixed = &graph.files[node(&graph, "production")?.file.index()];
    assert_eq!(graph.declarations_of(mixed)[0].syntax.size(), 1);
    for name in ["fixture", "sample"] {
        assert!(node(&graph, name)?.test, "{name}");
    }
    for name in ["produce", "deliver", "normal"] {
        assert!(!node(&graph, name)?.test, "{name}");
    }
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

mod kotlin {
    use super::*;

    #[test]
    fn lambda_bindings_do_not_hide_surrounding_calls() -> Result<()> {
        let prices = "package shop.core\nfun quote(): String = \"tea\"\n";
        let views = r"package shop.web
import shop.core.quote as cost
fun render(items: List<String>): String {
    val before = cost()
    val labels = items.map { cost -> cost.trim() }
    val copies = items.map { val cost = it; cost.trim() }
    return before + labels + copies + cost()
}
";
        let project = graph("kotlin-lambda", &[("Prices.kt", prices), ("Views.kt", views)])?;
        let quote = node(&project, "quote")?.id;
        let render = node(&project, "render")?.id;
        let calls = project.references.iter().filter(|reference| {
            reference.from == render && reference.target.declaration() == Some(quote)
        });
        assert_eq!(calls.map(|call| u32::from(call.line)).collect::<Vec<_>>(), [4, 7]);
        Ok(())
    }

    #[test]
    fn qualified_calls_pick_the_declaration_in_a_multi_file_package() -> Result<()> {
        let files = [
            ("Prices.kt", "package shop.core\nfun quote() = shop.web.render().trim()\n"),
            ("Views.kt", "package shop.web\nfun render() = \"tea\"\n"),
            ("Help.kt", "package shop.web\nfun help() = \"?\"\n"),
        ];
        let project = graph("kotlin-qualified", &files)?;
        let quote = node(&project, "quote")?.id;
        let render = node(&project, "render")?.id;
        let call =
            project.references.iter().find(|r| r.from == quote && r.name.text == "shop.web.render");
        assert_eq!(call.context("missing qualified call")?.target.declaration(), Some(render));
        Ok(())
    }
}

mod python {
    use super::*;

    fn imported_calls(name: &str, client: &str) -> Result<Vec<u32>> {
        let project =
            graph(name, &[("prices.py", "def quote(): return []\n"), ("views.py", client)])?;
        let quote = node(&project, "quote")?.id;
        let render = node(&project, "render")?.id;
        let calls = project.references.iter().filter(|reference| {
            reference.from == render && reference.target.declaration() == Some(quote)
        });
        Ok(calls.map(|reference| u32::from(reference.line)).collect())
    }

    #[test]
    fn comprehension_targets_hide_only_the_result_and_following_clauses() -> Result<()> {
        let client = r"from prices import quote as cost
def render(items):
    before = cost()
    values = [cost()
              for cost in cost()
              if cost()
              for item in cost()]
    keys = {cost() for cost, value in items}
    pairs = {cost(): cost() for cost in items}
    stream = (cost() for cost in items)
    return cost(), [cost() for cost in items]
";
        assert_eq!(imported_calls("python-comprehensions", client)?, [3, 5, 11]);
        Ok(())
    }

    #[test]
    fn lambda_parameters_hide_only_the_body() -> Result<()> {
        let client = r"from prices import quote as cost
def render():
    before = cost()
    apply = lambda cost: cost()
    default = lambda cost=cost(): cost()
    args = lambda *cost: cost
    kwargs = lambda **cost: cost
    return cost(), (lambda cost: cost())
";
        assert_eq!(imported_calls("python-lambdas", client)?, [3, 5, 8]);
        Ok(())
    }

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
    fn standard_packages_match_whole_roots_only() -> Result<()> {
        let code = r#"package shop
import (
    _ "fmt"
    _ "context"
    _ "net/http"
    _ "os/exec"
    _ "archive/zip"
    _ "netty/http"
    _ "archive/private"
    _ "private"
    _ "local/tools"
    _ "example.org/missing"
)
"#;
        let graph = graph("go-library", &[("shop.go", code)])?;
        let target = |name: &str| -> Result<&Target> {
            let mut imports = graph.references.iter().filter(|one| one.imported);
            let found = imports.find(|one| one.name.text == name);
            Ok(&found.with_context(|| format!("missing import {name}"))?.target)
        };
        for (name, root) in [
            ("fmt", "fmt"),
            ("context", "context"),
            ("net/http", "net"),
            ("os/exec", "os"),
            ("archive/zip", "archive/zip"),
        ] {
            assert_eq!(target(name)?, &Target::Library(root.to_owned()), "{name}");
        }
        for name in
            ["netty/http", "archive/private", "private", "local/tools", "example.org/missing"]
        {
            assert_eq!(target(name)?, &Target::Unknown, "{name}");
        }
        Ok(())
    }

    #[test]
    fn locals_hide_a_parameter_only_in_their_own_scope() -> Result<()> {
        let code = r"package shop
type Wallet struct{}
func (*Wallet) Save() {}
func pay(p *Wallet, other []*Card, ch chan *Card, x any, wallets []*Wallet, incoming chan *Wallet) {
    p.Save()
    if p := other[0]; p != nil { p.Save() } else { p.Save() }
    p.Save()
    for _, p := range other { p.Save() }
    p.Save()
    for p := other[0]; p != nil; p = nil { p.Save() }
    p.Save()
    switch p := other[0]; p { default: p.Save() }
    p.Save()
    switch p := x.(type) { case *Card: p.Save() }
    p.Save()
    select { case p := <-ch: p.Save()
             default: p.Save() }
    p.Save()
    func(p *Card) { p.Save() }(other[0])
    p.Save()
    for _, p = range wallets { p.Save() }
    select { case p = <-incoming: p.Save() }
}
type Card struct{}
func (*Card) Save() {}
";
        let graph = graph("go-local-scopes", &[("shop.go", code)])?;
        let save = node(&graph, "Save")?.id;
        let calls = graph.references.iter().filter(|one| one.target.declaration() == Some(save));
        let lines: Vec<_> = calls.map(|one| one.line).collect();
        assert_eq!(lines, [5u32, 7, 9, 11, 13, 15, 17, 18, 20, 21, 22].map(Line::from));
        Ok(())
    }

    fn check_wallet_calls(name: &str, pay: &str, expected: &[(u32, &str)]) -> Result<()> {
        let code = format!(
            "package shop
{pay}
type Wallet struct{{}}
func (Wallet) Save() int {{ return 1 }}
func (Wallet) Card() Card {{ return Card{{}} }}
type Card struct{{}}
func (Card) Save() int {{ return 2 }}
"
        );
        let graph = graph(name, &[("shop.go", &code)])?;
        let wallet = node(&graph, "Wallet")?.id;
        let mut calls = Vec::new();
        for reference in graph.references.iter().filter(|r| r.name.text.starts_with("p.")) {
            let id = reference.target.declaration().context("missing method")?;
            let method = &graph.declarations[id.index()];
            assert!(reference.called);
            assert_eq!(method.types.owner, Some(wallet));
            assert_eq!(reference.name.text, format!("p.{}", method.syntax.name));
            calls.push((u32::from(reference.line), method.syntax.name.as_str()));
        }
        assert_eq!(calls, expected);
        Ok(())
    }

    #[test]
    fn case_vars_and_short_declarations_hide_parameters_after_initialization() -> Result<()> {
        let pay = r"func pay(p Wallet, n int, x any, ch chan int) {
    p.Save()
    switch n {
    case 1:
        var p = p.Card()
        p.Save()
    case 2:
        p := p.Card()
        p.Save()
    case 3:
        p.Save()
    default:
        var p Card
        p.Save()
    }
    switch x.(type) { case int: var p Card; p.Save() }
    select { case <-ch: var p Card; p.Save() }
    p.Save()
}";
        check_wallet_calls(
            "go-case-vars",
            pay,
            &[(3, "Save"), (6, "Card"), (9, "Card"), (12, "Save"), (19, "Save")],
        )
    }

    #[test]
    fn grouped_vars_hide_parameters_from_the_end_of_each_spec() -> Result<()> {
        let pay = r"func pay(p Wallet) {
    {
        var (
            _ = p.Save()
            _, p = 0, p.Card()
            _ = p.Save()
        )
        p.Save()
    }
    p.Save()
}";
        check_wallet_calls("go-grouped-vars", pay, &[(5, "Save"), (6, "Card"), (11, "Save")])
    }

    #[test]
    fn named_results_hide_outer_names_only_in_the_function_literal() -> Result<()> {
        let pay = r"func pay(p Wallet) {
    func() (p Card) { p.Save(); return }()
    func(p Card) { p.Save() }(p.Card())
    func() (q Card) { p.Save(); return }()
    p.Save()
}";
        check_wallet_calls("go-named-results", pay, &[(4, "Card"), (5, "Save"), (6, "Save")])
    }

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

    fn call_targets<'a>(graph: &'a Graph, path: &str) -> Result<Vec<(&'a str, &'a str)>> {
        let file = graph.file(path).context("missing caller")?;
        let calls = graph.references_of(file).iter().filter(|r| r.called);
        Ok(calls
            .filter_map(|r| {
                let target = &graph.declarations[r.target.declaration()?.index()];
                Some((r.name.text.as_str(), graph.path(target)))
            })
            .collect())
    }

    fn imported_files(graph: &Graph) -> Vec<&str> {
        graph
            .references
            .iter()
            .filter(|r| r.imported)
            .filter_map(|r| r.target.file())
            .map(|file| graph.files[file.index()].path.as_str())
            .collect()
    }

    const SHOP: (&str, &str) = ("go.mod", "module example.com/shop\n\ngo 1.24\n");
    const WALLET: (&str, &str) =
        ("db/wallet.go", "package store\ntype Wallet struct{}\nfunc (Wallet) Save() {}\n");
    const IMPLICIT: (&str, &str) = (
        "implicit.go",
        r#"package shop
import "example.com/shop/db"
func pay(p store.Wallet) { p.Save() }
"#,
    );

    #[test]
    fn an_empty_external_test_file_cannot_name_a_package_import() -> Result<()> {
        for test in ["db/a_test.go", "db/z_test.go"] {
            let graph = graph(
                "go-package-name",
                &[SHOP, WALLET, (test, "package store_test\n"), IMPLICIT],
            )?;
            assert_eq!(imported_files(&graph), ["db/wallet.go"], "{test}");
            assert_eq!(
                call_targets(&graph, "implicit.go")?,
                [("p.Save", "db/wallet.go")],
                "{test}"
            );
        }
        Ok(())
    }

    #[test]
    fn external_tests_never_supply_a_package_name_or_its_declarations() -> Result<()> {
        let decoy = "package store_test\ntype Wallet struct{}\nfunc (Wallet) Save() {}\n";
        let explicit = r#"package shop
import account "example.com/shop/db"
func charge(p account.Wallet) { p.Save() }
"#;
        let check = r#"package store_test
import "example.com/shop/db"
func check(p store.Wallet, q Wallet) { p.Save(); q.Save() }
"#;
        for test in ["db/a_test.go", "db/z_test.go"] {
            let graph = graph(
                "go-external-tests",
                &[
                    SHOP,
                    WALLET,
                    ("db/work.go", "package store\nfunc local(p Wallet) { p.Save() }\n"),
                    (test, decoy),
                    ("db/y_test.go", check),
                    IMPLICIT,
                    ("explicit.go", explicit),
                ],
            )?;
            for path in ["implicit.go", "explicit.go", "db/work.go"] {
                assert_eq!(
                    call_targets(&graph, path)?,
                    [("p.Save", "db/wallet.go")],
                    "{test} {path}"
                );
            }
            assert_eq!(imported_files(&graph), ["db/wallet.go"; 3], "{test}");
            assert_eq!(
                call_targets(&graph, "db/y_test.go")?,
                [("p.Save", "db/wallet.go"), ("q.Save", test)],
                "{test}"
            );
        }
        Ok(())
    }

    #[test]
    fn internal_test_methods_cannot_supply_production_calls() -> Result<()> {
        let wallet = r"package store
type Base struct{}
func (Base) Check() {}
type Wallet struct{ Base }
func (Wallet) Save() {}
func (Wallet) hide() {}
";
        let test = r"package store
func (Wallet) Check() {}
func helper() {}
";
        let check = r"package store
func check(p Wallet) { p.Save(); p.hide(); p.Check(); helper() }
";
        let pay = r#"package shop
import "example.com/shop/db"
func pay(p store.Wallet) { p.Save(); p.Check() }
"#;
        let charge = r#"package shop
import account "example.com/shop/db"
func charge(p account.Wallet) { p.Save(); p.Check() }
"#;
        for path in ["db/a_test.go", "db/z_test.go"] {
            let graph = graph(
                "go-internal-tests",
                &[
                    SHOP,
                    ("db/wallet.go", wallet),
                    ("db/work.go", "package store\nfunc local(p Wallet) { p.Save(); p.Check() }\n"),
                    (path, test),
                    ("db/y_test.go", check),
                    ("pay.go", pay),
                    ("charge.go", charge),
                ],
            )?;
            assert_eq!(imported_files(&graph), ["db/wallet.go"; 2], "{path}");
            for caller in ["pay.go", "charge.go", "db/work.go"] {
                let calls = call_targets(&graph, caller)?;
                assert!(calls.contains(&("p.Save", "db/wallet.go")), "{path} {caller}");
                assert!(calls.iter().all(|(_, file)| *file == "db/wallet.go"), "{calls:?}");
            }
            assert_eq!(
                call_targets(&graph, "db/y_test.go")?,
                [
                    ("p.Save", "db/wallet.go"),
                    ("p.hide", "db/wallet.go"),
                    ("p.Check", path),
                    ("helper", path)
                ],
                "{path}"
            );
        }
        Ok(())
    }

    #[test]
    fn external_tests_see_exported_test_methods_only_in_the_package_under_test() -> Result<()> {
        let wallet = r"package store
type Base struct{}
func (Base) Check() {}
type Wallet struct{ Base }
func (Wallet) Save() {}
";
        let caller = |package: &str| {
            format!(
                r#"package {package}_test
import "example.com/shop/db"
func verify(p store.Wallet) {{ p.Save(); p.Check() }}
"#
            )
        };
        let graph = graph(
            "go-test-imports",
            &[
                SHOP,
                ("db/wallet.go", wallet),
                ("db/export_test.go", "package store\nfunc (Wallet) Check() {}\n"),
                ("db/external_test.go", &caller("store")),
                ("shop.go", "package shop\n"),
                ("shop_test.go", &caller("shop")),
            ],
        )?;
        assert_eq!(
            call_targets(&graph, "db/external_test.go")?,
            [("p.Save", "db/wallet.go"), ("p.Check", "db/export_test.go")]
        );
        let calls = call_targets(&graph, "shop_test.go")?;
        assert!(calls.contains(&("p.Save", "db/wallet.go")));
        assert!(calls.iter().all(|(_, file)| *file == "db/wallet.go"), "{calls:?}");
        Ok(())
    }

    #[test]
    fn duplicate_test_method_does_not_make_a_production_method_ambiguous() -> Result<()> {
        let graph = graph(
            "go-duplicate-test-method",
            &[
                ("wallet.go", "package store\ntype Wallet struct{}\nfunc (Wallet) Save() {}\n"),
                ("wallet_test.go", "package store\nfunc (Wallet) Save() {}\n"),
                ("pay.go", "package store\nfunc pay(p Wallet) { p.Save() }\n"),
            ],
        )?;
        assert_eq!(call_targets(&graph, "pay.go")?, [("p.Save", "wallet.go")]);
        Ok(())
    }

    #[test]
    fn test_only_names_are_unavailable_to_production_even_in_the_same_package() -> Result<()> {
        let graph = graph(
            "go-test-only",
            &[
                SHOP,
                ("db/test.go", "package store\nfunc Live() {}\n"),
                ("db/a_test.go", "package store\nfunc Hidden() {}\n"),
                ("db/local.go", "package store\nfunc local() { Live(); Hidden() }\n"),
                (
                    "pay.go",
                    "package shop\nimport s \"example.com/shop/db\"\nfunc pay() { s.Live(); s.Hidden() }\n",
                ),
            ],
        )?;
        assert_eq!(call_targets(&graph, "db/local.go")?, [("Live", "db/test.go")]);
        assert_eq!(call_targets(&graph, "pay.go")?, [("example.com/shop/db.Live", "db/test.go")]);
        Ok(())
    }

    #[test]
    fn imported_parameter_uses_the_defining_package() -> Result<()> {
        let code = r#"package app
import "example.com/app/db"
type Conn struct{}
func (c Conn) Save() {}
func run(conn *conn.Conn) { conn.Save(); conn.hide() }
type Alias = conn.Conn
type Chain = Alias
type Defined conn.Conn
type Loop = Loop
func through(a *Chain) { a.Save(); a.hide() }
func separate(d Defined) { d.Save() }
func invalid(l Loop) { l.Save() }
"#;
        let graph = graph(
            "go-imported-parameter",
            &[
                ("go.mod", "module example.com/app\n\ngo 1.24\n"),
                ("db/type.go", "package conn\ntype Conn struct{}\n"),
                ("db/save.go", "package conn\nfunc (c Conn) Save() {}\nfunc (c Conn) hide() {}\n"),
                ("use.go", code),
            ],
        )?;
        assert!(!graph.references.iter().any(|r| r.name.text == "conn.hide"));
        let calls: Vec<_> =
            graph.references.iter().filter(|r| r.name.text == "conn.Save").collect();
        assert_eq!(calls.len(), 1);
        let id = calls[0].target.declaration().context("missing imported method")?;
        let called = |name: &str| {
            graph
                .references
                .iter()
                .filter(|r| r.name.text == name)
                .find_map(|r| r.target.declaration())
        };
        assert_eq!(called("a.Save"), Some(id));
        for missing in ["a.hide", "d.Save", "l.Save"] {
            assert_eq!(called(missing), None, "{missing}");
        }
        let method = &graph.declarations[id.index()];
        assert_eq!(method.syntax.name, "Save");
        assert_eq!(graph.files[method.file.index()].path, "db/save.go");
        Ok(())
    }
}

#[test]
fn rust_method_calls_follow_owned_and_borrowed_parameter_types() -> Result<()> {
    let code = r"struct Wallet { save: bool }
struct Card;
impl Wallet { fn save(&self) {} }
impl Card { fn save(&self) {} }
fn pay(p: Wallet, other: &Card) {
    p.save();
    {
        let p = other;
        p.save();
    }
    p.save();
    let _ = p.save;
    p.missing();
    other.save();
}
fn unknown(p: Missing) { p.save(); }
";
    let graph = graph("rust-parameter-methods", &[("lib.rs", code)])?;
    let pay = node(&graph, "pay")?.id;
    let wallet = Some(node(&graph, "Wallet")?.id);
    let card = Some(node(&graph, "Card")?.id);
    let mut calls = Vec::new();
    for reference in &graph.references {
        let name = reference.name.text.as_str();
        if name.starts_with("p.") || name.starts_with("other.") {
            assert_eq!(reference.from, pay);
            assert!(reference.called);
            let id = reference.target.declaration().context("missing method")?;
            let method = &graph.declarations[id.index()];
            assert_eq!(method.syntax.kind, Kind::Method);
            assert_eq!(method.syntax.name, "save");
            calls.push((reference.line, name, method.types.owner));
        }
    }
    assert_eq!(
        calls,
        [
            (Line::from(6u32), "p.save", wallet),
            (Line::from(11u32), "p.save", wallet),
            (Line::from(14u32), "other.save", card),
        ]
    );
    Ok(())
}

#[test]
fn rust_receiver_calls_obey_lexical_bindings() -> Result<()> {
    let code = r"
struct Reader;
struct Other;
impl Reader { fn read(&self) -> Other { Other } }
impl Other { fn read(&self) {} }
fn run(input: &mut Reader, replacement: Other) {
    input.read();
    let f = |input: Other| input.read();
    input.read();
    { let input = input.read(); input.read(); }
    input.read();
    for input in [replacement] { input.read(); }
    input.read();
    match replacement { input => input.read() }
    input.read();
    if let Some(input) = Some(replacement) { input.read(); }
    input.read();
}
";
    let graph = graph("rust-binding-scopes", &[("lib.rs", code)])?;
    let owner = node(&graph, "Reader")?.id;
    let mut lines = Vec::new();
    for call in graph.references.iter().filter(|r| r.name.text == "input.read") {
        let target = call.target.declaration().context("unresolved reader")?;
        assert_eq!(graph.declarations[target.index()].types.owner, Some(owner));
        assert!(call.called);
        lines.push(call.line);
    }
    assert_eq!(lines, [7u32, 9, 10, 11, 13, 15, 17].map(Line::from));
    Ok(())
}

#[test]
fn rust_receiver_calls_require_one_inherent_instance_method() -> Result<()> {
    let code = r"
struct Sink;
trait Output { fn write(&self); fn flush(&self); }
impl Output for Sink { fn write(&self) {} fn flush(&self) {} }
impl Sink {
    fn write(&self) {}
    fn open() -> Self { Self }
    fn copy(_from: Sink) {}
    fn duplicate(&self) {}
}
impl Sink { fn duplicate(&self) {} }
fn run(value: &Sink) {
    value.write();
    value.open();
    value.copy(value);
    value.flush();
    value.duplicate();
    value.nested.write();
    let callback = value.write;
    (value.write)();
}
";
    let graph = graph("rust-instance-methods", &[("lib.rs", code)])?;
    let mut calls = graph.references.iter().filter(|r| r.name.text.starts_with("value."));
    let found = calls.next().context("missing inherent method")?;
    assert_eq!(found.name.text, "value.write");
    assert!(found.called);
    let id = found.target.declaration().context("unresolved inherent method")?;
    assert_eq!(graph.declarations[id.index()].syntax.lines.first, Line::from(6u32));
    assert_eq!(calls.count(), 0);
    Ok(())
}

#[test]
fn rust_receivers_follow_aliases_without_guessing_at_wrappers_or_generics() -> Result<()> {
    let code = r"
struct Sink;
impl Sink { fn send<T>(&self, _: T) {} }
type Output = Sink;
type Channel = Output;
type Cycle = Cycle;
type Many = Vec<Sink>;
fn dispatch(to: &Channel) { to.send::<u8>(1); }
fn opaque<Sink>(to: Sink) { to.send(1); }
fn cycle(to: Cycle) { to.send(1); }
fn wrapper(to: Many) { to.send(1); }
";
    let graph = graph("rust-receiver-aliases", &[("lib.rs", code)])?;
    let send = node(&graph, "send")?.id;
    let calls: Vec<_> = graph
        .references
        .iter()
        .filter(|r| r.target.declaration() == Some(send))
        .map(|r| (r.from, r.name.text.as_str(), r.called))
        .collect();
    assert_eq!(calls, [(node(&graph, "dispatch")?.id, "to.send", true)]);
    Ok(())
}

#[test]
fn rust_receiver_calls_use_declared_types_across_modules() -> Result<()> {
    let source = r"
mod left;
mod right;
use left::Writer as Left;
fn use_both(a: Left, b: &right::Writer) {
    a.write();
    b.write();
    b.private();
}
";
    let left = "pub struct Writer;\nimpl Writer { pub fn write(&self) {} }\n";
    let right = "pub struct Writer;\nimpl Writer { pub fn write(&self) {} fn private(&self) {} }\n";
    let graph = graph(
        "rust-receiver-owners",
        &[("lib.rs", source), ("left.rs", left), ("right.rs", right)],
    )?;
    let calls = graph
        .references
        .iter()
        .filter(|r| r.name.text.starts_with("a.") || r.name.text.starts_with("b."));
    let mut actual = Vec::new();
    for call in calls {
        let id = call.target.declaration().context("missing method")?;
        let method = &graph.declarations[id.index()];
        assert_eq!(method.syntax.kind, Kind::Method);
        assert!(call.called);
        actual.push((call.name.text.as_str(), graph.path(method)));
    }
    assert_eq!(actual, [("a.write", "left.rs"), ("b.write", "right.rs")]);
    Ok(())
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
fn java_qualified_calls_and_method_references_reach_the_method() -> Result<()> {
    let item = "package shop; public class Item { public static <T> int load(){ return 1; } }";
    let code = r"package client;
import shop.Item;
import java.util.function.IntSupplier;
class Main {
    int qualified() { return shop.Item.load(); }
    int direct() { return Item.load(); }
    int explicit() { return Item.<String>load(); }
    int nested() { return shop.Item.<java.util.List<String>> /* name */ load(); }
    IntSupplier deferred() { return Item::load; }
    IntSupplier bound() { return this::direct; }
}";
    let project = graph("java-qualified", &[("Item.java", item), ("Main.java", code)])?;
    for (caller, method) in [
        ("qualified", "load"),
        ("direct", "load"),
        ("explicit", "load"),
        ("nested", "load"),
        ("deferred", "load"),
        ("bound", "direct"),
    ] {
        let from = node(&project, caller)?.id;
        let to = node(&project, method)?.id;
        let mut calls = project.references.iter().filter(|one| one.from == from);
        let called = !matches!(caller, "deferred" | "bound");
        assert!(
            calls.any(|r| r.called == called && r.target.declaration() == Some(to)),
            "{caller}"
        );
    }
    Ok(())
}

#[test]
fn java_local_names_only_hide_imports_inside_their_scope() -> Result<()> {
    let item = "package shop; public class Item { public static void load() {} }";
    let code = r"package client;
import shop.Item;
class Main {
    void run(Other[] items) {
        Item.load();
        { Other Item = items[0]; Item.load(); }
        Item.load();
        for (Other Item : items) { Item.load(); }
        Item.load();
        for (Other Item = items[0]; Item != null; Item = null) { Item.load(); }
        Item.load();
        java.util.function.Consumer<Other> c = Item -> Item.load();
        Item.load();
        java.util.function.Consumer<Other> d = (Other Item) -> Item.load();
        Item.load();
    }
}
class Other { void load() {} }";
    let project = graph("java-blocks", &[("Item.java", item), ("Main.java", code)])?;
    let run = node(&project, "run")?.id;
    let calls = project.references.iter().filter(|one| one.from == run);
    let lines: Vec<_> = calls
        .filter_map(|one| {
            let target = &project.declarations[one.target.declaration()?.index()];
            let file = &project.files[target.file.index()];
            (file.path == "Item.java" && target.syntax.name == "load").then_some(one.line)
        })
        .collect();
    assert_eq!(lines, [5u32, 7, 9, 11, 13, 15].map(Line::from));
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
                "Over.java",
                "package b; class Over extends Base {
                    int value(int n){return n;}
                    int noArgument(){return value();}
                    int onThis(){return this.value();}
                    int withArgument(){return value(5);}
                }",
            ),
            (
                "Outer.java",
                "package b; class Outer {
                    int value(){return 2;}
                    class Inner extends Base { int nested(){return value();} }
                    class Parent { int value(String s){return 3;} }
                    class Nested extends Parent {
                        int value(int n){return n;}
                        int clash(){return this.value(\"one\");}
                        int plain(){return value(5);}
                    }
                }",
            ),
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
    for (caller, file) in [
        ("explicit", "A.java"),
        ("wildcard", "A.java"),
        ("local", "D.java"),
        ("qualified", "D.java"),
        ("inherited", "Base.java"),
        ("noArgument", "Base.java"),
        ("onThis", "Base.java"),
        ("withArgument", "Over.java"),
        ("nested", "Base.java"),
    ] {
        let id = single_call_target(&project, caller, "value")?
            .with_context(|| format!("unresolved {caller}"))?;
        let declaration = &project.declarations[id.index()];
        assert_eq!(declaration.syntax.name, "value", "{caller}");
        assert_eq!(project.files[declaration.file.index()].path, file, "{caller}");
    }
    assert_eq!(single_call_target(&project, "ambiguous", "pick")?, None);
    assert_eq!(single_call_target(&project, "competing", "value")?, None);
    assert_eq!(single_call_target(&project, "clash", "value")?, None);
    assert_eq!(single_call_target(&project, "plain", "value")?, None);
    Ok(())
}

#[test]
fn java_overloads_match_arity_but_respect_distinct_type_imports() -> Result<()> {
    let project = graph(
        "local-overloads",
        &[
            (
                "Arguments.java",
                "package b; class Arguments {
                    int value(){ return 0; }
                    int value(int a){ return a; }
                    int value(int a, int b){ return a + b; }
                    int readNone(){ return this.value(); }
                    int readOne(){ return value(1); }
                    int readTwo(){ return this.value(1,2); }
                }",
            ),
            ("alpha/Option.java", "package alpha; public class Option {}"),
            ("beta/Option.java", "package beta; public class Option {}"),
            (
                "Importer.java",
                "package b; import alpha.Option; class Importer { int pick(Option p){return 1;} }",
            ),
            (
                "Receiver.java",
                "package b; import beta.Option; class Receiver extends Importer {
                    int pick(Option p){return 2;}
                    int fromParent(){return pick(new alpha.Option());}
                }",
            ),
        ],
    )?;
    let arguments = node(&project, "Arguments")?.id;
    for (name, count) in [("readNone", 0), ("readOne", 1), ("readTwo", 2)] {
        let id = single_call_target(&project, name, "value")?.context("missing overload")?;
        let method = &project.declarations[id.index()];
        assert_eq!(method.types.owner, Some(arguments), "{name}");
        assert_eq!(method.syntax.name, "value", "{name}");
        assert_eq!(method.syntax.signature.params.len(), count, "{name}");
    }
    assert_eq!(single_call_target(&project, "fromParent", "pick")?, None);
    Ok(())
}

fn single_call_target(
    project: &Graph,
    caller: &str,
    method: &str,
) -> Result<Option<DeclarationId>> {
    let from = node(project, caller)?.id;
    let call = project
        .references
        .iter()
        .filter(|r| r.from == from && r.called && r.name.text == method)
        .exactly_one()
        .ok()
        .with_context(|| format!("expected one call to {method} in {caller}"))?;
    Ok(call.target.declaration())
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
