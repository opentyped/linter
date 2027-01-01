//! Show a directory once when every file in it has the same gap.

use std::collections::BTreeMap;

use relative_path::RelativePath;

use super::{counts::CountMap, extension::Extension};

/// File totals at every depth, shared by all gaps in one report.
pub(super) struct Directories<'a>(CountMap<&'a str>);

impl<'a> Directories<'a> {
    pub(super) fn count(paths: impl IntoIterator<Item = &'a str>) -> Self {
        Self(paths.into_iter().flat_map(above).collect())
    }

    /// Show the outermost complete directory or the individual file. Sort the
    /// rendered lines so `new.sh` still precedes `new/`.
    pub(super) fn fold(&self, chosen: &[&str]) -> Vec<String> {
        let selected = Directories::count(chosen.iter().copied());
        let whole = |path: &&str| selected.0.get(path) == self.0.get(path);
        let mut lines = Vec::new();
        let mut grouped: BTreeMap<&str, CountMap<Extension>> = BTreeMap::new();
        for &path in chosen {
            match above(path).find(whole) {
                Some(folder) => grouped.entry(folder).or_default().add(Extension::from(path)),
                None => lines.push(path.to_owned()),
            }
        }
        lines.extend(grouped.into_iter().map(|(path, counts)| format!("{path}/: {counts}")));
        lines.sort();
        lines
    }
}

/// The directories `path` is in, the outermost first: `new`, `new/deep`.
fn above(path: &str) -> impl Iterator<Item = &str> {
    let above = RelativePath::new(path).ancestors().skip(1).map(RelativePath::as_str);
    let above: Vec<&str> = above.filter(|it| !it.is_empty()).collect();
    above.into_iter().rev()
}

#[cfg(test)]
mod tests {
    use super::Directories;

    #[test]
    fn a_directory_stands_for_its_files_when_all_are_chosen() {
        let all = [
            "a.sh",
            "new/deep/a.ts",
            "new/b.sql",
            "sdk/graph/a.rs",
            "sdk/graph/new/a.rs",
            "sdk/lost/a.rs",
        ];
        let directories = Directories::count(all);
        let folds = |chosen: &[&str]| directories.fold(chosen);
        assert_eq!(folds(&["a.sh", "new/deep/a.ts", "new/b.sql"]), ["a.sh", "new/: 1 .sql, 1 .ts"]);
        assert_eq!(
            folds(&["sdk/graph/new/a.rs", "sdk/lost/a.rs"]),
            ["sdk/graph/new/: 1 .rs", "sdk/lost/: 1 .rs"]
        );
    }
}
