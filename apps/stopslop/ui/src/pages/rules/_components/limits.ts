import type { SpecNode } from '@/_components/status';

// The module's example can use different values. Only explain boundaries that
// the current check actually supplies, leaving other properties as written.
const maximum = new Map([
  ['nesting', 'levels of nesting'],
  ['untracked', 'untracked files'],
  ['siblings', 'files with the same first word per directory'],
  ['markdown', 'bytes per allowed Markdown file'],
  ['documented', 'lines in the required opening comment'],
]);

export const noDependencies = 'No other layers allowed.';

function count({ name, props }: SpecNode) {
  const { max, min, words } = props;
  if (name === 'name' && words) return `At most ${words} words per name`;
  if (name === 'lines' && max) return `At most ${max} lines`;
  if (name === 'params' && max) return `At most ${max} parameters`;
  if (name === 'has') return required(min, max);
}

function required(min?: string, max?: string) {
  if (min && min === max) return `Exactly ${min} required`;
  if (min && max) return `Between ${min} and ${max}, inclusive`;
  if (max) return max === '0' ? 'None allowed' : `At most ${max} allowed`;
  return `At least ${min ?? '1'} required`;
}

export function limit(node: SpecNode, rule: string) {
  const { name, args, props } = node;
  if (rule === 'each') return count(node);
  if (name !== rule) return;
  const unit = maximum.get(name);
  if (unit && props.max) return `Allows up to ${props.max} ${unit}.`;
  if (name === 'uses' && !args.length) return noDependencies;
  if (name === 'opens' && !args.length) return 'No wildcard imports allowed.';
  if (name === 'twins') return twins(props);
  return threshold(node);
}

function twins({ fields, members }: SpecNode['props']) {
  const parts = [
    fields && `${fields} matching fields`,
    members && `${members} matching enum members`,
  ].filter(Boolean);
  if (parts.length) return `Reports types that share at least ${parts.join(' or ')}.`;
}

function threshold({ name, props }: SpecNode) {
  const { length, lines, decisions, most } = props;
  if (name === 'single' && props.arguments)
    return `Reports private functions or methods with at least ${props.arguments} arguments and just one direct call in the same file.`;
  if (name === 'copies' && lines)
    return `Reports repeated blocks of ${lines} or more consecutive lines.`;
  if (name === 'once' && length)
    return `Reports literals of at least ${length} characters repeated across files.`;
  if (name === 'slim' && most && lines && decisions)
    return `At least ${most}% of functions in each package must stay within both limits of ${lines} lines and ${decisions} decisions.`;
}
