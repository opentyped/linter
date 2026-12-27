use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use source::{Repository, Root};
use spec::{Lock, Spec, Stored as _};

use crate::{Accepted, errors::directory_error};

/// Where a spec was up to 0.1.3: at the root, not in `arch/`.
pub(crate) const OLD_SPEC: &str = "arch.spec";

/// What was beside the code up to 0.1.3, and where it is now.
const MOVES: [(&str, &str); 3] =
    [(OLD_SPEC, Spec::FILE), ("arch.lock", Lock::FILE), ("arch.view", Accepted::FILE)];

/// Moves what was kept beside the code of the repository `directory` is in, up to 0.1.3, to `arch/`, where it is
/// since; whether there was such.
///
/// # Errors
///
/// When a file cannot be moved.
pub fn upgrade(directory: &Path) -> Result<bool> {
    // Below the top of a repository, a directory called `arch` is where a spec is kept since 0.1.4, and no root.
    let top = Repository::open(directory).ok().map(|repository| repository.top().to_owned());
    let is_arch = |above: &Path| above.ends_with("arch") && top.as_deref() != Some(above);
    let is_old = |above: &Path| {
        above.join(OLD_SPEC).is_file() && !above.join(Spec::FILE).exists() && !is_arch(above)
    };
    let Some(Root { directory, .. }) = Root::nearest(directory, is_old)? else {
        return Ok(false);
    };
    move_files(&directory)?;
    Ok(true)
}

fn move_files(directory: &Path) -> Result<()> {
    fs::create_dir_all(directory.join("arch")).map_err(|e| directory_error(e.into()))?;
    for (from, to) in MOVES.iter().filter(|(from, _)| directory.join(from).is_file()) {
        fs::rename(directory.join(from), directory.join(to))
            .map_err(|e| directory_error(e.into()))
            .with_context(|| (*from).to_owned())?;
    }
    Ok(())
}
