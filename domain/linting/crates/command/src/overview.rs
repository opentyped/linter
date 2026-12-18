//! The whole project at once: its layers, what each is for, how large it is and what it uses.

mod size;
mod top;

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Display, Formatter},
};

use anyhow::Result;
use arch::{Arch, Repository, locate};
use graph::{Graph, Target};
use spec::{Chain, Description, Layer, Path, Pattern, Place, Spec};

use self::{size::Size, top::Top};

/// The whole project at once: the layers as the spec nests them, with how large each is and which others it uses;
/// what is in no layer, by where it is at the top; and how much the spec ignores.
#[derive(Debug)]
pub struct Overview {
    /// The spec, whose layers are told as it nests them.
    spec: Spec,
    /// How large each layer is that a file is in, its inner layers' files too, by its chain.
    sizes: BTreeMap<Chain, Size>,
    /// The instances of each layer that a file is in, by its chain.
    instances: BTreeMap<Chain, BTreeSet<Path>>,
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
        let Repository { spec, graph, .. } = arch.project()?;
        let places: Vec<Vec<Place>> =
            graph.files.iter().map(|file| spec.layers().place(&locate(file))).collect();
        let mut overview = Self {
            spec,
            sizes: BTreeMap::new(),
            instances: BTreeMap::new(),
            uses: BTreeMap::new(),
            tops: BTreeMap::new(),
            ignored: graph.ignored.len(),
        };
        for (file, places) in graph.files.iter().zip(&places) {
            let lines = graph.nodes_of(file).first().map_or(0, |node| node.span.last as usize);
            overview.add(&file.path, places, lines);
        }
        for (from, to) in uses(&graph) {
            if let Some((from, to)) = parting(&places[from as usize], &places[to as usize]) {
                overview.uses.entry(from).or_default().insert(to);
            }
        }
        Ok(overview)
    }

    /// Counts the file at `path`, of `lines`, in each layer of `places`, or at its top when it is in none.
    fn add(&mut self, path: &str, places: &[Place], lines: usize) {
        if places.is_empty() {
            self.tops.entry(Top::from(path)).or_default().add(lines);
        }
        let mut chain = Chain::default();
        for place in places {
            chain = chain.plus(&place.layer);
            self.sizes.entry(chain.clone()).or_default().add(lines);
            self.instances.entry(chain.clone()).or_default().insert(place.instance.clone());
        }
    }

    /// The line of `layer`, of `chain`: its name, its paths when they are not just its name, how general it says it
    /// is, what it is for, and how large it is and what it uses, when a file is in it.
    fn line(&self, f: &mut Formatter, chain: &Chain, layer: &Layer) -> fmt::Result {
        let indent = "  ".repeat(chain.names().len() - 1);
        let name = layer.name().as_str();
        let paths: Vec<&str> = layer.patterns().into_iter().map(Pattern::as_str).collect();
        write!(f, "{indent}{name}")?;
        if paths != [name] {
            write!(f, " {}", paths.join(" "))?;
        }
        if let Some(level) = layer.description().and_then(Description::level) {
            write!(f, " [{level}]")?;
        }
        if let Some(description) = layer.description() {
            write!(f, ": {}", description.what())?;
        }
        let several = paths.iter().any(|path| path.contains('*'));
        self.size(f, chain, several)?;
        writeln!(f)
    }

    /// How large the layer of `chain` is, and what it uses, when a file is in it: how many instances of it there
    /// are too, when there can be `several`.
    fn size(&self, f: &mut Formatter, chain: &Chain, several: bool) -> fmt::Result {
        let Some(size) = self.sizes.get(chain) else { return Ok(()) };
        f.write_str(" (")?;
        if several {
            write!(f, "{} of them, ", self.instances.get(chain).map_or(0, BTreeSet::len))?;
        }
        write!(f, "{size}")?;
        if let Some(uses) = self.uses.get(chain) {
            let uses: Vec<String> = uses.iter().map(ToString::to_string).collect();
            write!(f, "; uses {}", uses.join(", "))?;
        }
        f.write_str(")")
    }
}

/// Which file names which other, each once, test code left out: as the rule `uses` sees it, also where only the
/// package that is named is known. Of what is in several files, any may be meant.
fn uses(graph: &Graph) -> BTreeSet<(u32, u32)> {
    let mut uses = BTreeSet::new();
    for reference in graph.references.iter().filter(|reference| !reference.test) {
        let from = graph.nodes[reference.from as usize].file;
        let to = match (reference.to, &reference.target) {
            (Some(node), _) => graph.nodes[node as usize].file,
            (None, Target::File(file)) => *file,
            _ => continue,
        };
        uses.insert((from, to));
    }
    uses
}

/// Where the layers of a file, `from`, and of one it uses, `to`, part: the chain of the layer of each there. Nothing
/// when either is in no layer there, as within one layer, or in none.
fn parting(from: &[Place], to: &[Place]) -> Option<(Chain, Chain)> {
    let same = from.iter().zip(to).take_while(|(from, to)| from.layer == to.layer).count();
    let chain = |places: &[Place]| -> Option<Chain> {
        Some(places.get(..=same)?.iter().map(|place| place.layer.clone()).collect())
    };
    Some((chain(from)?, chain(to)?))
}

/// Each layer, those inside it further in; then what is in no layer, and how many files the spec ignores.
impl Display for Overview {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let layers = self.spec.layers();
        for chain in layers.inside(&Chain::default()) {
            let Some(layer) = layers.get(&chain) else { continue };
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
