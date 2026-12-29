export type PathKind = 'file' | 'directory' | 'either';

export const rootLabel = 'Repository root';

export function directoryName(path: string, missing = false) {
  return (missing ? 'Missing · ' : '') + (path === '.' ? rootLabel : path + '/');
}

export function directoryIssue(path: string, folders: readonly string[]) {
  if (!folders.includes(path)) return 'Choose a listed directory.';
  return trackedIssue(path, 'directory');
}

export function parentOf(path: string) {
  const slash = path.lastIndexOf('/');
  return slash > 0 ? path.slice(0, slash) : '.';
}

// Keep tracked paths verbatim. In particular, a leading space can be part of a filename.
export function trackedIssue(path: string, kind: Exclude<PathKind, 'either'>) {
  if (kind === 'directory' && path === '.') return;
  if (!path)
    return kind === 'file' ? 'Choose a file.' : 'Choose a directory or use . for the root.';
  if (new TextEncoder().encode(path).length > 4096) return 'Use a path of at most 4,096 bytes.';
  if (/[\\:\p{Cc}]/u.test(path))
    return 'Use / between names and omit colons and control characters.';
  const parts = path.split('/');
  if (parts.some((part) => !part || part === '.' || part === '..'))
    return 'Use a relative path without empty, . or .. segments.';
  if (parts.some((part) => /[. ]$/.test(part))) return 'Names cannot end in a space or period.';
  if (parts.some((part) => part.toLowerCase() === '.git')) return 'Choose a path outside .git.';
  if (/\.(db|sqlite3?)$/i.test(path)) return 'Database files cannot be tracked.';
}

// Code tools also accept comma-separated targets. A picked filename may itself contain a comma.
export function targetText(target: string) {
  return target.replaceAll(',', '\\,');
}

export function toolPaths(value: string, commas = false) {
  return value
    .split(commas ? /\n|(?<!\\),/ : /\n/)
    .map((part) => (commas ? part.replaceAll('\\,', ',') : part).trim())
    .filter(Boolean);
}

export function validLine(line: number) {
  return Number.isSafeInteger(line) && line > 0 && line <= 0xffffffff;
}

export function lineNumber(text: string) {
  if (!/^[+-]?\d+(\.\d+)?$/.test(text)) return;
  if (/^\d+$/.test(text) && validLine(Number(text))) return Number(text);
  return 'Line numbers must be positive whole numbers up to 4,294,967,295.';
}

function selectorIssue(value: string) {
  const selector = value.replaceAll('::', '.');
  const colon = selector.indexOf(':');
  if (colon < 0) return;
  const suffix = selector.slice(colon + 1);
  if (!colon || !suffix.trim() || suffix.includes(':'))
    return 'Use a file followed by a line number or symbol, such as src/main.rs:12.';
  const line = lineNumber(suffix);
  if (typeof line === 'string') return line;
}

export function toolIssue(paths: string[], kind: PathKind, symbols = false) {
  if (symbols && paths.length > 25) return 'Select at most 25 targets.';
  for (const [index, path] of paths.entries()) {
    const problem = toolPathIssue(path, kind, symbols);
    if (problem) return paths.length > 1 ? 'Path ' + String(index + 1) + ' · ' + problem : problem;
  }
}

function toolPathIssue(path: string, kind: PathKind, symbols: boolean) {
  if (/^(?:\/|[a-z]:[\\/])|\\|(^|\/)\.\.(\/|$)|\p{Cc}/iu.test(path))
    return 'Use a repository-relative path with / between names.';
  if (kind === 'file' && (path === '.' || path.endsWith('/'))) return 'Choose a file or symbol.';
  if (symbols) return selectorIssue(path);
  if (path.includes(':')) return 'Enter a path without a line number or symbol.';
}
