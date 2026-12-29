import Chevron from '@mui/icons-material/ChevronRight';
import SymbolIcon from '@mui/icons-material/Code';
import Folder from '@mui/icons-material/FolderOutlined';
import File from '@mui/icons-material/InsertDriveFileOutlined';
import Numbers from '@mui/icons-material/Numbers';
import Search from '@mui/icons-material/Search';
import { Button, ButtonBase, DialogActions, DialogTitle, TextField } from '@mui/material';
import { Fragment, type KeyboardEvent, useId, useRef, useState } from 'react';

import { progress } from '../loading';
import { Status } from '../status';
import {
  type Choice,
  type Entry,
  type Options,
  type Place,
  startingFolder,
  useListing,
} from './listing';
import { lineNumber, rootLabel } from './model';
import * as S from './styles';

type Actions = { go: (place: Place) => void; choose: (entry: Choice) => void };
type Props = Options & Pick<Actions, 'choose'> & { value: string; close: () => void };

function Breadcrumbs({ path, go }: Pick<Place, 'path'> & Pick<Actions, 'go'>) {
  const parts = path === '.' ? [] : path.split('/');
  return (
    <nav
      aria-label="Repository path"
      ref={(node) => {
        if (node) node.scrollLeft = node.scrollWidth;
      }}
    >
      {[rootLabel, ...parts].map((label, index) => {
        const target = parts.slice(0, index).join('/') || '.';
        return (
          <Fragment key={target}>
            {index > 0 && <Chevron fontSize="inherit" />}
            <Button
              title={target}
              disabled={target === path}
              onClick={() => {
                go({ path: target });
              }}
            >
              <span>{label}</span>
            </Button>
          </Fragment>
        );
      })}
    </nav>
  );
}

type RowProps = Actions & { entry: Entry; options: Options; searching: boolean };

const icons = { directory: Folder, file: File, symbol: SymbolIcon };

function rowName({ path, label, kind }: Entry, searching: boolean) {
  if (path === '.') return rootLabel;
  return kind === 'symbol' || searching ? label : path.split('/').at(-1);
}

function Row({ entry, options, go, choose, searching }: RowProps) {
  const { kind, path, line } = entry;
  const descend = kind === 'directory' && !searching;
  const reason = descend ? undefined : options.validate?.(path);
  const Icon = icons[kind];
  return (
    <li data-kind={kind}>
      <ButtonBase
        title={reason ?? path}
        disabled={!!reason}
        onClick={() => {
          if (descend) go({ path });
          else choose(entry);
        }}
      >
        <Icon />
        <span>{rowName(entry, searching)}</span>
        {line && <small>Line {line}</small>}
        {reason && <small>{reason}</small>}
        {descend && <Chevron />}
      </ButtonBase>
      {options.symbols && kind === 'file' && !reason && (
        <Button
          startIcon={<SymbolIcon />}
          aria-label={'Choose line or symbol in ' + path}
          onClick={() => {
            go({ path, file: true });
          }}
        >
          Line or symbol
        </Button>
      )}
    </li>
  );
}

type ResultsProps = Actions & {
  options: Options;
  listing: ReturnType<typeof useListing>;
  place: Place;
  term: string;
};

function Line({
  path,
  line,
  choose,
}: { path: string; line: number | string } & Pick<Actions, 'choose'>) {
  if (typeof line === 'string') return <p role="status">{line}</p>;
  return (
    <ul>
      <li>
        <ButtonBase
          onClick={() => {
            choose({ path, line, target: path + ':' + String(line) });
          }}
        >
          <Numbers />
          <span>Use line {line}</span>
        </ButtonBase>
      </li>
    </ul>
  );
}

function Results({ options, listing, place, term, ...actions }: ResultsProps) {
  const { rows, error, retry, notice } = listing;
  const line = place.file && lineNumber(term.trim());
  if (line) return <Line path={place.path} line={line} choose={actions.choose} />;
  if (!rows)
    return (
      <Status
        error={error}
        retry={retry}
        label={place.file ? 'Loading symbols…' : progress.files}
      />
    );
  const filtering = !!term.trim();
  return (
    <>
      {notice && <p role="status">{notice}</p>}
      {!rows.length && <p role="status">{emptyMessage(place, options, filtering)}</p>}
      <ul>
        {rows.map((entry) => (
          <Row
            key={entry.target}
            {...actions}
            {...{ entry, options }}
            searching={!!options.folders && filtering}
          />
        ))}
      </ul>
    </>
  );
}

function emptyMessage(place: Place, options: Options, filtering: boolean) {
  if (filtering) return 'No matches.';
  if (place.file) return 'No symbols found.';
  return options.kind === 'directory' ? 'No subdirectories.' : 'No entries in this directory.';
}

function Current({
  place,
  options,
  choose,
}: { place: Place; options: Options } & Pick<Actions, 'choose'>) {
  const { path, file } = place;
  if (!file && options.kind === 'file') return null;
  const reason = options.validate?.(path);
  return (
    <Button
      variant="contained"
      disabled={!!reason}
      title={reason ?? path}
      onClick={() => {
        choose({ path, target: path });
      }}
    >
      {reason ?? (file ? 'Use file' : path === '.' ? 'Use root' : 'Use this directory')}
    </Button>
  );
}

type Pages = { offsets: number[]; next?: number; move: (offsets: number[]) => void };

function Pager({ offsets, next, move }: Pages) {
  const offset = offsets.at(-1) ?? 0;
  if (!offset && !next) return null;
  return (
    <S.Pager>
      {offsets.length > 1 && (
        <Button
          onClick={() => {
            move([]);
          }}
        >
          First
        </Button>
      )}
      <Button
        disabled={!offset}
        onClick={() => {
          move(offsets.slice(0, -1));
        }}
      >
        Previous
      </Button>
      Page {offsets.length + 1}
      <Button
        disabled={!next || next <= offset}
        onClick={() => {
          if (next) move([...offsets, next]);
        }}
      >
        Next
      </Button>
    </S.Pager>
  );
}

function navigate(event: KeyboardEvent, input: HTMLInputElement | null) {
  if (event.nativeEvent.isComposing || event.altKey || event.metaKey || event.ctrlKey) return;
  const { key, target, currentTarget } = event;
  if (!['ArrowDown', 'ArrowUp', 'Enter'].includes(key)) return;
  const buttons = [
    ...currentTarget.querySelectorAll<HTMLButtonElement>('li > button:first-child:not([disabled])'),
  ];
  if (key === 'Enter') {
    if (target === input && buttons.length === 1) {
      event.preventDefault();
      buttons[0]?.click();
    }
    return;
  }
  arrow(event, input, buttons);
}

function arrow(event: KeyboardEvent, input: HTMLInputElement | null, buttons: HTMLButtonElement[]) {
  const index = buttons.findIndex((button) => button === event.target);
  if (event.target !== input && index < 0) return;
  event.preventDefault();
  const next = index + (event.key === 'ArrowDown' ? 1 : -1);
  (next < 0 ? input : buttons[next])?.focus();
}

export function Browser({ value, close, choose, ...options }: Props) {
  const [place, setPlace] = useState<Place>(() => ({
    path: startingFolder(value, options.folders),
  }));
  const [offsets, setOffsets] = useState<number[]>([]);
  const [term, filter] = useState('');
  const offset = offsets.at(-1) ?? 0;
  const listing = useListing(place, options, { term, offset });
  const input = useRef<HTMLInputElement>(null);
  const title = useId();
  const kind = options.kind === 'either' ? 'path' : options.kind;
  const paged = offset > 0 || !!listing.next;

  function move(pages: number[]) {
    setOffsets(pages);
    input.current?.focus();
  }

  function go(destination: Place) {
    setPlace(destination);
    filter('');
    move([]);
  }

  return (
    <S.Picker
      open
      onClose={close}
      aria-labelledby={title}
      onKeyDown={(event) => {
        navigate(event, input.current);
      }}
    >
      <DialogTitle id={title}>
        {place.file ? 'Choose a line or symbol' : 'Choose a ' + kind}
      </DialogTitle>
      <S.Header>
        <TextField
          type="search"
          fullWidth
          autoFocus
          inputRef={input}
          label={
            options.folders
              ? 'Search directories'
              : place.file
                ? 'Filter symbols or enter a line number'
                : paged
                  ? 'Filter this page'
                  : 'Filter this directory'
          }
          slotProps={{ input: { startAdornment: <Search fontSize="small" color="action" /> } }}
          value={term}
          onChange={(event) => {
            filter(event.target.value);
            if (options.folders) setOffsets([]);
          }}
        />
        <Breadcrumbs path={place.path} go={go} />
      </S.Header>
      <S.Contents key={place.path + ':' + String(offset)}>
        <Results {...{ options, place, term, listing, go, choose }} />
      </S.Contents>
      <DialogActions disableSpacing>
        <Pager offsets={offsets} move={move} next={listing.next} />
        <Button onClick={close}>Cancel</Button>
        <Current {...{ place, options, choose }} />
      </DialogActions>
    </S.Picker>
  );
}
