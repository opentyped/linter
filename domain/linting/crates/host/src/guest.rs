//! A rule's module, run as a guest for one check, and what answers it.

pub(crate) mod bindings;
mod code;
mod files;
pub(crate) mod layout;
pub(crate) mod module;
pub(crate) mod modules;
mod packages;
mod rejection;
mod request;
pub(crate) mod run;

use std::sync::Arc;

use spec::Command;
use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

use self::{
    bindings::opentyped::linter, code::Code, files::Files, layout::Layout, packages::Packages,
};
use crate::{repository::Repository, shell::Shell};

/// A rule's module running for one check, in a sandbox: it reads the repository's files, its
/// error stream reaches the person, and it reaches nothing else. What it asks of each interface
/// of `rule.wit`, one part answers: its files, code, packages and shell.
pub(crate) struct Guest {
    wasi: WasiCtx,
    table: ResourceTable,
    files: Files,
    code: Code,
    packages: Packages,
    shell: Shell,
}

impl Guest {
    /// One in `repository`, laid out in `layout`, where `permissions` let it run commands.
    pub(crate) fn new(
        repository: &Arc<Repository>,
        layout: &Arc<Layout>,
        permissions: &[Command],
    ) -> wasmtime::Result<Self> {
        let root = repository.root.clone();
        let mut wasi = WasiCtxBuilder::new();
        wasi.inherit_stderr();
        wasi.preopened_dir(&root, "/", FsPerms::ReadOnly)?;
        Ok(Self {
            wasi: wasi.build(),
            table: ResourceTable::new(),
            files: Files::new(Arc::clone(repository), Arc::clone(layout)),
            code: Code::new(Arc::clone(repository), Arc::clone(layout)),
            packages: Packages::new(Arc::clone(repository)),
            shell: Shell::new(root, permissions),
        })
    }

    /// Links each interface of `rule.wit` to the part of it that answers it.
    pub(crate) fn link(linker: &mut Linker<Self>) -> wasmtime::Result<()> {
        linter::files::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.files)?;
        linter::code::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.code)?;
        linter::packages::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.packages)?;
        linter::process::add_to_linker::<_, HasSelf<_>>(linker, |guest| &mut guest.shell)
    }

    /// The permissions that let a command it asked for.
    pub(crate) fn used(self) -> Vec<Command> {
        self.shell.used()
    }
}

impl WasiView for Guest {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.wasi, table: &mut self.table }
    }
}
