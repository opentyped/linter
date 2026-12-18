use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

use crate::{
    bindings::opentyped::linter, codebase::Codebase, permission::Permission, shell::Shell,
};

/// A rule's module running for one check, in a sandbox: it reads the repository's files, its
/// error stream reaches the person, and it reaches nothing else. Its codebase and its shell
/// answer what it asks.
pub(crate) struct Guest {
    wasi: WasiCtx,
    table: ResourceTable,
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
            codebase,
        })
    }

    /// Links each interface of `rule.wit` to the part of it that answers it.
    pub(crate) fn link(linker: &mut Linker<Self>) -> wasmtime::Result<()> {
        linter::files::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.codebase.layout)?;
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
