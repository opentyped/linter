import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  Stack,
  TextField,
} from '@mui/material';
import { useState } from 'react';

import { normalized } from '@/_components/design/ontology';
import { ApiError, updateKnowledge } from '@/api/http';
import { loadError } from '@/store/app';

import { tally, type View } from '../model';
import * as S from './editor-styles';
import { membership } from './layout';

type Props = {
  view: View;
  name: string;
  close: () => void;
  saved: () => void;
};

type Selection = {
  selected: Set<string>;
  select: (next: Set<string>) => void;
};

function useMatches({ graph, ontologies }: View, selected: Set<string>) {
  const { entities, ontology } = graph;
  const card = ontologies[ontology]?.display?.card;
  const types = [...new Set(Object.values(entities).map((entity) => entity.type))].sort();
  const [type, setType] = useState(() =>
    card &&
    types.includes(card) &&
    (!selected.size || [...selected].some((key) => entities[key]?.type === card))
      ? card
      : '',
  );
  const [query, search] = useState('');
  const filter = query.trim().toLowerCase();
  const matches = new Set(
    Object.keys(entities)
      .sort()
      .filter(
        (key) => (!type || entities[key]?.type === type) && key.toLowerCase().includes(filter),
      ),
  );
  return { type, setType, types, query, search, matches };
}

function Entities({ view, name, selected, select }: Pick<Props, 'view' | 'name'> & Selection) {
  const { type, setType, types, query, search, matches } = useMatches(view, selected);
  const owners = membership(view);
  const hidden = selected.difference(matches).size;
  const all = matches.size > 0 && selected.isSupersetOf(matches);

  return (
    <div>
      <S.Filters>
        <input
          type="search"
          aria-label="Filter by name"
          placeholder="Filter by name"
          value={query}
          onChange={(event) => {
            search(event.target.value);
          }}
        />
        <select
          aria-label="Entity type"
          value={type}
          onChange={(event) => {
            setType(event.target.value);
          }}
        >
          <option value="">All types</option>
          {types.map((item) => (
            <option key={item}>{item}</option>
          ))}
        </select>
      </S.Filters>
      <S.Summary>
        <span role="status">
          {selected.size ? `${selected.size - hidden} selected` : 'Select at least one entity'}
          {!!hidden && ` · ${hidden} outside filter`}
        </span>
        <Button
          disabled={!matches.size}
          onClick={() => {
            select(all ? selected.difference(matches) : selected.union(matches));
          }}
        >
          {all ? 'Clear matching' : 'Select matching'} ({matches.size})
        </Button>
      </S.Summary>
      <S.Matches role="group" aria-label="Entities" key={JSON.stringify([type, query])}>
        {!matches.size && <p>No matching entities</p>}
        {[...matches].map((key) => {
          const owner = owners.get(key);
          const source = owner && owner !== name ? `In ${owner}` : '';
          const detail = [!type && view.graph.entities[key]?.type, source]
            .filter(Boolean)
            .join(' · ');
          return (
            <label key={key}>
              <input
                type="checkbox"
                checked={selected.has(key)}
                onChange={() => {
                  select(selected.symmetricDifference(new Set([key])));
                }}
              />
              <span>{key}</span>
              {detail && <small>{detail}</small>}
            </label>
          );
        })}
      </S.Matches>
    </div>
  );
}

function moveMembers(groups: Map<string, string[]>, selected: Set<string>) {
  const next = new Map<string, string[]>();
  const moves: string[] = [];
  for (const [group, members] of groups) {
    const remaining = members.filter((member) => !selected.has(member));
    if (remaining.length) next.set(group, remaining);
    const count = members.length - remaining.length;
    if (count) {
      moves.push(
        remaining.length
          ? `Saving will move ${tally(count, 'member')} from “${group}”.`
          : `Moving all members will remove the empty container “${group}”.`,
      );
    }
  }
  return { next, moves };
}

function useContainer({ view, name, saved }: Props) {
  const [original] = useState(view);
  const groups = new Map(Object.entries(view.graph.containers ?? {}));
  const current = new Set(groups.get(name));
  const [selected, select] = useState(current);
  const [value, edit] = useState(name);
  const [busy, saving] = useState(false);
  const [failure, report] = useState('');
  const title = value.trim();
  groups.delete(name);
  const duplicate = [...groups.keys()].some((key) => normalized(key) === normalized(title));
  const { next, moves } = moveMembers(groups, selected);
  const changed = title !== name || selected.symmetricDifference(current).size > 0;
  const stale = original.graph_name !== view.graph_name || original.revision !== view.revision;
  const blocked = busy || stale || !!view.version || !view.graph_name;
  const ready = !blocked && changed && !duplicate && !!title && selected.size > 0;
  const refresh = 'The graph changed. Refresh the graph and reopen this dialog.';

  async function save(containers: Record<string, string[]>) {
    if (blocked) return;
    saving(true);
    report('');
    try {
      await updateKnowledge({ graph: view.graph_name, revision: view.revision, containers });
      saved();
    } catch (reason) {
      saving(false);
      report(reason instanceof ApiError && reason.kind === 'aborted' ? refresh : loadError(reason));
    }
  }

  function apply() {
    if (!ready) return;
    next.set(title, [...selected]);
    void save(Object.fromEntries(next));
  }

  function remove() {
    if (window.confirm(`Remove “${name}”? All nodes and links will stay in the graph.`)) {
      void save(Object.fromEntries(groups));
    }
  }

  return {
    value,
    edit,
    duplicate,
    selected,
    select,
    moves,
    ready,
    blocked,
    busy,
    apply,
    remove,
    error: stale ? refresh : failure,
  };
}

export function ContainerEditor(props: Props) {
  const { view, name, close } = props;
  const form = useContainer(props);
  const { selected, select, busy, duplicate, moves, error } = form;
  return (
    <Dialog
      open
      fullWidth
      maxWidth="xs"
      onClose={busy ? undefined : close}
      aria-labelledby="container-editor"
      slotProps={{
        paper: {
          sx: {
            m: 1.5,
            width: 'calc(100% - 24px)',
            maxHeight: 'calc(100dvh - 24px)',
          },
        },
      }}
    >
      <DialogTitle id="container-editor" sx={{ px: 2, py: 1.5, fontSize: 16, fontWeight: 600 }}>
        {name ? 'Edit container' : 'New container'}
      </DialogTitle>
      <DialogContent dividers aria-busy={busy} sx={{ px: 2, overflowWrap: 'anywhere' }}>
        <Stack spacing={2} inert={busy}>
          <TextField
            autoFocus
            required
            label="Container name"
            value={form.value}
            error={duplicate}
            helperText={duplicate ? 'A container with this name already exists.' : undefined}
            onChange={(event) => {
              form.edit(event.target.value);
            }}
          />
          <Entities {...{ view, name, selected, select }} />
          {!!moves.length && (
            <Alert severity="warning">
              {moves.map((message) => (
                <p key={message}>{message}</p>
              ))}
            </Alert>
          )}
          {error && <Alert severity="error">{error}</Alert>}
        </Stack>
      </DialogContent>
      <DialogActions disableSpacing sx={{ flexWrap: 'wrap', gap: 1, px: 2 }}>
        {name && (
          <Button color="error" disabled={form.blocked} onClick={form.remove} sx={{ mr: 'auto' }}>
            Remove container
          </Button>
        )}
        <Stack direction="row" spacing={1}>
          <Button disabled={busy} onClick={close}>
            Cancel
          </Button>
          <Button variant="contained" loading={busy} disabled={!form.ready} onClick={form.apply}>
            {name ? 'Save container' : 'Create container'}
          </Button>
        </Stack>
      </DialogActions>
    </Dialog>
  );
}
