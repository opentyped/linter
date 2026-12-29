import type { SpecNode } from '@/_components/status';

export type Scope = {
  path: string[];
  name: string;
  layer?: SpecNode;
  description?: SpecNode;
  settings: SpecNode[];
};
type Entry = { scope: Scope; node: SpecNode };

// These spec directives have glossary entries instead of module declarations.
const directives = new Set(['language', 'architect', 'ignore', 'tests', 'model', 'connect']);

function scopes(nodes: SpecNode[], path: string[], layer?: SpecNode): Scope[] {
  const inner = nodes.filter((n) => n.name === 'layer');
  const scope = {
    name:
      path.at(-1) ?? (inner.some((n) => n.args[0] === 'Project') ? 'Project (root)' : 'Project'),
    path,
    layer,
    description: nodes.find((n) => n.name === 'describe'),
    settings: nodes.filter((n) => !['layer', 'describe', 'rule'].includes(n.name)),
  };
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
    // Only connect can be declared as a rule, even after its first use.
    directive: directives.has(name) && !(name === 'connect' && declarations.has(name)),
    declarations: declarations.get(name) ?? [],
    entries: uses.get(name) ?? [],
  }));
  return { layers, rules: rules.sort((a, b) => Number(a.directive) - Number(b.directive)) };
}

export type Rule = { name: string; directive: boolean; declarations: SpecNode[]; entries: Entry[] };

// The outline also uses this text as the address. Keep ordinary layer links intact.
function segment(name: string) {
  return !name || name === 'Project (root)' || name === '.' || name === '..' || /[\/"]/.test(name)
    ? JSON.stringify(name)
    : name;
}

export function label(scope: Scope) {
  return scope.layer ? scope.path.map(segment).join('/') : scope.name;
}

// A uses argument names a path relative to the parent. A link only navigates to it.
export function relativeLayer(layers: Scope[], scope: Scope, name: string) {
  const path = [...scope.path.slice(0, -1), ...name.split('/')];
  return layers.find(
    (s) => s.path.length === path.length && path.every((part, i) => s.path[i] === part),
  );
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
