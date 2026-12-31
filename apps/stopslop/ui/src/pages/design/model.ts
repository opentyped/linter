import { descriptive, roleLabels } from '@/_components/design/relationships';
import type { KnowledgeView, Schema } from '@/api/http';

export type View = KnowledgeView;

export type Claim = Schema['Assertion'];

export type Row = Schema['Edge'];

export type DialogChoice = 'review' | 'questions' | { remove: string };

export const refreshGraph = 'Refresh graph';

export function graphFile(name: string, version?: string | null) {
  return '.stopslop/kg/' + name + (version ? '/' + version + '.yaml.gz' : '.yaml');
}

export const reviewSource = ' · Review source';

export const evidenceWarning = 'Evidence needs review';

export function wording(claim: Claim) {
  const { subject, negative, predicate, object } = claim.triple;
  const sentence = [subject, (negative ? 'not ' : '') + predicate, object].join(' → ');
  return [sentence, ...roleLabels(claim)].join(' · ');
}

export function kind({ proposal, triple, rule }: Claim, gates?: string[]) {
  if (proposal) return 'Proposal';
  const { mode = descriptive, negative } = triple;
  const labels = [];
  if (mode !== descriptive) labels.push(mode.charAt(0).toUpperCase() + mode.slice(1));
  else if (rule) labels.push('Policy');
  if (rule) {
    const { any, unless, trigger, after, before } = rule;
    if ([any?.length, unless?.length, trigger, after, before, gates?.length].some(Boolean))
      labels.push('Conditional');
  }
  if (negative) labels.push('Negative');
  return labels.join(' · ') || 'Sourced';
}

export function tone({ proposal, triple }: Claim) {
  if (proposal) return 'proposal';
  return triple.negative ? 'negative' : triple.mode;
}

export function tally(count: number, noun: string) {
  return `${count} ${noun}${count === 1 ? '' : 's'}`;
}

export function uses(view: View, id: string) {
  if (view.version) return [];
  return view.flow_links.filter(
    ({ graph, entity }) => graph === view.graph_name && view.entity_ids[entity] === id,
  );
}

export function references(view: View, id: string) {
  return view.references.filter(({ target }) => {
    if ('concept' in target) return target.concept === id;
    if ('assertion' in target) return target.assertion === id;
    return false;
  });
}

export function review(view: View) {
  const pending = Object.entries(view.graph.pending ?? {});
  const changed = view.references.filter((ref) => ref.status.state !== 'current');
  const stale = view.stale.filter((id) => Object.hasOwn(view.graph.assertions, id));
  const disputed = new Set(pending.flatMap(([, candidate]) => candidate.conflicts));
  return {
    pending,
    changed,
    stale,
    disputed,
    total: pending.length + changed.length + stale.length,
  };
}

// Only adjacent equal endpoints share a node. Each verb keeps its own two
// connections so unrelated subjects and objects cannot form new statements.
export function endpoints(rows: Row[], side: 0 | 2, view: View) {
  const groups: { key: string; label: string; start: number; span: number; ids: Set<string> }[] =
    [];
  rows.forEach((row, start) => {
    const key = row.ids[side];
    const label = row.labels[side];
    if (!key || !label) return;
    const last = groups.at(-1);
    const group = last?.key === key ? last : { key, label, start, span: 0, ids: new Set<string>() };
    if (last !== group) groups.push(group);
    group.span++;
    for (const member of row.members) {
      const id = view.terms[member]?.[side];
      if (id) group.ids.add(id);
    }
  });
  return groups;
}
