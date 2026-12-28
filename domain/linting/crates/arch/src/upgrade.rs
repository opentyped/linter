use std::{
    fs::{self, File},
    io::{ErrorKind, Write as _},
    path::Path,
};

use anyhow::{Context as _, Result, ensure};
use error::Error;
use source::{Repository, Root};
use spec::{Lock, Spec, Stored as _};
use store::local::{LEGACY_DATABASE as OLD_DATABASE, LEGACY_SPEC};

use crate::{DATABASE, errors::directory_error};

/// The original repository-root spec.
pub(crate) const OLD_SPEC: &str = "arch.spec";

const ROOT_FILES: [(&str, &str); 2] = [(OLD_SPEC, Spec::FILE), ("arch.lock", Lock::FILE)];
const ARCH_FILES: [(&str, &str); 2] = [(LEGACY_SPEC, Spec::FILE), ("arch/arch.lock", Lock::FILE)];
const DATABASE_SUFFIXES: [&str; 4] = ["-wal", "-shm", "-journal", ""];

/// Move the nearest legacy project into stopslop/, returning whether anything moved.
///
/// # Errors
///
/// If the project is busy, paths conflict, or files cannot be moved.
pub fn upgrade(directory: &Path) -> Result<bool> {
    let here = Root::resolve(directory)?;
    let repository = Repository::open(&here).ok();
    let top = repository.as_ref().map(Repository::top);
    for root in here.ancestors().take_while(|path| top.is_none_or(|top| path.starts_with(top))) {
        // arch/arch.spec belongs to the parent, except at a repository named arch.
        let original = (!root.ends_with("arch") || Some(root) == top) && regular(root, OLD_SPEC)?;
        let nested =
            folder(root, "arch")? && (regular(root, LEGACY_SPEC)? || regular(root, OLD_DATABASE)?);
        if original || nested {
            let files = ROOT_FILES
                .into_iter()
                .filter(|_| original)
                .chain(ARCH_FILES.into_iter().filter(|_| nested));
            return migrate(root, files, nested && regular(root, OLD_DATABASE)?)
                .map_err(directory_error);
        }
        if folder(root, "stopslop")? && (regular(root, Spec::FILE)? || regular(root, DATABASE)?) {
            break;
        }
    }
    Ok(false)
}

fn metadata(root: &Path, name: &str) -> Result<Option<fs::Metadata>> {
    match root.join(name).symlink_metadata() {
        Ok(info) => {
            ensure!(
                !info.is_symlink(),
                Error::permission_denied(format!("refusing symlink {name}"))
            );
            Ok(Some(info))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(source::read_error(error, name)),
    }
}

pub(crate) fn regular(root: &Path, name: &str) -> Result<bool> {
    let Some(info) = metadata(root, name)? else { return Ok(false) };
    ensure!(
        info.is_file(),
        Error::failed_precondition(format!("expected a regular file at {name}"))
    );
    Ok(true)
}

fn folder(root: &Path, name: &str) -> Result<bool> {
    Ok(metadata(root, name)?.is_some_and(|info| info.is_dir()))
}

fn vacant(root: &Path, name: &str) -> Result<()> {
    ensure!(
        metadata(root, name)?.is_none(),
        Error::failed_precondition(format!("already exists: {name}"))
    );
    Ok(())
}

fn migrate(
    root: &Path,
    files: impl Iterator<Item = (&'static str, &'static str)>,
    database: bool,
) -> Result<bool> {
    // The UI holds this same lock for the lifetime of its server, even before publishing ui.json.
    let project = File::open(root)?;
    project
        .try_lock()
        .context(Error::failed_precondition("project busy: stop the UI before upgrading"))?;
    let directory = root.join("stopslop");

    store::local::inspect(&directory)?;
    let mut moves: Vec<(String, String)> = Vec::new();
    for (from, to) in files {
        if regular(root, from)? {
            ensure!(
                !moves.iter().any(|(_, target)| target == to),
                Error::failed_precondition(format!("multiple legacy files for {to}"))
            );
            moves.push((from.to_owned(), to.to_owned()));
        }
    }
    for name in [Spec::FILE, Lock::FILE] {
        vacant(root, name)?;
    }
    // Even a sidecar without a matching source could be applied to the incoming database.
    for suffix in DATABASE_SUFFIXES {
        let to = format!("{DATABASE}{suffix}");
        vacant(root, &to)?;
        let from = format!("{OLD_DATABASE}{suffix}");
        if database && regular(root, &from)? {
            moves.push((from, to));
        }
    }
    if database {
        ignore_database(root)?;
    } else {
        fs::create_dir_all(&directory)?;
    }

    publish(root, &moves)?;
    Ok(!moves.is_empty())
}

fn publish(root: &Path, moves: &[(String, String)]) -> Result<()> {
    // Link the complete set before unlinking any originals. Unlike rename this cannot
    // overwrite a competing destination. Publish the database last and retire it first.
    for (index, (from, to)) in moves.iter().enumerate() {
        if let Err(error) = fs::hard_link(root.join(from), root.join(to)) {
            moves[..index]
                .iter()
                .rev()
                .try_for_each(|(_, path)| fs::remove_file(root.join(path)))?;
            return Err(error).with_context(|| format!("cannot move {from} to {to}"));
        }
    }
    Ok(moves.iter().rev().try_for_each(|(path, _)| fs::remove_file(root.join(path)))?)
}

fn ignore_database(root: &Path) -> Result<()> {
    let directory = root.join("stopslop");
    if !regular(root, "stopslop/.gitignore")? {
        return store::local::prepare(&directory);
    }
    // prepare leaves custom rules alone. Keep them and append only exact database paths.
    let path = directory.join(store::local::IGNORE);
    let mut file = fs::OpenOptions::new().append(true).open(path)?;
    writeln!(file)?;
    for suffix in DATABASE_SUFFIXES {
        writeln!(file, "/{}{suffix}", store::Store::FILE)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(test: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("arch");
        git2::Repository::init(&root)?;
        fs::create_dir(root.join("arch"))?;
        test(&root)
    }

    #[test]
    fn original_files_in_repository_named_arch() -> Result<()> {
        project(|root| {
            fs::write(root.join("arch/arch.lock"), "unrelated")?;
            for (from, _) in ROOT_FILES {
                fs::write(root.join(from), from)?;
            }
            fs::write(root.join("arch.view"), "original")?;
            assert!(upgrade(root)?);
            assert_eq!(fs::read_to_string(root.join("arch.view"))?, "original");
            assert!(!root.join("stopslop/stopslop.accepted").exists());
            assert_eq!(fs::read_to_string(root.join("arch/arch.lock"))?, "unrelated");
            for (from, to) in ROOT_FILES {
                assert_eq!(fs::read_to_string(root.join(to))?, from);
                assert!(!root.join(from).exists());
            }
            assert!(!upgrade(root)?);
            Ok(())
        })
    }

    #[test]
    fn nested_upgrade_leaves_unrelated_files_in_place() -> Result<()> {
        project(|root| {
            fs::write(root.join(LEGACY_SPEC), "spec")?;
            fs::write(root.join("arch/arch.lock"), "lock")?;
            fs::create_dir(root.join("stopslop"))?;
            let untouched = [
                "arch/arch.view",
                "arch/arch.accepted",
                "stopslop/stopslop.accepted",
                "arch/ui.json",
                "arch/arch.db_helpers.py",
            ];
            for name in untouched {
                fs::write(root.join(name), name)?;
            }
            assert!(upgrade(&root.join("arch"))?);
            assert_eq!(fs::read_to_string(root.join(Spec::FILE))?, "spec");
            assert_eq!(fs::read_to_string(root.join(Lock::FILE))?, "lock");
            for name in untouched {
                assert_eq!(fs::read_to_string(root.join(name))?, name);
            }
            assert!(!upgrade(root)?);
            Ok(())
        })
    }

    #[test]
    fn database_only_keeps_sidecars_and_ignore_rules() -> Result<()> {
        project(|root| {
            fs::create_dir(root.join("stopslop"))?;
            fs::write(root.join("stopslop/.gitignore"), "/other")?;
            for suffix in DATABASE_SUFFIXES {
                fs::write(root.join(format!("{OLD_DATABASE}{suffix}")), format!("data{suffix}"))?;
            }
            assert!(upgrade(root)?);
            let git = git2::Repository::open(root)?;
            for suffix in DATABASE_SUFFIXES {
                let name = format!("{DATABASE}{suffix}");
                assert!(git.status_should_ignore(Path::new(&name))?);
                assert_eq!(fs::read_to_string(root.join(name))?, format!("data{suffix}"));
                assert!(!root.join(format!("{OLD_DATABASE}{suffix}")).exists());
            }
            assert!(git.status_should_ignore(Path::new("stopslop/other"))?);
            assert!(!upgrade(root)?);
            Ok(())
        })
    }

    #[test]
    fn conflicts_leave_all_sources_in_place() -> Result<()> {
        project(|root| {
            fs::write(root.join(LEGACY_SPEC), "spec")?;
            fs::write(root.join(OLD_DATABASE), "db")?;
            fs::create_dir(root.join("stopslop"))?;
            for name in [Lock::FILE.to_owned(), format!("{DATABASE}-wal"), DATABASE.to_owned()] {
                let path = root.join(name);
                fs::write(&path, "keep")?;
                upgrade(root).unwrap_err();
                assert_eq!(fs::read_to_string(&path)?, "keep");
                fs::remove_file(path)?;
            }
            fs::write(root.join(OLD_SPEC), "other spec")?;
            upgrade(root).unwrap_err();
            assert_eq!(fs::read_to_string(root.join(OLD_SPEC))?, "other spec");
            assert!(root.join(LEGACY_SPEC).is_file());
            assert!(root.join(OLD_DATABASE).is_file());
            assert!(!root.join(Spec::FILE).exists());
            Ok(())
        })
    }

    #[test]
    fn active_ui_blocks_upgrade() -> Result<()> {
        project(|root| {
            fs::write(root.join(OLD_DATABASE), "db")?;
            let ui = File::open(root)?;
            ui.try_lock()?;
            upgrade(root).unwrap_err();
            assert!(root.join(OLD_DATABASE).is_file());
            drop(ui);
            assert!(upgrade(root)?);
            assert!(git2::Repository::open(root)?.status_should_ignore(Path::new(DATABASE))?);
            Ok(())
        })
    }

    #[cfg(unix)]
    #[test]
    fn refuses_dangling_links_before_moving_anything() -> Result<()> {
        project(|root| {
            fs::write(root.join(OLD_DATABASE), "db")?;
            for name in ["stopslop", "arch/arch.db-shm", "arch/arch.lock"] {
                let path = root.join(name);
                std::os::unix::fs::symlink("missing", &path)?;
                upgrade(root).unwrap_err();
                fs::remove_file(path)?;
            }
            fs::create_dir(root.join("stopslop"))?;
            std::os::unix::fs::symlink("missing", root.join(Spec::FILE))?;
            upgrade(root).unwrap_err();
            assert!(root.join(OLD_DATABASE).is_file());
            Ok(())
        })
    }
}
