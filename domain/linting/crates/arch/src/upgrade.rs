mod legacy;
mod recovery;

pub(crate) use legacy::OLD_SPEC;
use legacy::{LegacyFiles, link_destinations};
use recovery::Inventory;

use std::{
    fs::{self, File},
    path::Path,
};

use anyhow::{Context as _, Result, ensure};
use error::Error;
use source::{Repository, Root};
use spec::Spec;
use store::local::{LEGACY_DATABASE as OLD_DATABASE, LEGACY_SPEC, UPGRADE};

use crate::{
    DATABASE, SpecWriter,
    errors::directory_error,
    files::{Writable, bytes, metadata, regular},
};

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
        let allow_root = !root.ends_with("arch") || Some(root) == top;
        match ProjectFormat::detect(root, allow_root)? {
            Some(ProjectFormat::Legacy) => {
                return migrate(root, allow_root).map_err(directory_error);
            }
            Some(ProjectFormat::Current) => break,
            None => (),
        }
    }
    Ok(false)
}

enum ProjectFormat {
    Legacy,
    Current,
}

impl ProjectFormat {
    fn detect(root: &Path, allow_root: bool) -> Result<Option<Self>> {
        let folder =
            |name| metadata(root, name).map(|entry| entry.is_some_and(|info| info.is_dir()));
        let original = allow_root && regular(root, OLD_SPEC)?;
        let nested =
            folder("arch")? && (regular(root, LEGACY_SPEC)? || regular(root, OLD_DATABASE)?);
        let current = folder("stopslop")?;
        let pending = current && regular(&root.join("stopslop"), UPGRADE)?;
        if original || nested || pending {
            return Ok(Some(Self::Legacy));
        }
        Ok((current && (regular(root, Spec::FILE)? || regular(root, DATABASE)?))
            .then_some(Self::Current))
    }
}

fn migrate(root: &Path, allow_root: bool) -> Result<bool> {
    // The UI holds this same lock for the lifetime of its server, even before publishing ui.json.
    let project = File::open(root)?;
    project
        .try_lock()
        .context(Error::failed_precondition("project busy: stop the UI before upgrading"))?;
    let directory = root.join("stopslop");

    let (previous, handle) = Inventory::load(&directory)?.unzip();
    let scan = || LegacyFiles::scan(root, allow_root, previous.as_ref());
    let mut moves = scan()?;
    fs::create_dir_all(&directory)?;
    let _writer = SpecWriter::acquire(root)?;
    let changed = || Error::aborted("upgrade files changed");
    ensure!(scan()? == moves, changed());
    let capture = |files: &[legacy::LegacyFile]| {
        Inventory::capture(files.iter().map(|file| (file.from.as_str(), file.handle.as_file())))
    };
    let inventory = capture(&moves)?;
    ensure!(
        previous.as_ref().is_none_or(|record| record == &inventory),
        Error::failed_precondition(
            "a file changed during the upgrade. Restore the original and retry"
        )
    );
    // An interrupted move may resume with missing or edited ignore rules.
    ignore_storage(root)?;
    let record = inventory.begin(&directory, handle)?;
    link_destinations(root, &mut moves)?;
    let linked = LegacyFiles::scan(root, allow_root, Some(&inventory))?;
    ensure!(linked == moves && capture(&linked)? == inventory, changed());
    record.verify(&directory)?;
    for file in moves.iter_mut().rev() {
        file.retire(root)?;
    }
    ensure!(LegacyFiles::scan(root, allow_root, Some(&inventory))? == moves, changed());
    record.finish(&directory)?;
    Ok(true)
}

fn ignore_storage(root: &Path) -> Result<()> {
    let directory = root.join("stopslop");
    let Some(rules) = bytes(root, "stopslop/.gitignore")? else {
        return store::local::ignore_database(&directory);
    };
    let missing = missing_rules(root, &rules)?;
    if !missing.is_empty() {
        Writable::open(&directory.join(store::local::IGNORE))?.append_lines(&missing)?;
    }
    Ok(())
}

fn missing_rules(root: &Path, rules: &[u8]) -> Result<Vec<String>> {
    let directory = root.join("stopslop");
    let repository = Repository::open(root).ok();
    let mut missing = Vec::new();
    for name in storage_names(&directory)? {
        let rule = format!("/{name}");
        let listed = rules.split(|b| *b == b'\n').any(|r| r.trim_ascii_end() == rule.as_bytes());
        // A later negation can expose a path even when its rule is present.
        if !listed || matches!(&repository, Some(git) if !git.ignores(&directory.join(name))?) {
            missing.push(rule);
        }
    }
    Ok(missing)
}

// Append exact names for stranded drafts. A wildcard and its negation could
// override the project's rules for unrelated neighbors.
fn storage_names(directory: &Path) -> Result<Vec<String>> {
    let mut names: Vec<_> = store::local::runtime_files().map(str::to_owned).collect();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else { continue };
        if store::local::is_internal(&Path::new("stopslop").join(&name))
            && entry.file_type()?.is_file()
            && !store::local::runtime_files().any(|file| file == name)
        {
            names.push(name);
        }
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::legacy::{CONFIG, DATABASE_SUFFIXES};
    use super::*;
    use spec::{Lock, Stored as _};

    fn project(test: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("arch");
        git2::Repository::init(&root)?;
        fs::create_dir(root.join("arch"))?;
        test(&root)
    }

    #[cfg(unix)]
    #[test]
    fn interrupted_move_preserves_the_database_and_rejects_replacement() -> Result<()> {
        project(|root| {
            let directory = root.join("stopslop");
            let spec = root.join(LEGACY_SPEC);
            let database = root.join(OLD_DATABASE);
            let target = root.join(DATABASE);
            fs::write(&spec, "layer domain src\n")?;
            drop(store::Store::open(&database)?);
            store::local::prepare(&directory)?;

            let original = File::open(&database)?;
            let config = File::open(&spec)?;
            let inventory = Inventory::capture(
                [(OLD_DATABASE, &original), (LEGACY_SPEC, &config)].into_iter(),
            )?;
            inventory.begin(&directory, None)?;
            fs::hard_link(&spec, root.join(Spec::FILE))?;
            fs::rename(&database, &target)?;
            assert!(store::Store::open_in(&directory, None).is_err());

            // The process died after moving the database. A copy cannot stand in for its inode.
            let backup = root.join("backup");
            fs::rename(&target, &backup)?;
            fs::copy(&backup, &target)?;
            upgrade(root).unwrap_err();
            assert!(spec.exists());
            assert_eq!(fs::read(&target)?, fs::read(&backup)?);
            fs::rename(&backup, &target)?;
            fs::write(directory.join(".gitignore"), "# keep\n!/stopslop.db\n")?;
            assert!(upgrade(root)?);
            let git = git2::Repository::open(root)?;
            assert!(git.status_should_ignore(Path::new(DATABASE))?);
            assert!(git.status_should_ignore(Path::new("stopslop/stopslop.db-wal"))?);
            assert!(!spec.exists() && !directory.join(UPGRADE).exists());
            drop(store::Store::open_in(&directory, None)?);
            assert!(!upgrade(root)?);
            Ok(())
        })
    }

    #[test]
    fn original_files_in_repository_named_arch() -> Result<()> {
        project(|root| {
            fs::write(root.join("arch/arch.lock"), "unrelated")?;
            for (from, _, _) in CONFIG {
                fs::write(root.join(from), from)?;
            }
            fs::write(root.join("arch.view"), "original")?;
            assert!(upgrade(root)?);
            assert_eq!(fs::read_to_string(root.join("arch.view"))?, "original");
            assert!(!root.join("stopslop/stopslop.accepted").exists());
            assert_eq!(fs::read_to_string(root.join("arch/arch.lock"))?, "unrelated");
            for (from, _, to) in CONFIG {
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
