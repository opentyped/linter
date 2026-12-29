import Unlock from '@mui/icons-material/LockOpenOutlined';
import Lock from '@mui/icons-material/LockOutlined';
import Alert from '@mui/material/Alert';
import Tab from '@mui/material/Tab';
import Tabs from '@mui/material/Tabs';
import TextField from '@mui/material/TextField';
import { Fragment, type KeyboardEvent, useMemo, useRef, useState } from 'react';

import { type Architecture, scrollable, Status } from '@/_components/status';
import { ruleSourceLink } from '@/api/routes';
import { useReplace, useRoute } from '@/route';
import type { Resource } from '@/store/app';

import { type Jump, LayerDetails, RuleDetails } from './_components/details';
import { indexSpec, label, matchesLayer, matchesRule } from './_components/model';
import { Browser, Screen, Source, Toolbar } from './_components/styles';

type View = 'Layers' | 'Rules' | 'Source';

export function Spec({ arch, retry }: { arch: Resource<Architecture>; retry: () => void }) {
  if (!arch.data) return <Status error={arch.error} label="Loading rules…" retry={retry} />;
  if (!arch.data.spec.trim())
    return <Alert severity="info">No stopslop.spec found in this project.</Alert>;
  return <Explorer data={arch.data} />;
}

function useRuleSelection(hasRules: boolean) {
  const { detail } = useRoute();
  const replace = useReplace();
  const screen = useRef<HTMLDivElement>(null);
  const [area, ...parts] = detail.split('/');
  const key = parts.join('/');
  const definitions = area === 'definitions' || (!area && hasRules);
  const [tab, select] = useState<View>(
    area === 'source' ? 'Source' : definitions ? 'Rules' : 'Layers',
  );
  const [query, set] = useState('');
  const [layer, setLayer] = useState(area === 'layers' ? key : '');
  const [rule, setRule] = useState(area === 'definitions' ? key : '');
  const [line, mark] = useState(area === 'source' && /^[1-9]\d*$/.test(key) ? Number(key) : 0);

  function pick(id: string) {
    setLayer(id);
    replace(id ? '/rules/layers/' + encodeURIComponent(id) : '/rules/layers');
  }

  function choose(id: string) {
    setRule(id);
    replace(id ? '/rules/definitions/' + encodeURIComponent(id) : '/rules/definitions');
  }

  function open(next: View, target?: { id?: string; line?: number }) {
    select(next);
    set('');
    const selectedLine = target?.line ?? 0;
    mark(selectedLine);
    if (next === 'Source') replace(ruleSourceLink(selectedLine).slice(1));
    if (next === 'Rules') choose(target?.id ?? rule);
    if (next === 'Layers') pick(target?.id ?? layer);
    if (target)
      requestAnimationFrame(() => {
        if (document.activeElement === document.body)
          screen.current
            ?.querySelector<HTMLElement>('article, pre')
            ?.focus({ preventScroll: true });
      });
  }

  const jump: Jump = {
    layer: (s) => {
      open('Layers', { id: label(s) });
    },
    rule: (name) => {
      open('Rules', { id: name });
    },
    source: (n) => {
      open('Source', { line: n });
    },
  };

  function search(value: string) {
    set(value);
    if (line) {
      mark(0);
      replace('/rules/source');
    }
  }

  return { screen, layer, rule, line, tab, query, search, pick, choose, open, jump };
}

function Explorer({ data }: { data: Architecture }) {
  const { spec, locked, specTree, specError } = data;
  const { layers, rules } = useMemo(() => indexSpec(specTree), [specTree]);
  const count = rules.filter((r) => !r.directive).length;
  const { screen, layer, rule, line, tab, query, search, pick, choose, open, jump } =
    useRuleSelection(count > 0);
  const view = specTree.length && !specError ? tab : 'Source';
  return (
    <Screen ref={screen}>
      <Toolbar>
        <h2>stopslop.spec</h2>
        <span>
          {locked ? <Lock /> : <Unlock />}
          {locked ? 'Locked' : 'Unlocked'}
        </span>
        <TextField
          size="small"
          type="search"
          label={'Search ' + view.toLowerCase()}
          value={query}
          onChange={(e) => {
            search(e.target.value);
          }}
        />
        {!!specTree.length && !specError && (
          <Tabs
            value={view}
            aria-label="Specification views"
            variant={scrollable}
            onChange={(_, v: View) => {
              open(v);
            }}
          >
            <Tab value="Rules" label={`Rules (${count})`} />
            <Tab value="Layers" label={`Layers (${layers.length - 1})`} />
            <Tab value="Source" label="Source" />
          </Tabs>
        )}
      </Toolbar>
      {specError && <Alert severity="warning">{specError}</Alert>}
      {view === 'Source' ? (
        <Raw {...{ spec, line, query }} />
      ) : (
        <Outline
          {...{ view, layers, rules, layer, rule, jump, pick, choose }}
          query={query.trim().toLowerCase()}
        />
      )}
    </Screen>
  );
}

type Props = ReturnType<typeof indexSpec> & {
  view: View;
  layer: string;
  rule: string;
  query: string;
  jump: Jump;
  pick: (name: string) => void;
  choose: (name: string) => void;
};

function move(event: KeyboardEvent<HTMLElement>) {
  if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
  const buttons = Array.from(event.currentTarget.querySelectorAll('button'));
  const index = buttons.findIndex((button) => event.target === button);
  if (index < 0) return;
  const next = new Map([
    ['ArrowUp', index - 1],
    ['ArrowDown', index + 1],
    ['Home', 0],
    ['End', buttons.length - 1],
  ]).get(event.key);
  if (next === undefined) return;
  event.preventDefault();
  buttons[next]?.focus();
}

function reveal(el: HTMLButtonElement | null) {
  el?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
}

function Outline({ view, layers, rules, layer, rule, query, jump, pick, choose }: Props) {
  const list =
    view === 'Layers'
      ? layers
          .filter((s) => matchesLayer(s, query))
          .map((s) => ({
            id: label(s),
            name: s.path.at(-1) ?? 'Project',
            depth: s.path.length,
            count: s.settings.length,
            directive: false,
            select: () => {
              pick(label(s));
            },
            detail: <LayerDetails scope={s} {...{ layers, jump }} />,
          }))
      : rules
          .filter((r) => matchesRule(r, query))
          .map((r) => ({
            id: r.name,
            name: r.name,
            depth: 0,
            count: r.entries.length,
            directive: r.directive,
            select: () => {
              choose(r.name);
            },
            detail: <RuleDetails rule={r} jump={jump} />,
          }));
  const selected = view === 'Layers' ? layer : rule;
  const current =
    list.find((item) => item.id === selected) ?? (!selected || query ? list[0] : undefined);
  if (!list.length) return <p role="status">No matching {view.toLowerCase()}.</p>;
  return (
    <Browser>
      <nav aria-label={view} onKeyDown={move}>
        {list.map((item, index) => (
          <Fragment key={item.id}>
            {item.directive && !list[index - 1]?.directive && <h4>Spec directives</h4>}
            <button
              title={item.id}
              aria-current={item === current}
              ref={item === current ? reveal : undefined}
              style={{ paddingLeft: 9 + Math.min(item.depth, 6) * 12 }}
              onClick={item.select}
            >
              {query ? item.id : item.name}
              <small title="Local settings">{item.count}</small>
            </button>
          </Fragment>
        ))}
      </nav>
      <article
        key={view + (current?.id ?? selected)}
        tabIndex={-1}
        aria-label={current?.id ?? selected}
      >
        {current ? (
          <div className="columns">{current.detail}</div>
        ) : (
          <p role="status">{selected} is missing from this specification.</p>
        )}
      </article>
    </Browser>
  );
}

function Raw({ spec, line, query }: { spec: string; line: number; query: string }) {
  const lines = spec
    .split('\n')
    .map((text, i) => ({ text, n: i + 1 }))
    .filter(({ text }) => text.toLowerCase().includes(query.toLowerCase()));
  return (
    <Source aria-label="Specification source" tabIndex={0}>
      {lines.map(({ text, n }) => (
        <span
          key={n}
          data-selected={line === n}
          aria-current={line === n ? 'location' : undefined}
          ref={(el) => {
            if (el && line === n) el.scrollIntoView({ block: 'center' });
          }}
        >
          <i>{n}</i>
          {text}
          {'\n'}
        </span>
      ))}
      {!lines.length && 'No matching lines'}
    </Source>
  );
}
