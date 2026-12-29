import Back from '@mui/icons-material/ArrowBack';
import Button from '@mui/material/Button';

import { code, type Go, type Item, type Page, type Query } from '@/api/code';
import { showDependencies } from '@/api/tools';

import * as S from './styles';

export function Path({ path, go, root = false }: { path: string; go: Go; root?: boolean }) {
  const parts = path.split('/').filter((p) => p && p !== '.');
  if (root) parts.unshift('Repository');
  return parts.map((part, i) => {
    const target = parts.slice(root ? 1 : 0, i + 1).join('/') || '.';
    const current = root && i === parts.length - 1;
    return (
      <button
        key={target}
        disabled={current}
        aria-current={current ? 'location' : undefined}
        title={current ? path : target === '.' ? 'Browse repository' : `Browse ${target}`}
        onClick={() => {
          go({ mode: code.outline, targets: [target] });
        }}
      >
        {part}
      </button>
    );
  });
}

function Heading({ query, go }: { query: Query; go: Go }) {
  if (query.mode === code.search) return <strong>Results for “{query.query}”</strong>;
  const [target] = query.targets;
  if (query.targets.length !== 1 || !target)
    return <strong>{query.targets.length} selections</strong>;
  return <Path path={target} go={go} root />;
}

function unexpandedDependency(item: Item) {
  return item.role === 'dependency' && !item.source;
}

function More({ page, go }: { page: Page; go: Go }) {
  const { query, result } = page;
  if (query.mode === code.search)
    return (
      <Button
        onClick={() => {
          go({ mode: code.outline, targets: ['.'] });
        }}
      >
        Browse files
      </Button>
    );
  if (query.mode === code.expand && query.context == null && (query.depth ?? 0) < 3) {
    if (!result.files.some((file) => file.items.some(unexpandedDependency))) return null;
    const depth = (query.depth ?? 0) + 1;
    return (
      <Button
        onClick={() => {
          go({ mode: code.expand, targets: query.targets, depth });
        }}
      >
        {depth === 1 ? showDependencies : 'Show next dependencies'}
      </Button>
    );
  }
  if (query.mode !== code.outline) return null;
  const functions = query.kind === 'function';
  return (
    <Button
      onClick={() => {
        go({
          mode: code.outline,
          targets: query.targets,
          kind: functions ? undefined : 'function',
        });
      }}
    >
      {functions ? 'Show all kinds' : 'Functions only'}
    </Button>
  );
}

type Props = { page: Page; go: Go; back?: () => void };

export function Location({ page, back, go }: Props) {
  const {
    query,
    result: { next },
  } = page;
  return (
    <S.Trail>
      {back && (
        <Button startIcon={<Back />} onClick={back}>
          Back
        </Button>
      )}
      <nav
        aria-label="Current location"
        ref={(node) => {
          if (node) node.scrollLeft = node.scrollWidth;
        }}
      >
        <Heading query={query} go={go} />
      </nav>
      <More page={page} go={go} />
      {next !== undefined && next > (query.offset ?? 0) && (
        <Button
          onClick={() => {
            go({ ...query, offset: next });
          }}
        >
          Next page
        </Button>
      )}
    </S.Trail>
  );
}
