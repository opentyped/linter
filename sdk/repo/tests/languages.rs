//! One program, written in every language: rules have to see the same thing in each.

use std::{fs, path::Path};

use anyhow::{Result, ensure};
use graph::{Graph, Kind, Node, Shape, Target};
use repo::Repo;

/// The shapes of `save`, in order. Literals and comments differ with the syntax around them.
const CODE: &str = "branch return arm call arm call \
    loop match arm call arm call closure call call";

/// The graph of the program in each language there is a file for.
fn graphs() -> Result<Vec<(String, Graph)>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cache = Path::new(env!("CARGO_TARGET_TMPDIR")).join("modules");
    let mut graphs = Vec::new();
    for language in fs::read_dir(root.join("../../languages"))? {
        let path = language?.path();
        let name = path.file_stem().and_then(|name| name.to_str()).unwrap_or_default().to_owned();
        let program = root.join("tests/languages").join(&name);
        ensure!(program.is_dir(), "no program in {name} proves that it is read as the others are");
        let repo = Repo::open(&program, &cache)?;
        graphs.push((name, repo.graph(&repo.current()?)?));
    }
    Ok(graphs)
}

fn node<'a>(graph: &'a Graph, name: &str) -> &'a Node {
    let mut nodes = graph.nodes.iter();
    let named = |node: &&Node| node.name.eq_ignore_ascii_case(name) && node.kind != Kind::File;
    nodes.find(|node| named(node) && node.kind != Kind::Impl).expect(name)
}

#[test]
fn declarations_are_the_same() -> Result<()> {
    for (language, graph) in graphs()? {
        let save = node(&graph, "save");
        assert!(graph.files.iter().all(|file| !file.broken), "{language}");
        assert_eq!(save.kind, Kind::Method, "{language}");
        assert_eq!(save.signature.of.as_deref(), Some("Wallet"), "{language}");
        let params: Vec<&str> = save.signature.params.iter().map(|one| &*one.name).collect();
        assert_eq!(params, ["conn", "count"], "{language}");
        assert_eq!(node(&graph, "total").signature.of.as_deref(), Some("Wallet"), "{language}");
        assert!(node(&graph, "Wallet").kind.is_type(), "{language}");
        assert!(save.public, "{language}");
        let mut hide = graph.nodes.iter().filter(|node| node.name.to_lowercase().ends_with("hide"));
        assert!(hide.all(|node| !node.public && node.kind == Kind::Method), "{language}");
        assert!(matches!(node(&graph, "LIMIT").kind, Kind::Constant | Kind::Variable));
    }
    Ok(())
}

#[test]
fn code_is_the_same() -> Result<()> {
    for (language, graph) in graphs()? {
        let save = node(&graph, "save");
        let syntax = &graph.files[save.file as usize].syntax;
        let inside = syntax.iter().filter(|one| one.node == save.id);
        let plain = inside.filter(|one| !matches!(one.shape, Shape::Literal | Shape::Comment));
        let shapes: Vec<&str> = plain.map(|one| one.shape.as_str()).collect();
        assert_eq!(shapes.join(" "), CODE, "{language}");
        // Both arms are right under the branch, however the language nests them.
        let branch = syntax.iter().position(|one| one.shape == Shape::Branch);
        let arms = syntax.iter().filter(|one| one.parent.map(|at| at as usize) == branch);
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
            let to = node(&graph, to);
            let found = graph.dependencies(node(&graph, from));
            let found = found.iter().find(|reference| reference.to == Some(to.id));
            let target = found.map(|reference| reference.target.clone());
            assert_eq!(target, Some(Target::File(to.file)), "{language}: {from} uses {}", to.name);
        }
    }
    Ok(())
}
