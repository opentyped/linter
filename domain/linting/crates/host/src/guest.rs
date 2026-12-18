use std::sync::Arc;

use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

use crate::{
    bindings::opentyped::linter, codebase::Codebase, layout::Layout, permission::Permission,
    shell::Shell,
};

/// A rule's module running for one check, in a sandbox: it reads the repository's files, its
/// error stream reaches the person, and it reaches nothing else. What it asks, the parts of it
/// answer.
pub(crate) struct Guest {
    wasi: WasiCtx,
    table: ResourceTable,
    layout: Arc<Layout>,
    codebase: Codebase,
    shell: Shell,
}

impl Guest {
    /// One in `codebase`, where `permissions` let it run commands.
    pub(crate) fn new(codebase: Codebase, permissions: &[String]) -> wasmtime::Result<Self> {
        let root = codebase.repository.root.clone();
        let mut wasi = WasiCtxBuilder::new();
        wasi.inherit_stderr();
        wasi.preopened_dir(&root, "/", FsPerms::ReadOnly)?;
        Ok(Self {
            wasi: wasi.build(),
            table: ResourceTable::new(),
            shell: Shell::new(root, permissions),
            layout: Arc::clone(&codebase.layout),
            codebase,
        })
    }

    /// Has `linker` ask each part of it what is that one's.
    pub(crate) fn link(linker: &mut Linker<Self>) -> wasmtime::Result<()> {
        linter::files::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.layout)?;
        linter::code::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.codebase)?;
        linter::packages::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.codebase)?;
        linter::process::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.shell)
    }

    /// The permissions that let a command it asked for.
    pub(crate) fn used(self) -> Vec<Permission> {
        self.shell.used()
    }
}

impl WasiView for Guest {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.wasi, table: &mut self.table }
    }
}
