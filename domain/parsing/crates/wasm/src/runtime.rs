//! The WebAssembly runtime every module of a program runs in.

use anyhow::{Result, anyhow};
pub use wasmtime::Engine;
use wasmtime::{Cache, CacheConfig, Config};

/// Starts the runtime every module of a program runs in. It keeps what it compiled in wasmtime's
/// own cache, so a module is compiled once, and not each run.
///
/// # Errors
///
/// When it does not start: there is no place for that cache.
pub fn start() -> Result<Engine> {
    let engine = || {
        let mut config = Config::new();
        config.cache(Some(Cache::new(CacheConfig::new())?));
        Engine::new(&config)
    };
    engine().map_err(|error| anyhow!("starting wasmtime: {error:#}"))
}
