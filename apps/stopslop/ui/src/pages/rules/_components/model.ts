import type { SpecNode } from '@/_components/status';

export type Scope = {
  path: string[];
  layer?: SpecNode;
  description?: SpecNode;
  settings: SpecNode[];
};
type Entry = { scope: Scope; node: SpecNode };

// These spec directives have glossary entries instead of module declarations.
const directives = new Set(['language', 'architect', 'ignore', 'tests', 'model']);

function scopes(nodes: SpecNode[], path: string[], layer?: SpecNode): Scope[] {
  const scope = {
    path,
    layer,
    description: nodes.find((n) => n.name === 'describe'),
    settings: nodes.filter((n) => !['layer', 'describe', 'rule'].includes(n.name)),
  };
  const inner = nodes.filter((n) => n.name === 'layer');
  return [scope, ...inner.flatMap((n) => scopes(n.children, [...path, n.args[0] ?? 'Unnamed'], n))];
}

export function indexSpec(nodes: SpecNode[]) {
  const layers = scopes(nodes, []);
  const entries = layers.flatMap((scope) => scope.settings.map((node) => ({ scope, node })));
  const declarations = Map.groupBy(
    nodes.filter((n) => n.name === 'rule'),
    (n) => n.args[0] ?? n.name,
  );
  const uses = Map.groupBy(entries, (e) => e.node.name);
  const names = [...new Set([...declarations.keys(), ...uses.keys()])].sort();
  const rules = names.map((name) => ({
    name,
    directive: directives.has(name),
    declarations: declarations.get(name) ?? [],
    entries: uses.get(name) ?? [],
  }));
  return { layers, rules: rules.sort((a, b) => Number(a.directive) - Number(b.directive)) };
}

export type Rule = { name: string; directive: boolean; declarations: SpecNode[]; entries: Entry[] };

export function label(scope: Scope) {
  return scope.path.join('/') || 'Project';
}

function text(node: SpecNode): string {
  return [
    node.name,
    ...node.args,
    ...Object.entries(node.props).map(([key, value]) => key + '=' + value),
    ...node.children.map(text),
  ].join(' ');
}

export function matchesLayer(scope: Scope, query: string) {
  return [
    label(scope),
    ...(scope.layer?.args ?? []),
    ...(scope.description?.args ?? []),
    ...scope.settings.map(text),
  ]
    .join(' ')
    .toLowerCase()
    .includes(query);
}

export function matchesRule(rule: Rule, query: string) {
  return [
    rule.name,
    ...rule.declarations.map(text),
    ...rule.entries.flatMap(({ scope, node }) => [
      label(scope) + ' ' + text(node),
      ...(scope.layer?.args.slice(1) ?? []),
    ]),
  ]
    .join(' ')
    .toLowerCase()
    .includes(query);
}
