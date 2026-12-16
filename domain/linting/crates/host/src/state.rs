//! One run of one rule: what it may reach, and who answers it.

use std::sync::Arc;

use wasmtime::component::{HasSelf, Linker, ResourceTable};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

use crate::{
    bindings::opentyped::linter, code::Code, layout::Layout, packages::Packages,
    processes::Processes, project::Project,
};

/// What one run of one rule has.
pub(crate) struct State {
    wasi: WasiCtx,
    table: ResourceTable,
    layout: Layout,
    code: Code,
    packages: Packages,
    pub(crate) processes: Processes,
}

impl State {
    /// That of a rule that may run the commands `run` in `project`.
    pub(crate) fn new(wasi: WasiCtx, project: &Arc<Project>, run: Vec<String>) -> Self {
        Self {
            wasi,
            table: ResourceTable::new(),
            layout: Layout(Arc::clone(project)),
            code: Code::new(Arc::clone(project)),
            packages: Packages(Arc::clone(project)),
            processes: Processes { project: Arc::clone(project), run, ran: Vec::new() },
        }
    }

    /// Has `linker` ask each part of it what is that one's.
    pub(crate) fn link(linker: &mut Linker<Self>) -> wasmtime::Result<()> {
        linter::files::add_to_linker::<_, HasSelf<_>>(linker, |state| &mut state.layout)?;
        linter::code::add_to_linker::<_, HasSelf<_>>(linker, |state| &mut state.code)?;
        linter::packages::add_to_linker::<_, HasSelf<_>>(linker, |state| &mut state.packages)?;
        linter::process::add_to_linker::<_, HasSelf<_>>(linker, |state| &mut state.processes)?;
        packager::manifests::add_to_linker::<_, HasSelf<_>>(linker, |state| &mut state.packages)
    }
}

impl WasiView for State {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView { ctx: &mut self.wasi, table: &mut self.table }
    }
}
