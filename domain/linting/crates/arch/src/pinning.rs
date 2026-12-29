//! Freeze the module addresses of a complete spec before its first write.
use std::collections::BTreeSet;

use anyhow::{Result, ensure};
use download::Cache;
use error::Kind;
use hash::Sha256;
use spec::{DigestMap, Lock, Module, Spec};

use crate::{
    NoLock,
    catalog::Catalog,
    errors::{classify, invalid_spec},
};

/// How an explicit lock command treats previously approved content.
#[derive(Clone, Copy)]
pub enum PinPolicy {
    /// Prefer the project's pins and the current release catalog.
    Preserve,
    /// Fetch each address again, including addresses with existing pins.
    Refresh,
}

/// Pin a candidate, preferring prior pins over release digests and fetching only missing ones.
///
/// # Errors
/// Reject unreadable locks, incomplete specs and unavailable modules.
pub(crate) fn repin(cache: &Cache, text: &str, prior: Option<&Lock>) -> Result<Lock> {
    let mut known = prior.map(|l| l.digests().clone()).unwrap_or_default();
    if let Some(catalog) = Catalog::own()? {
        for (url, digest) in &catalog.digests() {
            known.keep(url, *digest);
        }
    }
    pin(cache, text, &known)
}

/// Read a complete spec and verify that the supplied lock covers every remote module.
///
/// # Errors
/// Reject a different text, invalid spec or missing or extra module pins without fetching bytes.
pub fn pinned(text: &str, lock: &Lock) -> Result<Spec> {
    ensure!(lock.spec() == Sha256::of(text.as_bytes()), NoLock::Changed.failure());
    let spec = finished(text)?;
    let urls: BTreeSet<_> = spec
        .modules()
        .map(Module::address)
        .filter(|url| url.parse::<download::Address>().is_ok())
        .collect();
    ensure!(
        urls.into_iter().eq(lock.digests().iter().map(|(url, _)| url.as_str())),
        error::Error::failed_precondition(
            "pins must cover exactly the remote modules in stopslop.spec"
        )
    );
    Ok(spec)
}

pub(crate) fn pin(cache: &Cache, text: &str, known: &DigestMap) -> Result<Lock> {
    let spec = finished(text)?;
    let mut digests = DigestMap::default();
    for url in spec.modules().map(Module::address) {
        let Ok(address) = url.parse::<download::Address>() else { continue };
        if digests.get(url).is_some() {
            continue;
        }
        let digest = match known.get(url) {
            Some(digest) => digest,
            None => fetch(cache, &address)?,
        };
        digests.keep(url, digest);
    }
    Ok(Lock::new(Sha256::of(text.as_bytes()), digests))
}

/// Read a spec with every rule declared.
///
/// # Errors
/// Reports the first mistake at its line in stopslop.spec.
pub fn finished(text: &str) -> Result<Spec> {
    text.parse::<Spec>().and_then(Spec::finished).map_err(invalid_spec)
}

fn fetch(cache: &Cache, address: &download::Address) -> Result<Sha256> {
    let bytes = address.fetch().map_err(|e| {
        classify(e, Kind::Unavailable, "downloading a module named in stopslop.spec failed")
    })?;
    cache.keep(&bytes).map_err(|e| classify(e, Kind::Internal, "cannot write the module cache"))
}
