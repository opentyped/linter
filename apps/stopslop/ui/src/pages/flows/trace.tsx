import styled from '@emotion/styled';
import Previous from '@mui/icons-material/ChevronLeftRounded';
import Next from '@mui/icons-material/ChevronRightRounded';
import Close from '@mui/icons-material/CloseRounded';
import End from '@mui/icons-material/FlagOutlined';
import IconButton from '@mui/material/IconButton';
import { useLayoutEffect, useRef } from 'react';
import { Link, useNavigate } from 'react-router';

import type { KnowledgeView, Schema } from '@/api/http';
import { flowPath } from '@/api/routes';

type Props = {
  name: string;
  view: KnowledgeView;
  trace: Schema['FlowTrace'];
  visit: number;
  clear: () => void;
};

function Visits({ name, trace, visit, view }: Props) {
  const selected = useRef<HTMLAnchorElement>(null);
  useLayoutEffect(() => {
    const item = selected.current;
    const strip = item?.parentElement;
    if (item && strip)
      strip.scrollLeft = item.offsetLeft + (item.offsetWidth - strip.clientWidth) / 2;
  }, [visit, trace]);
  return (
    <nav aria-label="Visits in order">
      {trace.frames.map(({ step, decision }, index) => (
        <Link
          key={index}
          ref={index === visit ? selected : undefined}
          to={flowPath(view, name, step)}
          replace={false}
          state={index}
          aria-current={index === visit ? 'step' : undefined}
          title={`Visit ${index + 1} · ${step}`}
        >
          <span>{index + 1}</span> <strong>{step}</strong>
          {decision != null && <small>{decision ? 'Yes' : 'No'}</small>}
        </Link>
      ))}
    </nav>
  );
}

export function Timeline(props: Props) {
  const { name, trace, visit, clear, view } = props;
  const { frames, outcome } = trace;
  const navigate = useNavigate();

  function seek(index: number) {
    const frame = frames[index];
    if (frame) void navigate(flowPath(view, name, frame.step), { state: index });
  }

  return (
    <Strip aria-label="Simulation trace">
      <header>
        <strong role="status">
          <End />
          {outcome}
        </strong>
        <div>
          <IconButton
            title="Previous visit"
            disabled={visit <= 0}
            onClick={() => {
              seek(visit - 1);
            }}
          >
            <Previous />
          </IconButton>
          <select
            aria-label="Jump to visit"
            value={visit}
            onChange={(e) => {
              seek(Number(e.target.value));
            }}
          >
            {visit < 0 && (
              <option value="-1" disabled>
                {frames.length} visits
              </option>
            )}
            {frames.map((frame, i) => (
              <option value={i} key={i}>
                {i === visit ? `Visit ${i + 1} of ${frames.length}` : `${i + 1} · ${frame.step}`}
              </option>
            ))}
          </select>
          <IconButton
            title="Next visit"
            disabled={visit === frames.length - 1}
            onClick={() => {
              seek(visit + 1);
            }}
          >
            <Next />
          </IconButton>
          <IconButton title="Clear trace" onClick={clear}>
            <Close />
          </IconButton>
        </div>
      </header>
      <Visits {...props} />
    </Strip>
  );
}

const Strip = styled.section`
  grid-area: trace;
  min-width: 0;
  background: var(--surface);
  border-top: 1px solid var(--line);
  padding: 8px 14px 10px;
  font-variant-numeric: tabular-nums;
  header,
  header strong,
  header div,
  nav,
  a {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  header {
    justify-content: space-between;
    flex-wrap: wrap;
    > strong {
      color: var(--traced);
      overflow-wrap: anywhere;
    }
    svg {
      font-size: 17px;
    }
    button {
      padding: 5px;
    }
  }
  select {
    background: var(--surface);
    border: 0;
    color: var(--ink);
    font-weight: 600;
    width: 111px;
    font-size: 12px;
    cursor: pointer;
  }
  nav {
    position: relative;
    overflow-x: auto;
    scrollbar-width: thin;
    gap: 7px;
    padding-block: 6px;
    overscroll-behavior-x: contain;
  }
  a {
    flex: none;
    text-decoration: none;
    font-size: 12px;
    background: var(--plane);
    border-radius: 6px;
    border: 1px solid var(--line);
    color: var(--ink);
    padding: 7px 10px;
    gap: 8px;
    span {
      color: var(--soft);
      font-variant-numeric: tabular-nums;
    }
    small {
      color: var(--split);
      font-weight: 600;
      font-size: 11px;
    }
    strong {
      font-weight: 600;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
      max-width: 150px;
    }
    &:hover {
      border-color: var(--accent);
    }
    &[aria-current] {
      color: var(--accent);
      border-color: var(--accent);
      background: var(--selected);
    }
  }
`;
