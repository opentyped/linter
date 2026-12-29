import Back from '@mui/icons-material/ArrowBack';
import Close from '@mui/icons-material/Close';
import Open from '@mui/icons-material/OpenInNew';
import IconButton from '@mui/material/IconButton';
import { useLayoutEffect, useRef } from 'react';

import type { Picked } from '../map/draw';
import type { Box } from '../map/tree';
import type { View } from '../map/units';

export type Actions = {
  onClose: () => void;
  onBack?: () => void;
  onSelect: (path: string, view?: View) => void;
};

type Props = Actions &
  Picked & {
    title: string;
    parent?: Box;
    searching: boolean;
  };

export function Head({ title, parent, file, box, searching, onClose, onBack, onSelect }: Props) {
  const ref = useRef<HTMLHeadingElement>(null);
  useLayoutEffect(() => {
    if (searching || document.activeElement?.getAttribute('type') === 'search') return;
    ref.current?.focus({ preventScroll: true });
  }, [searching, title]);
  return (
    <header>
      <div className="title">
        {onBack && (
          <IconButton title="Previous selection" onClick={onBack}>
            <Back fontSize="small" />
          </IconButton>
        )}
        <h2 tabIndex={-1} ref={ref}>
          {title}
        </h2>
        <IconButton title="Close details" onClick={onClose}>
          <Close fontSize="small" />
        </IconButton>
      </div>
      {(file ?? box) && <Meta {...{ file, box, parent, onSelect }} />}
    </header>
  );
}

function Meta({
  file,
  box,
  parent,
  onSelect,
}: Pick<Props, 'file' | 'box' | 'parent' | 'onSelect'>) {
  const layer = file?.layer ?? box?.layer;
  return (
    <div className="meta">
      <Counts file={file} box={box} />
      {layer && layer !== 'no layer' && <LayerLink layer={layer} />}
      {parent && (
        <button
          type="button"
          onClick={() => {
            onSelect(parent.key);
          }}
        >
          In {parent.name}
        </button>
      )}
    </div>
  );
}

export function LayerLink({ layer }: { layer: string }) {
  return (
    <a
      href={'#/rules/layers/' + encodeURIComponent(layer.split(' / ').join('/'))}
      title="View layer in Rules"
    >
      {layer} <Open />
    </a>
  );
}

function Counts({ file, box }: Picked) {
  const lines = file?.lines ?? box?.files.reduce((sum, f) => sum + f.lines, 0);
  return (
    <>
      {file?.test && <span>Test file</span>}
      {box && (
        <span>
          {box.files.length.toLocaleString()} {box.files.length === 1 ? 'file' : 'files'}
        </span>
      )}
      <span>
        {lines?.toLocaleString()} {lines === 1 ? 'line' : 'lines'}
      </span>
    </>
  );
}
