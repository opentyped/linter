//! Only explicitly public tracing metadata crosses into project storage.
use super::entry::Entry;
use std::{
    collections::BTreeMap,
    fmt,
    path::{Path, PathBuf},
    sync::{Weak, mpsc::SyncSender},
    time::SystemTime,
};
use tracing::{
    Event, Metadata, Span,
    field::{Field, Visit},
    span,
};
use tracing_subscriber::{Layer, Registry, layer::Context, registry::LookupSpan as _};

pub(super) type Sender = SyncSender<(PathBuf, Entry)>;
pub(super) struct DbLayer(pub(super) Weak<Sender>);

struct Project(PathBuf);

/// Attach a directory to an operation span without ever recording the path
/// as a tracing field. Descendant events inherit the nearest such destination.
pub fn project(span: &Span, directory: &Path) {
    span.with_subscriber(|(id, dispatch)| {
        if let Some(registry) = dispatch.downcast_ref::<Registry>()
            && let Some(parent) = registry.span(id)
        {
            parent.extensions_mut().replace(Project(directory.to_owned()));
        }
    });
}

fn public(metadata: &Metadata<'_>) -> bool {
    metadata.target() == "activity" || metadata.target().starts_with("stopslop::")
}

impl Layer<Registry> for DbLayer {
    fn enabled(&self, metadata: &Metadata<'_>, _: Context<'_, Registry>) -> bool {
        public(metadata)
    }

    fn on_new_span(&self, attrs: &span::Attributes<'_>, id: &span::Id, ctx: Context<'_, Registry>) {
        let Some(span) = ctx.span(id) else { return };
        let mut fields = Fields::default();
        attrs.record(&mut fields);
        span.extensions_mut().insert(fields);
    }

    fn on_record(&self, id: &span::Id, values: &span::Record<'_>, ctx: Context<'_, Registry>) {
        let Some(span) = ctx.span(id) else { return };
        if let Some(fields) = span.extensions_mut().get_mut::<Fields>() {
            values.record(fields);
        }
    }

    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, Registry>) {
        let Some(sender) = self.0.upgrade() else { return };
        let Some(scope) = ctx.event_scope(event) else { return };
        let mut fields = Fields::default();
        event.record(&mut fields);
        // Prefer event fields, then the innermost span, stopping at the project boundary.
        for span in scope {
            let extensions = span.extensions();
            if let Some(parent) = extensions.get::<Fields>() {
                fields.inherit(parent);
            }
            if let Some(project) = extensions.get::<Project>() {
                let directory = project.0.clone();
                drop(extensions);
                let _queued = sender.try_send((directory, fields.entry(event.metadata())));
                return;
            }
        }
    }
}

/// Public tracing fields shared by operation spans and the project log.
#[derive(Clone, Copy, strum::AsRefStr, strum::EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum ActivityField {
    /// Client that initiated the operation.
    Origin,
    /// Registered operation name.
    Operation,
    /// Public error classification.
    ErrorKind,
    /// Static event summary.
    Message,
    /// Workflow run number.
    RunId,
    /// Workflow assignment number.
    AssignmentId,
    /// Checklist position.
    Position,
    /// Elapsed milliseconds.
    DurationMs,
}

#[derive(Default)]
struct Fields(BTreeMap<String, String>);

impl Fields {
    fn inherit(&mut self, parent: &Self) {
        for (key, value) in &parent.0 {
            self.0.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }

    fn entry(mut self, metadata: &Metadata<'_>) -> Entry {
        let elapsed = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default();
        Entry {
            id: 0,
            at: i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
            level: metadata.level().as_str().to_ascii_lowercase(),
            target: metadata.target().to_owned(),
            message: self.0.remove(ActivityField::Message.as_ref()),
            run_id: self.0.remove(ActivityField::RunId.as_ref()),
            assignment_id: self.0.remove(ActivityField::AssignmentId.as_ref()),
            fields: self.0,
        }
    }
}

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        use ActivityField::{AssignmentId, ErrorKind, Message, Operation, Origin, RunId};
        let public = match field.name().parse() {
            Ok(Origin | Operation | ErrorKind | Message) => value.len() <= 256,
            Ok(RunId | AssignmentId) => value.parse::<i64>().is_ok_and(|id| id > 0),
            _ => false,
        };
        if public {
            self.0.insert(field.name().to_owned(), value.to_owned());
        }
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        use ActivityField::{AssignmentId, DurationMs, Position, RunId};
        if matches!(field.name().parse(), Ok(DurationMs | RunId | AssignmentId | Position)) {
            self.0.insert(field.name().to_owned(), value.to_string());
        }
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        if let Ok(value) = i64::try_from(value) {
            self.record_i64(field, value);
        }
    }

    // Never stringify debug payloads, errors, or interpolated message arguments.
    fn record_debug(&mut self, _: &Field, _: &dyn fmt::Debug) {}
}
