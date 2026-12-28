//! The project lock elects a server. A locked record identifies the listener it published.
use anyhow::{Result, ensure};
use error::Error;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, TryLockError},
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Serialize, Deserialize, PartialEq, Eq)]
/// The server currently holding the project lock.
pub struct Address {
    pid: u32,
    port: u16,
    url: String,
}

impl Address {
    fn new(pid: u32, port: u16) -> Self {
        Self { pid, port, url: format!("http://localhost:{port}") }
    }

    /// Loopback URL to open in a browser.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }
}

/// Result of claiming the project UI.
pub enum Instance {
    /// Another server already published its address.
    Existing(Address),
    /// Only this caller can start a server.
    Owner(Lease),
}

/// Held until the UI server stops.
pub struct Lease {
    _project: File,
    path: PathBuf,
    record: Option<File>,
}

impl Instance {
    /// Return nothing while the owner is starting up.
    ///
    /// # Errors
    /// If the project cannot be locked or the published record is invalid.
    pub fn acquire(root: &Path) -> Result<Option<Self>> {
        let path = location(root)?;
        let project = File::open(root)?;
        match project.try_lock() {
            Ok(()) => Ok(Some(Self::Owner(Lease { _project: project, path, record: None }))),
            Err(TryLockError::Error(error)) => Err(error.into()),
            Err(TryLockError::WouldBlock) => Ok(published(&path)?.map(Self::Existing)),
        }
    }
}

fn location(root: &Path) -> Result<PathBuf> {
    let folder = root.join("stopslop");
    crate::local::inspect(&folder)?;
    fs::create_dir_all(&folder)?;
    let path = folder.join(crate::local::UI);
    if let Ok(metadata) = path.symlink_metadata() {
        ensure!(
            metadata.is_file(),
            Error::permission_denied("expected a regular stopslop/ui.json")
        );
    }
    Ok(path)
}

// An unlocked record may be left by a crash, even if the OS has reused its PID and port.
fn published(path: &Path) -> Result<Option<Address>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    match file.try_lock_shared() {
        Ok(()) => return Ok(None),
        Err(TryLockError::Error(error)) => return Err(error.into()),
        Err(TryLockError::WouldBlock) => {}
    }
    let address: Address = serde_json::from_reader(file.take(1024))?;
    ensure!(
        address.pid > 0 && address.port > 0 && address == Address::new(address.pid, address.port),
        Error::failed_precondition("invalid stopslop/ui.json")
    );
    Ok(Some(address))
}

impl Lease {
    /// Publish the bound port atomically.
    ///
    /// # Errors
    /// If the address cannot be locked or saved.
    pub fn publish(&mut self, port: u16) -> Result<Address> {
        let address = Address::new(std::process::id(), port);
        let folder = self.path.parent().ok_or_else(|| Error::internal("missing arch directory"))?;
        let mut file = NamedTempFile::new_in(folder)?;
        serde_json::to_writer(&mut file, &address)?;
        file.as_file().lock()?;
        self.record = Some(file.persist(&self.path)?);
        Ok(address)
    }
}

#[cfg(unix)]
impl Drop for Lease {
    fn drop(&mut self) {
        use std::os::unix::fs::MetadataExt as _;
        let Some(record) = &self.record else { return };
        if let (Ok(held), Ok(current)) = (record.metadata(), self.path.symlink_metadata())
            && held.dev() == current.dev()
            && held.ino() == current.ino()
        {
            drop(fs::remove_file(&self.path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readers_cannot_make_a_stale_record_look_live() -> Result<()> {
        let root = tempfile::tempdir()?;
        let path = location(root.path())?;
        fs::write(&path, serde_json::to_vec(&Address::new(123, 456))?)?;
        let reader = File::open(&path)?;
        reader.lock_shared()?;
        assert!(published(&path)?.is_none());
        Ok(())
    }

    #[test]
    fn shutdown_preserves_a_replacement_record() -> Result<()> {
        let root = tempfile::tempdir()?;
        let Some(Instance::Owner(mut lease)) = Instance::acquire(root.path())? else {
            anyhow::bail!("expected a new lease");
        };
        lease.publish(1234)?;
        let path = location(root.path())?;
        fs::remove_file(&path)?;
        fs::write(&path, "replacement")?;
        drop(lease);
        assert_eq!(fs::read_to_string(path)?, "replacement");
        Ok(())
    }
}
