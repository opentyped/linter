//! Deterministic spherical k-means over distinct cached texts, with centroid linkage.

use std::path::Path;

use anyhow::{Context as _, Result, ensure};
use rusqlite::Connection;
use serde::Serialize;

use super::members::{Member, SELECT, cosine};
use crate::{
    ProjectAccess,
    database::BUSY_TIMEOUT,
    open_existing_project,
    ranking::{SOURCE_REVISION, digests::CODE, encoder::normalize, vectors::decode},
};

/// A semantic group and its relationships to other groups.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Cluster {
    /// Zero-based index in this result.
    pub id: usize,
    /// Number of distinct embedded texts, including each shared text only once.
    pub size: usize,
    /// Most representative first, with ties in digest order.
    pub members: Vec<Member>,
    /// Other groups in descending order of similarity.
    pub links: Vec<Link>,
}

/// Centroid linkage to another group.
#[derive(Clone, Copy, Debug, Serialize, utoipa::ToSchema)]
pub struct Link {
    /// Index of the other group.
    pub target: usize,
    /// Cosine similarity between normalized centroids.
    pub similarity: f32,
}

/// Inspect the freshly indexed checkout. Manifests and older snapshots can lack
/// parser revisions, so read those files with the same safeguards as the parser.
///
/// # Errors
/// Missing project index, invalid cluster count, unreadable sources or vectors.
pub fn project_clusters(root: &Path, k: usize) -> Result<Vec<Cluster>> {
    let db = open_existing_project(root, ProjectAccess::ReadOnly, BUSY_TIMEOUT)?
        .context(error::Error::failed_precondition("Run `stopslop search init` first."))?;
    let mut groups = cluster(&db, k)?;
    let members = groups.iter_mut().flat_map(|group| &mut group.members);
    for origin in members.flat_map(|member| &mut member.sources) {
        if origin[SOURCE_REVISION].is_null()
            && origin["kind"].as_str().is_some_and(|kind| CODE.contains(&kind))
        {
            let path = origin["path"].as_str().context("missing code path")?;
            let bytes = source::read_source(root, path)?.context("missing code source")?;
            origin[SOURCE_REVISION] = serde_json::to_value(source::Revision::of(&bytes))?;
        }
    }
    Ok(groups)
}

/// Build up to `k` groups without loading a model or modifying the project.
/// Texts with no vector direction cannot participate in cosine comparisons.
///
/// # Errors
/// A zero group count, unreadable cache or malformed vector.
pub fn cluster(on: &Connection, k: usize) -> Result<Vec<Cluster>> {
    ensure!(k > 0, error::Error::invalid_argument("cluster count must be positive"));
    if !on.table_exists(None, "embedding")? {
        return Ok(vec![]);
    }
    let mut points = Point::read(on)?;
    let mut centers = seeds(&points, k);
    for _ in 0..32 {
        if !assign(&mut points, &centers) {
            break;
        }
        centers = recenter(&mut points, &centers)?;
    }
    Ok(Cluster::from_points(points, &centers))
}

/// A cached text has exactly one direction and one assigned cluster.
struct Point {
    member: Member,
    vector: Vec<f32>,
    label: usize,
}

impl Point {
    fn read(on: &Connection) -> Result<Vec<Self>> {
        let mut statement = on.prepare(SELECT)?;
        let mut rows = statement.query([])?;
        let mut points = vec![];
        while let Some(row) = rows.next()? {
            let vector = decode(row.get_ref(3)?.as_blob()?)?;
            if vector.iter().any(|&x| x != 0.0) {
                let member = Member::read(row, 0.0)?;
                points.push(Self { member, vector, label: usize::MAX });
            }
        }
        Ok(points)
    }

    fn nearest(&self, centers: &[Vec<f32>]) -> usize {
        let mut best = f32::NEG_INFINITY;
        let mut label = 0;
        for (index, center) in centers.iter().enumerate() {
            let score = cosine(&self.vector, center);
            if score > best {
                best = score;
                label = index;
            }
        }
        label
    }
}

impl Cluster {
    fn from_points(points: Vec<Point>, centers: &[Vec<f32>]) -> Vec<Self> {
        let mut groups = linked(centers);
        for Point { mut member, vector, label } in points {
            member.similarity = cosine(&vector, &centers[label]);
            groups[label].members.push(member);
        }
        for group in &mut groups {
            group.size = group.members.len();
            group.members.sort_by(|a, b| b.similarity.total_cmp(&a.similarity));
        }
        groups
    }
}

/// Farthest-first initialization. Update each point's nearest seed incrementally.
/// The digest order fixes both the first seed and ties, independent of insertion order.
fn seeds(points: &[Point], k: usize) -> Vec<Vec<f32>> {
    let mut nearest = vec![f32::NEG_INFINITY; points.len()];
    let mut centers = vec![];
    for _ in 0..k.min(points.len()) {
        let Some((index, &score)) = nearest.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1))
        else {
            break;
        };
        if score >= 1.0 {
            break;
        }
        let center = &points[index].vector;
        centers.push(center.clone());
        for (best, point) in nearest.iter_mut().zip(points) {
            // Equal vectors can have a rounded dot product below one.
            *best =
                if &point.vector == center { 1.0 } else { best.max(cosine(&point.vector, center)) };
        }
    }
    centers
}

// Visit every point even after the first move. Stable assignments end the iteration.
fn assign(points: &mut [Point], centers: &[Vec<f32>]) -> bool {
    let mut changed = false;
    for point in points {
        let next = point.nearest(centers);
        changed |= next != point.label;
        point.label = next;
    }
    changed
}

// Empty clusters disappear. Opposing directions can cancel, so retain the previous
// center when a nonempty cluster has no mean direction.
fn recenter(points: &mut [Point], centers: &[Vec<f32>]) -> Result<Vec<Vec<f32>>> {
    let mut sums = vec![None; centers.len()];
    for Point { vector, label, .. } in points.iter() {
        let sum = sums[*label].get_or_insert_with(|| vec![0.0; vector.len()]);
        for (total, x) in sum.iter_mut().zip(vector) {
            *total += x;
        }
    }
    let mut remap = vec![0; centers.len()];
    let mut next = vec![];
    for (index, total) in sums.into_iter().enumerate() {
        let Some(mut sum) = total else { continue };
        remap[index] = next.len();
        next.push(if normalize(&mut sum)? { sum } else { centers[index].clone() });
    }
    for point in points {
        point.label = remap[point.label];
    }
    Ok(next)
}

fn linked(centers: &[Vec<f32>]) -> Vec<Cluster> {
    let mut groups = (0..centers.len())
        .map(|id| Cluster {
            id,
            size: 0,
            members: vec![],
            links: Vec::with_capacity(centers.len() - 1),
        })
        .collect::<Vec<_>>();
    for (id, center) in centers.iter().enumerate() {
        for (target, other) in centers.iter().enumerate().skip(id + 1) {
            let similarity = cosine(center, other);
            groups[id].links.push(Link { target, similarity });
            groups[target].links.push(Link { target: id, similarity });
        }
        groups[id].links.sort_by(|a, b| b.similarity.total_cmp(&a.similarity));
    }
    groups
}
