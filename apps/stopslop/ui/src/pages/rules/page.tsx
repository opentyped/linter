import Alert from '@mui/material/Alert';
import Tab from '@mui/material/Tab';
import Tabs from '@mui/material/Tabs';
import TextField from '@mui/material/TextField';
import { useMemo, useState } from 'react';

import { Lineup } from '@/_components/report';
import { type Architecture, scrollable, Status } from '@/_components/status';
import { ruleSourceLink } from '@/api/routes';
import { useReplace, useRoute } from '@/route';
import type { Resource } from '@/store/app';

import { type Jump, LayerDetails, RuleDetails } from './_components/details';
import { indexSpec, label, matchesLayer, matchesRule } from './_components/model';
import { Browser, Source } from './_components/styles';

type View = 'Layers' | 'Rules' | 'Source';

export function Spec({ arch, retry }: { arch: Resource<Architecture>; retry: () => void }) {
  if (!arch.data) return <Status error={arch.error} label="Loading rules…" retry={retry} />;
  if (!arch.data.spec.trim())
    return <Alert severity="info">No stopslop.spec found in this project.</Alert>;
  return <Explorer data={arch.data} />;
}

function useRuleSelection() {
  const { detail } = useRoute();
  const replace = useReplace();
  const [area, ...parts] = detail.split('/');
  const key = parts.join('/');
  const [tab, select] = useState<View>(
    area === 'source' ? 'Source' : area === 'definitions' ? 'Rules' : 'Layers',
  );
  const [query, set] = useState('');
  const [layer, setLayer] = useState(area === 'layers' ? key : '');
  const [rule, setRule] = useState(area === 'definitions' ? key : '');
  const [line, mark] = useState(area === 'source' && /^[1-9]\d*$/.test(key) ? Number(key) : 0);

  function pick(id: string) {
    setLayer(id);
    replace('/rules/layers/' + encodeURIComponent(id));
  }

  function choose(id: string) {
    setRule(id);
    replace('/rules/definitions/' + encodeURIComponent(id));
  }

  function open(next: View, selectedLine = 0) {
    select(next);
    set('');
    mark(selectedLine);
    if (next === 'Source') replace(ruleSourceLink(selectedLine).slice(1));
    if (next === 'Rules')
      replace(rule ? '/rules/definitions/' + encodeURIComponent(rule) : '/rules/definitions');
    if (next === 'Layers')
      replace(layer ? '/rules/layers/' + encodeURIComponent(layer) : '/rules/layers');
  }

  return { layer, rule, line, tab, query, set, pick, choose, open, mark, replace };
}

function Explorer({ data }: { data: Architecture }) {
  const { spec, locked, specTree, specError } = data;
  const { layers, rules } = useMemo(() => indexSpec(specTree), [specTree]);
  const { layer, rule, line, tab, query, set, pick, choose, open, mark, replace } =
    useRuleSelection();
  const view = specTree.length && !specError ? tab : 'Source';
  const jump: Jump = {
    layer: (s) => {
      open('Layers');
      pick(label(s));
    },
    rule: (name) => {
      open('Rules');
      choose(name);
    },
    source: (n) => {
      open('Source', n);
    },
  };
  return (
    <div className="sheet">
      <Lineup>
        <h2>stopslop.spec — {locked ? 'Locked' : 'Unlocked'}</h2>
        <TextField
          size="small"
          type="search"
          label="Search rules"
          value={query}
          onChange={(e) => {
            set(e.target.value);
            if (line) {
              mark(0);
              replace('/rules/source');
            }
          }}
        />
      </Lineup>
      {specError && <Alert severity="warning">{specError}</Alert>}
      {!!specTree.length && !specError && (
        <Tabs
          value={view}
          aria-label="Specification views"
          variant={scrollable}
          onChange={(_, v: View) => {
            open(v);
          }}
        >
          <Tab value="Layers" label={`Layers (${layers.length - 1})`} />
          <Tab value="Rules" label={`Rules (${rules.length})`} />
          <Tab value="Source" label="Source" />
        </Tabs>
      )}
      {view === 'Source' ? (
        <Raw {...{ spec, line, query }} />
      ) : (
        <Outline
          {...{ view, layers, rules, layer, rule, jump, pick, choose }}
          query={query.trim().toLowerCase()}
        />
      )}
    </div>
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
            select: () => {
              choose(r.name);
            },
            detail: <RuleDetails rule={r} jump={jump} />,
          }));
  const current = list.find((item) => item.id === (view === 'Layers' ? layer : rule)) ?? list[0];
  if (!current) return <p>No matching {view.toLowerCase()}.</p>;
  return (
    <Browser>
      <nav aria-label={view}>
        {list.map((item) => (
          <button
            key={item.id}
            title={item.id}
            aria-current={item === current}
            ref={(el) => {
              if (el && item === current)
                el.scrollIntoView({ block: 'nearest', inline: 'nearest' });
            }}
            style={{ paddingLeft: 8 + Math.min(item.depth, 6) * 12 }}
            onClick={item.select}
          >
            {query ? item.id : item.name}
            <small title="Local settings">{item.count}</small>
          </button>
        ))}
      </nav>
      <article key={view + current.id}>{current.detail}</article>
    </Browser>
  );
}

function Raw({ spec, line, query }: { spec: string; line: number; query: string }) {
  const lines = spec
    .split('\n')
    .map((text, i) => ({ text, n: i + 1 }))
    .filter(({ text }) => text.toLowerCase().includes(query.toLowerCase()));
  return (
    <Source className="source">
      {lines.map(({ text, n }) => (
        <span
          key={n}
          data-selected={line === n}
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
