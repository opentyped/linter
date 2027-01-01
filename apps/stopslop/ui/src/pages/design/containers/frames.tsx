import styled from '@emotion/styled';
import Edit from '@mui/icons-material/EditOutlined';
import Folder from '@mui/icons-material/FolderOutlined';
import { memo } from 'react';

import { tally, type View } from '../model';
import type { Frame } from './layout';

type Props = {
  frames: Frame[];
  edit?: (name: string) => void;
  view: View;
  card?: string;
};

export const Frames = memo(function Frames({ frames, edit, view, card }: Props) {
  return frames.map(({ name, count, box }) => {
    const total = card
      ? tally(count, card.toLowerCase())
      : `${count} ${count === 1 ? 'entity' : 'entities'}`;
    const label = (
      <>
        <Folder />
        <strong>{name}</strong>
        <small>{total}</small>
      </>
    );
    return (
      <Boundary
        key={name}
        data-container={name}
        style={{
          left: box.x - box.width / 2,
          top: box.y - box.height / 2,
          width: box.width,
          height: box.height,
        }}
      >
        {edit && Object.hasOwn(view.graph.containers ?? {}, name) ? (
          <button
            type="button"
            aria-label={'Edit container ' + name}
            title={'Edit ' + name + ' · ' + total}
            onClick={() => {
              edit(name);
            }}
          >
            {label}
            <Edit className="pencil" />
          </button>
        ) : (
          <div title={name}>{label}</div>
        )}
      </Boundary>
    );
  });
});

const Boundary = styled.div`
  position: absolute;
  pointer-events: none;
  --label-size: clamp(1, calc(0.9 / var(--diagram-scale, 1)), 8);
  border: max(1.5px, calc(var(--label-size) * 1px)) solid var(--control-hover-border);
  border-radius: max(14px, calc(var(--label-size) * 8px));
  background: color-mix(in srgb, var(--surface) 68%, transparent);
  > :is(button, div) {
    position: absolute;
    bottom: 100%;
    left: 8px;
    transform-origin: bottom left;
    transform: translateY(6px) scale(var(--label-size));
    z-index: 1;
    max-width: calc((100% - 16px) / var(--label-size));
    min-width: 24px;
    overflow: hidden;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 3px 8px;
    background: var(--surface);
    color: var(--ink);
    box-shadow: var(--control-shadow);
    border: 1px solid var(--control-border);
    border-radius: 7px;
    font: inherit;
    white-space: nowrap;
    pointer-events: auto;
    svg {
      font-size: 17px;
    }
    strong {
      flex-shrink: 0;
      max-width: 100%;
      font-size: 15px;
      line-height: 20px;
      letter-spacing: -0.25px;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    small {
      color: var(--soft);
      font-size: 12px;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    .pencil {
      display: none;
      color: var(--soft);
      font-size: 14px;
    }
  }
  > button {
    cursor: pointer;
    &:is(:hover, :focus-visible) {
      border-color: var(--control-hover-border);
      .pencil {
        display: block;
      }
    }
  }
`;
