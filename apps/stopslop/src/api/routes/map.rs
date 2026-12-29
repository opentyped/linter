use crate::api::{
    error::Error,
    reply::{Reply, json},
    state::{AppState, Resources, Work},
};
use anyhow::Result;
use arch::{Arch, Linter};
use axum::extract::State;
use graph::{FileId, Graph, Tie, Ties};
use host::Repository;
use itertools::Itertools as _;
use serde::Serialize;
use spec::{
    Layers, Name,
    layer::{Instance, Places},
};
use std::collections::HashMap;
use std::sync::Arc;
use utoipa::ToSchema;
use utoipa_axum::routes;

pub(super) fn routes() -> Resources {
    Resources::new().routes(routes!(read))
}

#[utoipa::path(
    get, path = "/map.json",
    operation_id = "getMap",
    responses((status = 200, body = ReadResponse), Error)
)]
async fn read(State(state): State<Arc<AppState>>) -> Reply<ReadResponse> {
    json(state, Work::Read, |state| {
        let arch = Arch::open(&state.directory, &state.cache)?;
        ReadResponse::of(&arch)
    })
    .await
}

// Each edge is a fixed tuple, not a homogeneous array.
fn ties_schema() -> utoipa::openapi::Array {
    use utoipa::openapi::schema::{Array, ArrayBuilder, ArrayItems, Object, ObjectBuilder, Type};
    let integer = || ObjectBuilder::new().schema_type(Type::Integer);
    let index = integer().minimum(Some(0)).build();
    let count = integer().minimum(Some(1)).maximum(Some(u32::MAX)).build();
    Array::new(
        ArrayBuilder::new()
            .description(Some(
                "Source index, destination index, reference count and declaration resolution flag.",
            ))
            .prefix_items([index.clone(), index, count, Object::with_type(Type::Boolean)])
            .items(ArrayItems::False)
            .min_items(Some(4))
            .max_items(Some(4)),
    )
}

/// The map of a repository: its files, where they belong and what they use.
#[derive(Serialize, ToSchema)]
#[schema(as = Map)]
struct ReadResponse {
    name: String,
    /// As the spec has them, the most generic first.
    layers: Vec<String>,
    files: Vec<File>,
    /// Grouped files and their dependency depth within each declared level.
    levels: Vec<LayerUnit>,
    /// Runtime calls explicitly declared in the spec. Excluded from import counts.
    connections: Vec<Connection>,
    /// Which file names which, by their numbers in `files`; how often; and whether it is that very
    /// file, and not only something in its package. Without field names, for there are many.
    #[schema(schema_with=ties_schema)]
    ties: Vec<(usize, usize, u32, bool)>,
}

/// A runtime call with its source line in the architecture spec.
#[derive(Serialize, ToSchema)]
struct Connection {
    /// Caller index in the map's files.
    from: usize,
    /// Receiver index in the map's files.
    to: usize,
    via: String,
    line: u32,
}

/// A named layer, folder or file.
#[derive(Serialize, ToSchema)]
struct LayerUnit {
    name: String,
    layer: String,
    /// Wildcard path that identifies this layer instance across file changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    instance: Option<String>,
    description: String,
    level: String,
    /// Row from the bottom. Members of a dependency cycle share a row.
    rank: usize,
    /// Indexes into the map's files, excluding tests.
    files: Vec<usize>,
    /// Direct dependencies by index among this unit's siblings.
    uses: Vec<usize>,
    /// Expand a group to view dependency order among its folders and files.
    #[schema(no_recursion)]
    parts: Vec<Self>,
}

/// A file with code.
#[derive(Serialize, ToSchema)]
struct File {
    path: String,
    lines: u32,
    test: bool,
    /// Each layer it is in, outermost first.
    places: Vec<Place>,
    #[schema(required)]
    cluster: Option<usize>,
}

/// A layer a file is in, and the instance of it the file is in.
#[derive(Serialize, ToSchema)]
struct Place {
    /// The layer, as the map's `layers` name it.
    layer: String,
    /// The instance, from the root: a directory, or the file itself.
    instance: String,
}

impl ReadResponse {
    /// The map of the repository of `arch`.
    fn of(arch: &Arch) -> Result<Self> {
        let repository = Linter::locked(arch)?.repository()?;
        let places = repository.places();
        let ties = Ties::of(&repository.graph);
        let layout = arch::levels::Layout::new(&repository, &places, &ties)?;
        let Repository { root, spec, graph, .. } = &repository;
        let clusters = ties.clusters(graph)?;
        let mut cluster_of = HashMap::new();
        for (at, cluster) in clusters.iter().enumerate() {
            cluster_of.extend(cluster.iter().map(|path| (*path, at)));
        }
        // The page counts files from 0: only those with code.
        let code = |at: &FileId| graph.files[at.index()].has_code();
        let all = (0..graph.files.len() as u32).map(FileId::from);
        let shown: Vec<FileId> = all.filter(code).collect();
        let number: HashMap<FileId, usize> =
            shown.iter().enumerate().map(|(at, file)| (*file, at)).collect();
        let tie = |tie: &Tie| {
            let (from, to) = (*number.get(&tie.from)?, *number.get(&tie.to)?);
            Some((from, to, tie.count, tie.sure))
        };
        let name = root.file_name().map(|name| name.to_string_lossy().into_owned());
        Ok(Self {
            name: name.unwrap_or_default(),
            layers: names(spec.layers()),
            files: shown.iter().map(|&id| File::new(id, graph, &places, &cluster_of)).collect(),
            levels: layout
                .units
                .into_iter()
                .map(|unit| LayerUnit::from_unit(unit, &number))
                .collect(),
            connections: layout
                .calls
                .iter()
                .map(|call| Connection {
                    from: number[&call.from],
                    to: number[&call.to],
                    via: call.declaration.via.clone(),
                    line: call.declaration.line.number().into(),
                })
                .collect(),
            ties: ties.iter().filter_map(tie).collect(),
        })
    }
}

impl File {
    fn new(id: FileId, graph: &Graph, places: &Places, clusters: &HashMap<&str, usize>) -> Self {
        let file = &graph.files[id.index()];
        let place = |instance: &Instance| Place {
            layer: title(instance.around.names().iter().chain([&instance.layer])),
            instance: instance.path.to_string(),
        };
        Self {
            path: file.path.clone(),
            lines: graph.declarations_of(file)[0].syntax.size(),
            test: file.test,
            places: places.get(&file.path).into_iter().flatten().map(place).collect(),
            cluster: clusters.get(file.path.as_str()).copied(),
        }
    }
}

/// The names of `layers` and those inside them, as the spec has them, each with those around it.
fn names(layers: Layers) -> Vec<String> {
    layers.all().into_iter().map(|(chain, _)| title(chain.names())).collect()
}

/// The name the page has for a layer: its own, after those of the layers around it.
fn title<'a>(chain: impl IntoIterator<Item = &'a Name>) -> String {
    chain.into_iter().map(Name::as_str).join(" / ")
}

impl LayerUnit {
    fn from_unit(unit: arch::levels::Unit, number: &HashMap<FileId, usize>) -> Self {
        Self {
            name: unit.boundary.name,
            layer: title(unit.boundary.chain.names()),
            instance: unit.boundary.instance,
            description: unit.description.unwrap_or_default(),
            level: unit.level.map_or_else(|| "unknown".to_owned(), |level| level.to_string()),
            rank: unit.rank,
            files: unit.files.iter().map(|file| number[file]).collect(),
            uses: unit.uses.into_iter().collect(),
            parts: unit.parts.into_iter().map(|part| Self::from_unit(part, number)).collect(),
        }
    }
}
