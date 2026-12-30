use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use anyhow::{Context, Result, ensure};

pub(super) const MISSING_PATH: &str = "missing Git path";
pub(super) const AUTHOR: &str = "Stopslop";
pub(super) const EMAIL: &str = "snapshot@localhost";
pub(super) const NUL: &str = "-z";
pub(super) const END_OPTIONS: &str = "--";
pub(super) const CONFIG: &str = "-c";
pub(super) const WORK_TREE: &str = "GIT_WORK_TREE";
pub(super) const LS_FILES: &str = "ls-files";
pub(super) const QUIET: &str = "--quiet";
pub(super) const DIFF: &str = "diff";
pub(super) const INDEX_FILE: &str = "GIT_INDEX_FILE";
pub(super) const FOR_EACH_REF: &str = "for-each-ref";
pub(super) const NO_EXT_DIFF: &str = "--no-ext-diff";
pub(super) const NO_RENAMES: &str = "--no-renames";
pub(super) const INCLUDE_SUBMODULES: &str = "--ignore-submodules=none";
pub(super) const NAME_ONLY: &str = "--name-only";
pub(super) const BINARY: &str = "--binary";
pub(super) const BINARY_PATCH: [&str; 4] = [BINARY, "--full-index", NO_RENAMES, "--unified=3"];

pub(super) fn isolated(dir: &Path, binary: &str) -> Command {
    let mut command = Command::new(binary);
    for key in [
        "GIT_DIR",
        "GIT_COMMON_DIR",
        WORK_TREE,
        INDEX_FILE,
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_PREFIX",
        "GIT_NAMESPACE",
        "GIT_SHALLOW_FILE",
    ] {
        command.env_remove(key);
    }
    command.current_dir(dir).stdin(Stdio::null());
    command
}

pub(super) fn git(dir: &Path) -> Command {
    let mut command = isolated(dir, "git");
    command
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", AUTHOR)
        .env("GIT_AUTHOR_EMAIL", EMAIL)
        .env("GIT_COMMITTER_NAME", AUTHOR)
        .env("GIT_COMMITTER_EMAIL", EMAIL)
        .args([CONFIG, "core.hooksPath=/dev/null", CONFIG, "maintenance.auto=false"])
        .args([CONFIG, "core.fsmonitor=false", CONFIG, "submodule.recurse=false"]);
    command
}

pub(super) fn difference(root: &Path, from: &str, to: &str, options: &[&str]) -> Command {
    let mut cmd = git(root);
    cmd.args([DIFF, NO_EXT_DIFF, "--no-textconv", "--no-color", "--no-relative"])
        .args(["--src-prefix=a/", "--dst-prefix=b/", INCLUDE_SUBMODULES])
        .args(options)
        .args([from, to, END_OPTIONS]);
    cmd
}

pub(super) trait Git {
    fn run(&mut self) -> Result<Vec<u8>>;
    fn line(&mut self) -> Result<String>;
}

impl Git for Command {
    fn run(&mut self) -> Result<Vec<u8>> {
        let output = self.output().context("starting git")?;
        check(&output)?;
        Ok(output.stdout)
    }

    fn line(&mut self) -> Result<String> {
        Ok(String::from_utf8(self.run()?)?.trim_end().to_owned())
    }
}

pub(super) fn as_path(bytes: &[u8]) -> Result<&Path> {
    #[cfg(unix)]
    let path = {
        use std::os::unix::ffi::OsStrExt;
        OsStr::from_bytes(bytes)
    };
    #[cfg(not(unix))]
    let path = OsStr::new(std::str::from_utf8(bytes)?);
    Ok(Path::new(path))
}

pub(super) fn check(output: &Output) -> Result<()> {
    ensure!(
        output.status.success(),
        "git failed ({}): {}{}",
        output.status,
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    Ok(())
}

pub(super) fn names(bytes: &[u8]) -> Result<Vec<String>> {
    bytes
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|path| Ok(std::str::from_utf8(path)?.to_owned()))
        .collect()
}
