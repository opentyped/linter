//! A rule's module running for one check, and what answers it.

mod code;
mod files;
mod packages;
mod process;
mod program;
mod refusal;

use std::sync::Arc;

use spec::rule::Permission;
use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

use self::{code::Code, files::Files, packages::Packages, process::Process};
use crate::{contract::opentyped::linter, places::Places, repository::Repository};

/// A rule's module running for one check, in a sandbox: it reads the repository's files, its
/// error stream reaches the person, and it reaches nothing else. What it asks of each interface
/// of `rule.wit`, the part named for it answers: its files, code, packages and process.
pub(crate) struct Guest {
    wasi: WasiCtx,
    table: ResourceTable,
    files: Files,
    code: Code,
    packages: Packages,
    process: Process,
}

impl Guest {
    /// One in `repository`, its files placed by `places`, where `permissions` let it run commands.
    pub(crate) fn new(
        repository: &Arc<Repository>,
        places: &Arc<Places>,
        permissions: &[Permission],
    ) -> wasmtime::Result<Self> {
        let root = repository.root.clone();
        let mut wasi = WasiCtxBuilder::new();
        wasi.inherit_stderr();
        wasi.preopened_dir(&root, "/", FsPerms::ReadOnly)?;
        Ok(Self {
            wasi: wasi.build(),
            table: ResourceTable::new(),
            files: Files::new(Arc::clone(repository), Arc::clone(places)),
            code: Code::new(Arc::clone(repository), Arc::clone(places)),
            packages: Packages::new(Arc::clone(repository)),
            process: Process::new(root, permissions),
        })
    }

    /// Links each interface of `rule.wit` to the part of it that answers it.
    pub(crate) fn link(linker: &mut Linker<Self>) -> wasmtime::Result<()> {
        linter::files::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.files)?;
        linter::code::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.code)?;
        linter::packages::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.packages)?;
        linter::process::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.process)
    }

    /// The permissions that let a command it asked for.
    pub(crate) fn used(self) -> Vec<Permission> {
        self.process.used()
    }
}

impl WasiView for Guest {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.wasi, table: &mut self.table }
    }
}
