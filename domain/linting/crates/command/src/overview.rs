//! The whole project at once: its layers, what each is for, how large it is and what it uses.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use arch::{Arch, Repository};
use graph::{File, Graph, Target};
use host::located;
use spec::{Layer, Level, place};

/// What there is of a layer, or of a directory that is in none.
#[derive(Default)]
struct Size {
    instances: BTreeSet<String>,
    files: usize,
    /// Of code: what no language reads has none that are known.
    lines: usize,
    uses: BTreeSet<String>,
}

impl Size {
    fn add(&mut self, repository: &Repository, file: &File) {
        self.files += 1;
        let first = repository.graph.nodes_of(file).first();
        self.lines += first.map_or(0, |file| file.span.last as usize);
    }

    /// It in words; how many there are of it, when there can be `several`.
    fn says(&self, several: bool) -> String {
        let many = self.instances.len();
        let mut says = vec![format!("{} files", self.files)];
        says.extend((self.lines > 0).then(|| format!("{} lines", self.lines)));
        let says = says.join(", ");
        let uses: Vec<&str> = self.uses.iter().map(String::as_str).collect();
        let uses =
            if uses.is_empty() { String::new() } else { format!("; uses {}", uses.join(", ")) };
        if several { format!("{many} of them, {says}{uses}") } else { format!("{says}{uses}") }
    }
}

/// Every layer of `arch`'s spec, those inside it further in, and what is in none.
pub(crate) fn answer(arch: &Arch) -> Result<String> {
    let repository = arch.repository(&arch.kept.locked()?)?;
    let (mut layers, mut rest) = (BTreeMap::new(), BTreeMap::new());
    let names = |file: &File| -> Vec<String> {
        let places = place(&repository.spec.layers, located(file));
        places.into_iter().map(|place| place.layer).collect()
    };
    for file in &repository.graph.files {
        let places = place(&repository.spec.layers, located(file));
        let mut name = Vec::new();
        for place in &places {
            name.push(place.layer.clone());
            let size: &mut Size = layers.entry(name.clone()).or_default();
            size.instances.insert(place.instance.clone());
            size.add(&repository, file);
        }
        if places.is_empty() {
            let top = file.path.split_once('/').map_or("", |(top, _)| top).to_owned();
            rest.entry(top).or_insert_with(Size::default).add(&repository, file);
        }
    }
    for (from, to) in uses(&repository.graph) {
        let [from, to] = [from, to].map(|at| names(&repository.graph.files[at as usize]));
        // It is for the layers where the two part to say whether that may be.
        let same = from.iter().zip(&to).take_while(|(from, to)| from == to).count();
        if let (Some(_), Some(_)) = (from.get(same), to.get(same)) {
            let size = layers.entry(from[..=same].to_vec()).or_default();
            size.uses.insert(to[..=same].join("/"));
        }
    }
    let mut lines = Vec::new();
    told(&repository.spec.layers, &mut Vec::new(), &layers, &mut lines);
    if !rest.is_empty() {
        lines.push("in no layer:".to_owned());
        lines.extend(rest.iter().map(|(top, size)| {
            let top = if top.is_empty() { "the root itself" } else { top };
            format!("  {top} ({})", size.says(false))
        }));
    }
    let ignored = repository.graph.ignored.len();
    if ignored > 0 {
        lines.push(format!("not looked at, as arch.spec says: {ignored} files"));
    }
    Ok(lines.join("\n") + "\n")
}

/// Which file names which other, each once: as the rule `uses` sees it, also where only the package that is
/// named is known. Of what is in several files, any may be meant.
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

/// How general something is, after its name.
pub(crate) fn shown(level: Option<Level>) -> String {
    level.map(|level| format!(" [{level}]")).unwrap_or_default()
}

/// Adds each of `layers`, which are inside the one called `around`.
fn told(
    layers: &[Layer],
    around: &mut Vec<String>,
    sizes: &BTreeMap<Vec<String>, Size>,
    lines: &mut Vec<String>,
) {
    let indent = "  ".repeat(around.len());
    for layer in layers {
        around.push(layer.name.clone());
        let paths: Vec<&str> = layer.paths.iter().map(|path| path.glob().glob()).collect();
        let at =
            if paths == [&layer.name] { String::new() } else { format!(" {}", paths.join(" ")) };
        let several = paths.iter().any(|path| path.contains('*'));
        let size = sizes.get(around).map(|size| format!(" ({})", size.says(several)));
        let level = shown(layer.level);
        let about = layer.description.as_ref().map(|said| format!(": {said}")).unwrap_or_default();
        lines.push(format!("{indent}{}{at}{level}{about}{}", layer.name, size.unwrap_or_default()));
        told(&layer.layers, around, sizes, lines);
        around.pop();
    }
}
