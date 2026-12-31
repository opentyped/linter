import Back from '@mui/icons-material/ArrowBack';
import Next from '@mui/icons-material/ChevronRight';
import Browse from '@mui/icons-material/FolderOpenOutlined';
import { Button, Popover } from '@mui/material';
import { type ReactNode, useMemo, useState } from 'react';
import { useNavigate } from 'react-router';

import { graphPath } from '@/api/routes';

import { type View } from '../model';
import { Domains } from './domains';
import type { Selection } from './inspector';
import { architecture, type Item, type Model } from './model';
import { Catalog } from './styles';
import { Trace } from './trace';

type Select = (id: string) => void;

function useAreas(model: Model, select: Select, center?: Item) {
  const [anchor, open] = useState<HTMLButtonElement>();
  const first = center?.area ?? model.areas.keys().next().value ?? '';
  const [group, choose] = useState(first);

  function inspect(name: string, button: HTMLButtonElement) {
    choose(name);
    open(button);
  }

  const items = model.areas.get(group) ?? [];
  const browser = (
    <>
      <Button
        size="small"
        startIcon={<Browse />}
        aria-expanded={!!anchor}
        onClick={(e) => {
          inspect(first, e.currentTarget);
        }}
      >
        Browse areas
      </Button>
      <Popover
        open={!!anchor}
        anchorEl={anchor}
        onClose={() => {
          open(undefined);
        }}
        anchorOrigin={{ vertical: 'top', horizontal: 'left' }}
        transformOrigin={{ vertical: 'bottom', horizontal: 'left' }}
      >
        <Catalog>
          <nav aria-label="Code areas">
            {[...model.areas].map(([name, members]) => (
              <button
                type="button"
                key={name}
                aria-pressed={name === group}
                onClick={() => {
                  choose(name);
                }}
              >
                {name}
                <small>{members.length}</small>
              </button>
            ))}
          </nav>
          <div key={group}>
            {[...Map.groupBy(items, (item) => item.type)].map(([type, list]) => (
              <section key={type}>
                <h4>{type}</h4>
                {list.map((item) => (
                  <button
                    type="button"
                    key={item.id}
                    title={item.description}
                    aria-current={item.id === center?.id || undefined}
                    onClick={() => {
                      open(undefined);
                      select(item.id);
                    }}
                  >
                    {item.name}
                    <Next />
                  </button>
                ))}
              </section>
            ))}
          </div>
        </Catalog>
      </Popover>
    </>
  );
  return { browser };
}

type Props = { view: View; controls: ReactNode; focus: string };

export function ArchitectureMap({ view, controls, focus }: Props) {
  const model = useMemo(() => architecture(view), [view]);
  const [trail, move] = useState<string[]>([]);
  const [selection, pick] = useState<Selection>();
  const navigate = useNavigate();
  const center = model.byId.get(focus) ?? model.byId.get(trail.at(-1) ?? '');

  function visit(next: string[], choice?: Selection) {
    if (focus) void navigate(graphPath(view));
    move(next);
    pick(choice);
  }

  function select(id: string) {
    const item = model.byId.get(id);
    if (!item || center?.id === id) return;
    if (item.type === 'Package') {
      visit([], { area: item.area, item: id });
      return;
    }
    const history = center && center.id !== trail.at(-1) ? [...trail, center.id] : trail;
    visit([...history, id]);
  }

  const { browser } = useAreas(model, select, center);
  if (!center || center.type === 'Package') {
    const choice = center ? { area: center.area, item: center.id } : selection;
    return (
      <Domains
        {...{ model, view, select, focus, choice }}
        inspect={(next) => {
          visit([], next);
        }}
        controls={
          <>
            {browser}
            {controls}
          </>
        }
      />
    );
  }
  return (
    <Trace
      key={center.id}
      {...{ view, focus, select, model, center }}
      controls={
        <>
          <Button
            size="small"
            startIcon={<Back />}
            onClick={() => {
              visit([]);
            }}
          >
            All domains
          </Button>
          {browser}
          {trail.length > 1 && (
            <Button
              size="small"
              startIcon={<Back />}
              onClick={() => {
                visit(trail.slice(0, -1));
              }}
            >
              {model.byId.get(trail.at(-2) ?? '')?.name}
            </Button>
          )}
          {controls}
        </>
      }
    />
  );
}
