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
        fs::write(place.join(path), text)?;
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
