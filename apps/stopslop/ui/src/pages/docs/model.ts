import {
  trimWhitespace,
  trimWhitespaceEnd,
  withoutWhitespace,
} from '@/_components/markdown/whitespace';
import { trackedIssue } from '@/_components/path/model';
import { ApiError, getDoc, listDocs, listTemplates, putDoc, type Schema } from '@/api/http';
import { validDocumentId } from '@/api/routes';

export type Document = Schema['Document'];

export type Summary = Catalog['documents'][number];

export type Template = Schema['DocumentTemplate'];

export type Draft = Omit<Schema['DocumentInput'], 'revision'> & Schema['DocumentLinks'];

export type Catalog = Schema['DocumentList'] & { templates: Template[] };

export type Session = { draft: Draft; base?: Document; incoming?: Document };

export { getDoc as read, listDocs as list, listTemplates as templates };

export const slug = (id: string) => id.trim().replace(/\.md$/, '');

export const staleRevision = 'stale_revision';

export const workflowTemplate = 'workflow';

export function managedRun({ template, workflow_id }: Summary | Draft) {
  if (template === workflowTemplate && workflow_id && workflow_id > 0) return workflow_id;
}

function write({ draft, base }: Session) {
  const { id, template, body, files } = draft;
  return putDoc({
    id: slug(id),
    template,
    body,
    files,
    location: draft.location,
    folders: draft.folders,
    workflow_id: draft.workflow_id ?? undefined,
    revision: base?.revision,
  });
}

function missingFolder(error: ApiError, draft: Draft) {
  return (
    error.kind === 'not_found' &&
    error.reason === 'missing_folder' &&
    [draft.location, ...draft.folders].some((path) => path === error.details.metadata?.path)
  );
}

export async function save(session: Session) {
  try {
    const saved = await write(session);
    return { base: saved, draft: saved, incoming: undefined };
  } catch (error) {
    const { base, draft } = session;
    if (!(error instanceof ApiError)) throw error;
    if (missingFolder(error, draft)) {
      const { folders } = await listDocs();
      return { error, folders };
    }
    if (
      !base ||
      error.kind !== 'aborted' ||
      error.reason !== staleRevision ||
      error.details.metadata?.id !== base.id
    )
      throw error;
    const incoming = await getDoc(base.id);
    if (
      [base, draft, incoming].some((doc) => doc.folders.length > 0) ||
      incoming.location !== base.location
    ) {
      const { folders } = await listDocs();
      return { base, draft, incoming, folders };
    }
    return { base, draft, incoming };
  }
}

export function start(template: Template): Session {
  const id = template.id === 'goal' ? 'goal' : '';
  return {
    draft: {
      id,
      template: template.id,
      body: template.starter,
      files: [],
      folders: [],
      location: '.',
    },
  };
}

export function dirty({ base, draft }: Session) {
  if (!base) return true;
  return (
    draft.location !== base.location ||
    (draft.workflow_id ?? undefined) !== (base.workflow_id ?? undefined) ||
    draft.template !== base.template ||
    draft.body !== base.body ||
    associationsChanged(base, draft)
  );
}

export function reconcile(session: Session, current: Document): Session {
  if (!dirty(session)) return { base: current, draft: current };
  const incoming = session.base?.revision === current.revision ? undefined : current;
  return { ...session, incoming };
}

export function validPath(path: string) {
  return !trackedIssue(path, 'file');
}

function structure(body: string, template: Template) {
  if (!body.trim() || body.includes('\0')) return 'Enter nonempty text without null characters.';
  if (template.shape === 'entities') return entitiesProblem(body);
  if (!template.sections.length) return;
  const lines = body.split(/\r?\n/);
  const first = lines.findIndex((line) => line.trim() !== '');
  const title = lines[first]?.trimEnd() ?? '';
  const { level, name } = headingOrContent(title);
  if (level !== 1 || !name) return 'Start with # followed by a title.';
  if (template.id === 'goal' && title.trimStart() !== '# Goal') return 'Start with # Goal.';
  return checkSections(lines.slice(first + 1), template.sections);
}

function* sectionLines(lines: string[]) {
  let fence = '';
  for (const line of lines) {
    if (!line.trim()) continue;
    const marker = /^ {0,3}(```+|~~~+)/.exec(line)?.[1];
    if (fence) {
      if (marker?.startsWith(fence) && line.trim() === marker) fence = '';
      else yield { level: 0, name: '' };
    } else if (marker) {
      fence = marker;
    } else {
      yield headingOrContent(line);
    }
  }
}

function headingOrContent(line: string) {
  const heading = /^ {0,3}(#{1,6})(?:[ \t]|$)/.exec(line);
  if (!heading?.[1]) return { level: 0, name: '' };
  return { level: heading[1].length, name: line.slice(heading[0].length).trim() };
}

function checkSections(lines: string[], sections: string[]) {
  let index = 0;
  let pending = '';
  for (const { level, name } of sectionLines(lines)) {
    if (level === 1) return 'Use a single title.';
    if (level === 0) pending = '';
    if (level === 2) {
      if (pending) return `Add content under “${pending}”.`;
      if (!sections.includes(name)) continue;
      const next = sections[index++];
      if (!next) return `Remove the duplicate “${name}” section.`;
      if (name !== next) return `Place “${next}” before “${name}”.`;
      pending = name;
    }
  }
  if (pending) return `Add content under “${pending}”.`;
  const next = sections[index];
  if (next) return `Add the “${next}” section.`;
}

function associationsChanged(base: Document, draft: Draft) {
  return (
    base.folders.length !== draft.folders.length ||
    base.folders.some((path) => !draft.folders.includes(path)) ||
    base.files.length !== draft.files.length ||
    base.files.some((file) => !draft.files.includes(file))
  );
}

function needsCorrection(base: Document, draft: Draft) {
  const changedSources = base.stale && (!base.template_violation || base.changed.length > 0);
  return (
    (changedSources || associationsChanged(base, draft)) &&
    withoutWhitespace(base.body) === withoutWhitespace(draft.body)
  );
}

export function problem({ draft, base }: Session, template: Template, catalog: Catalog) {
  const id = slug(draft.id);
  if (!validDocumentId(id)) return 'Use a document ID like api/auth.';
  if ((id === 'goal') !== (template.id === 'goal')) return 'Use goal for the project goal only.';
  if (!base && catalog.documents.some((doc) => slug(doc.id) === id))
    return 'This document ID already exists.';
  const issue = associationIssue(draft, template, catalog);
  if (issue) return issue;
  if (Array.from(draft.body).length > template.max_chars)
    return 'Shorten the document to fit the character limit.';
  if (base && needsCorrection(base, draft))
    return base.template_violation ?? 'Update the text to reflect the file changes.';
  return structure(draft.body, template);
}

export function associationIssue(draft: Draft, template: Template, catalog: Catalog) {
  if (draft.location !== '.' && !catalog.folders.includes(draft.location))
    return 'Choose a directory.';
  if (draft.folders.length && !template.folder_allowed)
    return 'This template does not allow directories.';
  if (draft.folders.some((path) => !catalog.folders.includes(path)))
    return 'Remove or replace the missing folder.';
  if (draft.files.length < template.min_files)
    return template.min_files === 1
      ? 'Link one file.'
      : `Link at least ${template.min_files} files.`;
  if (draft.files.length > template.max_files) return 'Too many linked files.';
  if (draft.files.some((path) => !validPath(path)))
    return 'Remove or replace the invalid file path.';
}

export function sectionNames(starter: string) {
  const names = new Set<string>();
  for (const heading of sectionLines(starter.split(/\r?\n/))) {
    if (heading.level === 2 && heading.name) names.add(heading.name);
  }
  return [...names];
}

function isName(value: string) {
  return /^`[^`,|\\\p{White_Space}]+`$/u.test(value) && /[\p{Alphabetic}\p{Number}_$]/u.test(value);
}

function cells(line = '') {
  if (!/^ {0,3}\|/.test(line) || line.includes('\\|')) return [];
  const fields = line.replace(/[ \t]+$/u, '').split('|');
  if (fields.length !== 5 || fields[4] !== '') return [];
  return fields.slice(1, 4).map(trimWhitespace);
}

function partsProblem(parts: string, entity: string, earlier: Set<string>) {
  if (parts === '—') return;
  const seen = new Set<string>();
  for (const item of parts.split(',')) {
    const part = trimWhitespace(item);
    if (!isName(part)) return 'Use — for a leaf or separate backticked parts with commas.';
    if (part === entity) return 'An entity cannot be its own part.';
    if (!earlier.has(part)) return 'Define each part in an earlier row.';
    if (seen.has(part)) return 'List each part only once.';
    seen.add(part);
  }
}

function rowProblem(line: string, earlier: Set<string>) {
  if (!line.trim()) return 'Remove the blank line inside the Entities table.';
  const [entity, definition, parts] = cells(line);
  if (entity === undefined) return 'Use only table rows with three cells between outer pipes.';
  if (!isName(entity))
    return 'Use a backticked name with a letter, number, _ or $ and no spaces, commas or backslashes.';
  if (earlier.has(entity)) return 'Use a unique entity name.';
  if (!definition) return 'Add a definition for this entity.';
  const issue = partsProblem(parts ?? '', entity, earlier);
  if (issue) return issue;
  earlier.add(entity);
}

function entitiesProblem(body: string) {
  const lines = trimWhitespaceEnd(body).split(/\r?\n/);
  let index = 0;

  function next() {
    while (index < lines.length && !trimWhitespace(lines[index] ?? '')) index++;
    return lines[index++];
  }

  const title = next() ?? '';
  if (!/^ {0,3}#[ \t]/.test(title) || !/[^#\p{White_Space}]/u.test(title))
    return 'Start with # followed by a meaningful title.';
  if (!/^ {0,3}## Entities[ \t]*$/.test(next() ?? ''))
    return 'Put ## Entities directly after the title with at most three leading spaces.';
  if (cells(next()).join(' | ') !== 'Entity | Definition | Parts')
    return 'Start the table with | Entity | Definition | Parts |.';
  if (cells(lines[index++]).join(' | ') !== '--- | --- | ---')
    return 'Put | --- | --- | --- | directly below the table header.';
  if (index === lines.length) return 'Add at least one entity row.';
  const earlier = new Set<string>();
  for (const line of lines.slice(index)) {
    const issue = rowProblem(line, earlier);
    if (issue) return `Line ${index + 1} · ${issue}`;
    index++;
  }
}
