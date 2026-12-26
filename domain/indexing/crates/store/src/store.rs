use std::path::Path;

use anyhow::Result;

use crate::{
    Notes, Snapshot,
    code::{Declaration, Declarations, Dependents, Files, Fingerprint, Mentions, References},
    database::Database,
    embedding::{DigestMap, Encoder, TextMap, Vectors},
    search::{Fusion, Postings},
};

/// What is known of a codebase, in one file, open: the code as last read, and what was said of it.
pub struct Store {
    database: Database,
}

impl Store {
    /// What it is called, in the directory it is kept in.
    pub const FILE: &str = "arch.db";

    /// Prepare the database directory without replacing a project's existing ignore rules.
    ///
    /// # Errors
    /// On a symlinked database or inaccessible directory.
    pub fn prepare(directory: &Path) -> Result<()> {
        anyhow::ensure!(
            !directory.is_symlink() && !directory.join(Self::FILE).is_symlink(),
            "expected local database at {}",
            directory.display()
        );
        std::fs::create_dir_all(directory)?;
        ignore_database(directory)
    }

    /// Opens the one at `path`, made when it is not there.
    ///
    /// # Errors
    ///
    /// When it cannot be written, or is something else.
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self { database: Database::open(path)? })
    }

    /// Writes all of it, as it is now, to a new file at `path`: whoever else has it open.
    ///
    /// # Errors
    ///
    /// When there is one already, or it cannot be written.
    pub fn copy(&self, path: &Path) -> Result<()> {
        self.database.copy(path)
    }

    /// Whether it has what was read of the code as `fingerprint` says it is.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn is_of(&self, fingerprint: &Fingerprint) -> Result<bool> {
        self.database.read(|on| fingerprint.is_kept(on))
    }

    /// Keeps the code as `snapshot` has it: what was read before goes, but for what `encoder` made of a text that
    /// is still there.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn keep(&self, snapshot: &Snapshot, encoder: Option<&impl Encoder>) -> Result<()> {
        let Snapshot { fingerprint, graph, documents, mentions } = *snapshot;
        let digests = DigestMap::from(documents);
        self.database.write(|on| {
            Files::replace(on, &graph.files)?;
            Declarations::replace(on, graph)?;
            digests.keep(on)?;
            References::replace(on, &graph.references)?;
            Mentions::replace(on, mentions)?;
            Postings::from(on).replace(documents)?;
            // After the digests: the meaning of a text no declaration has any more is of no use.
            if let Some(encoder) = encoder {
                Vectors::from(on).update(encoder, &TextMap::from(documents))?;
            }
            fingerprint.keep(on)
        })
    }

    /// What is about `question`, the `max` most first, by its words, and by what it means as `encoder` has it
    /// when there is one. A file or an impl is shown by what is in it.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn about(
        &self,
        question: &str,
        encoder: Option<&impl Encoder>,
        max: usize,
    ) -> Result<Vec<Declaration>> {
        let meaning = encoder.and_then(|encoder| {
            let vector = encoder.vectors(&[question.to_owned()]).pop()?;
            Some((encoder.name(), vector))
        });
        let fusion = self.database.read(|on| {
            let mut fusion = Fusion::default();
            fusion.add(Postings::from(on).rank(question, Fusion::PLACES)?);
            if let Some((model, vector)) = &meaning {
                fusion.add(Vectors::from(on).rank(model, vector, Fusion::PLACES)?);
            }
            Ok(fusion)
        })?;
        let found =
            fusion.ranked().into_iter().filter(|it| !Declarations::CONTAINERS.contains(&it.kind));
        Ok(found.take(max).collect())
    }

    /// The files of the code, as last read.
    #[must_use]
    pub fn files(&self) -> Files<'_> {
        Files::from(&self.database)
    }

    /// What is declared in the code, as last read.
    #[must_use]
    pub fn declarations(&self) -> Declarations<'_> {
        Declarations::from(&self.database)
    }

    /// What uses what in the code, as last read.
    #[must_use]
    pub fn references(&self) -> References<'_> {
        References::from(&self.database)
    }

    /// Where names are written in the code, as last read, and it is not known of what.
    #[must_use]
    pub fn mentions(&self) -> Mentions<'_> {
        Mentions::from(&self.database)
    }

    /// What depends on what, in the code as last read.
    #[must_use]
    pub fn dependents(&self) -> Dependents<'_> {
        Dependents::from(&self.database)
    }

    /// What was said of the code.
    #[must_use]
    pub fn notes(&self) -> Notes<'_> {
        Notes::from(&self.database)
    }
}

/// Create local storage and ignore the entire architecture directory.
///
/// # Errors
/// If project storage or ignore rules cannot be prepared.
pub fn init(root: &Path) -> Result<()> {
    let directory = root.join("arch");
    let path = directory.join(Store::FILE);
    anyhow::ensure!(
        !directory.is_symlink() && !path.is_symlink(),
        "expected local project storage"
    );
    std::fs::create_dir_all(&directory)?;
    anyhow::ensure!(!path.try_exists()? || path.is_file(), "expected a database file");
    ignore(root)?;
    if !path.try_exists()? {
        Store::open(&path)?;
    }
    Ok(())
}

fn ignore_database(directory: &Path) -> Result<()> {
    let ignore = directory.join(".gitignore");
    match std::fs::File::create_new(ignore) {
        Ok(mut file) => {
            use std::io::Write as _;
            writeln!(file, "/.gitignore\n/{}*", Store::FILE)?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

fn ignore(root: &Path) -> Result<()> {
    use std::{
        fs,
        io::{ErrorKind, Write as _},
    };
    let path = root.join(".gitignore");
    anyhow::ensure!(!path.is_symlink(), "refusing symlinked .gitignore");
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error.into()),
    };
    if bytes
        .split(|b| *b == b'\n')
        .any(|line| matches!(line.strip_suffix(b"\r").unwrap_or(line), b"/arch/" | b"arch/"))
    {
        return Ok(());
    }
    let mut file = fs::OpenOptions::new().create(true).append(true).open(path)?;
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        writeln!(file)?;
    }
    writeln!(file, "/arch/")?;
    Ok(())
}
