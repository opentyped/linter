//! The WebAssembly runtime every module of a program runs in.

use anyhow::{Result, anyhow};
pub use wasmtime::Engine;
use wasmtime::{Cache, CacheConfig, Config};

/// Compiles a rule or package component from binary WebAssembly or component WAT.
///
/// # Errors
///
/// Returns the parser or compiler diagnostic for invalid input.
pub fn compile_component(
    engine: &Engine,
    wasm: &[u8],
) -> wasmtime::Result<wasmtime::component::Component> {
    let binary = wat::parse_bytes(wasm)?;
    wasmtime::component::Component::from_binary(engine, &binary)
}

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

#[cfg(test)]
mod tests {
    use super::{Engine, compile_component};

    #[test]
    fn component_accepts_text_and_binary() -> wasmtime::Result<()> {
        let engine = Engine::default();
        compile_component(&engine, b"(component)")?;
        compile_component(&engine, b"\0asm\x0d\0\x01\0")?;
        Ok(())
    }

    #[test]
    fn malformed_text_reports_the_source_line() {
        let result = compile_component(&Engine::default(), b"(component (invalid))");
        assert!(result.is_err_and(|error| error.to_string().contains("(component (invalid))")));
    }
}
