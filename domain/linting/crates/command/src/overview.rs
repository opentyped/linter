//! The whole project at once: its layers, what each is for, how large it is and what it uses.

mod extent;
mod size;
mod top;

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Display, Formatter},
};

use anyhow::Result;
use arch::{Arch, Setup};
use graph::{DeclarationId, File, Graph, Reference, Target};
use host::{Repository, locate};
use spec::{Chain, Description, Glob, Instance, Layer, Spec};

use self::{extent::Extent, size::Size, top::Top};

/// The whole project at once: the layers as the spec nests them, with how large each is and which others it uses;
/// what is in no layer, by where it is at the top; and how much the spec ignores.
#[derive(Debug)]
pub struct Overview {
    /// The spec, whose layers are told as it nests them.
    spec: Spec,
    /// How much there is of each layer that a file is in, by its chain.
    extents: BTreeMap<Chain, Extent>,
    /// The layers each uses, by its chain: where the layers of a file of it and of one it uses part.
    uses: BTreeMap<Chain, BTreeSet<Chain>>,
    /// How large what is in no layer is, by where it is at the top.
    tops: BTreeMap<Top, Size>,
    /// How many files the spec ignores.
    ignored: usize,
}

impl Overview {
    /// That of `arch`. Each file is placed once.
    ///
    /// # Errors
    ///
    /// When it is not locked, or cannot be read.
    pub(crate) fn of(arch: &Arch) -> Result<Self> {
        let Repository { spec, graph, .. } = Setup::locked(arch)?.repository()?;
        let places: Vec<Vec<Instance>> =
            graph.files.iter().map(|file| spec.layers().place(&locate(file))).collect();
        let mut overview = Self {
            spec,
            extents: BTreeMap::new(),
            uses: BTreeMap::new(),
            tops: BTreeMap::new(),
            ignored: graph.ignored.len(),
        };
        for (file, places) in graph.files.iter().zip(&places) {
            overview.add(&file.path, places, lines(&graph, file));
        }
        for (from, to) in uses(&graph, &places) {
            if let Some((from, to)) = parting(from, to) {
                overview.uses.entry(from).or_default().insert(to);
            }
        }
        Ok(overview)
    }

    /// Counts the file at `path`, of `lines`, in each layer of `places`, or at its top when it is in none.
    fn add(&mut self, path: &str, places: &[Instance], lines: usize) {
        if places.is_empty() {
            self.tops.entry(Top::from(path)).or_default().add(lines);
        }
        for instance in places {
            self.extents.entry(instance.chain()).or_default().add(&instance.path, lines);
        }
    }

    /// The line of `layer`, of `chain`: its name, its paths when they are not just its name, how general it says it
    /// is, what it is for, and how large it is and what it uses, when a file is in it.
    fn line(&self, f: &mut Formatter, chain: &Chain, layer: &Layer) -> fmt::Result {
        let indent = "  ".repeat(chain.names().len() - 1);
        let name = layer.name().as_str();
        let paths: Vec<&str> = layer.globs().into_iter().map(Glob::as_str).collect();
        write!(f, "{indent}{name}")?;
        if paths != [name] {
            write!(f, " {}", paths.join(" "))?;
        }
        // Only where it says so: a layer inside it is as general, and does not say it again.
        if let Some(level) = layer.description().and_then(Description::level) {
            write!(f, " [{level}]")?;
        }
        if let Some(description) = layer.description() {
            write!(f, ": {}", description.what())?;
        }
        let several = paths.iter().any(|path| path.contains('*'));
        self.extent(f, chain, several)?;
        writeln!(f)
    }

    /// How much there is of the layer of `chain`, and what it uses, when a file is in it: how many instances of it
    /// there are too, when there can be `several`.
    fn extent(&self, f: &mut Formatter, chain: &Chain, several: bool) -> fmt::Result {
        let Some(extent) = self.extents.get(chain) else { return Ok(()) };
        f.write_str(" (")?;
        if several {
            write!(f, "{} of them, ", extent.instances())?;
        }
        write!(f, "{}", extent.size())?;
        if let Some(uses) = self.uses.get(chain) {
            let uses: Vec<String> = uses.iter().map(ToString::to_string).collect();
            write!(f, "; uses {}", uses.join(", "))?;
        }
        f.write_str(")")
    }
}

/// How many lines `file` of `graph` has: where its first node, the file itself, ends. Of what no language reads, none
/// are known.
fn lines(graph: &Graph, file: &File) -> usize {
    graph.declarations_of(file).first().map_or(0, |node| node.syntax.lines.last as usize)
}

/// The layers of each file and of each it names, test code left out, of those `places` has by file: as the rule
/// `uses` sees it, also where only the package that is named is known. Of what is in several files, any may be
/// meant.
fn uses<'a>(
    graph: &'a Graph,
    places: &'a [Vec<Instance>],
) -> impl Iterator<Item = (&'a [Instance], &'a [Instance])> {
    let file = |node: DeclarationId| graph.declarations[node.index()].file;
    let named = move |reference: &Reference| {
        let to = match (reference.to, &reference.target) {
            (Some(node), _) => file(node),
            (None, Target::File(to)) => *to,
            _ => return None,
        };
        Some((places[file(reference.from) as usize].as_slice(), places[to as usize].as_slice()))
    };
    graph.references.iter().filter(|reference| !reference.test).filter_map(named)
}

/// Where the layers of a file, `from`, and of one it uses, `to`, part: the chain of the layer of each there. Nothing
/// when either is in no layer there, as within one layer, or in none.
fn parting(from: &[Instance], to: &[Instance]) -> Option<(Chain, Chain)> {
    let same = from.iter().zip(to).take_while(|(from, to)| from.layer == to.layer).count();
    Some((from.get(same)?.chain(), to.get(same)?.chain()))
}

/// Each layer, those inside it further in; then what is in no layer, and how many files the spec ignores.
impl Display for Overview {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        for (chain, layer) in self.spec.layers().all() {
            self.line(f, &chain, layer)?;
        }
        if !self.tops.is_empty() {
            writeln!(f, "in no layer:")?;
        }
        for (top, size) in &self.tops {
            writeln!(f, "  {top} ({size})")?;
        }
        if self.ignored > 0 {
            writeln!(f, "not looked at, as arch.spec says: {} files", self.ignored)?;
        }
        Ok(())
    }
}
