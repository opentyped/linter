import Check from '@mui/icons-material/Check';
import Copy from '@mui/icons-material/ContentCopy';
import Folder from '@mui/icons-material/FolderOutlined';
import File from '@mui/icons-material/InsertDriveFileOutlined';
import Button from '@mui/material/Button';
import { useState } from 'react';

import Source from '@/_components/source';
import { code, follow, type Go, type Group, type Item, type Page, sourceWindow } from '@/api/code';
import { annotateLink } from '@/api/routes';

import * as S from './styles';

type Navigation = { selected: string[]; toggle: (target: string) => void; go: Go };
type RowProps = Navigation & { item: Item; active?: boolean };

function CopyTarget({ target }: { target: string }) {
  const [state, set] = useState('Copy target');

  async function copy() {
    try {
      await navigator.clipboard.writeText(target);
      set('Copied');
    } catch {
      set('Select the target to copy it manually');
    }
  }

  return (
    <S.Copy
      title={state}
      aria-label={`${state} ${target}`}
      onClick={() => {
        void copy();
      }}
      onBlur={() => {
        set('Copy target');
      }}
    >
      {state === 'Copied' ? <Check /> : <Copy />}
    </S.Copy>
  );
}

function Signature({ item, selected, toggle, go, active }: RowProps) {
  const { target, label, role } = item;
  const directory = role === 'directory';
  const file = role === 'file';
  const action = directory ? 'Browse' : 'Expand';
  return (
    <S.Signature data-active={active}>
      {!directory && (
        <input
          type="checkbox"
          aria-label={`Select ${target}`}
          checked={selected.includes(target)}
          onChange={() => {
            toggle(target);
          }}
        />
      )}
      <S.Link
        title={`${action} ${target}`}
        onClick={() => {
          go(follow(item));
        }}
      >
        {directory && <Folder fontSize="small" />}
        {file && <File fontSize="small" />}
        <span>{label || target}</span>
      </S.Link>
      {file ? (
        <S.FileActions>
          <Button
            title={`Outline ${target}`}
            onClick={() => {
              go({ mode: code.outline, targets: [target] });
            }}
          >
            Outline
          </Button>
          <Button
            title={`Expand ${target}`}
            onClick={() => {
              go(follow(item));
            }}
          >
            Expand
          </Button>
        </S.FileActions>
      ) : (
        <S.Role data-role={role}>{directory ? 'Folder' : role}</S.Role>
      )}
      <CopyTarget target={target} />
    </S.Signature>
  );
}

function redundant(group: Group) {
  const [item] = group.items;
  return (
    group.items.length === 1 &&
    item?.target === group.path &&
    (item.role === 'file' || item.role === 'directory')
  );
}

function FilePath({ path, go }: { path: string; go: Go }) {
  const parts = path.split('/').filter(Boolean);
  return (
    <S.Path>
      {parts.map((part, i) => {
        const target = parts.slice(0, i + 1).join('/');
        return (
          <button
            key={i}
            title={`Outline ${target}`}
            onClick={() => {
              go({ mode: code.outline, targets: [target] });
            }}
          >
            {part}
          </button>
        );
      })}
    </S.Path>
  );
}

type Panel = Navigation & { page: Page };

function List({ page, targets, ...nav }: Panel & { targets: string[] }) {
  const { files } = page.result;
  const count = files.reduce((sum, f) => sum + f.items.length, 0);
  return (
    <S.List>
      <S.Heading>
        {files.length} {files.length === 1 ? 'path' : 'paths'} · {count}{' '}
        {count === 1 ? 'result' : 'results'}
      </S.Heading>
      {files.map((group, index) => (
        <div key={index}>
          {!redundant(group) && <FilePath path={group.path} go={nav.go} />}
          {group.items.map((item, i) => (
            <Signature key={i} item={item} active={targets.includes(item.target)} {...nav} />
          ))}
        </div>
      ))}
    </S.List>
  );
}

function Annotate({ path, item, start = item.line }: { path: string; item: Item; start?: number }) {
  if (!item.source || !start || !item.line) return null;
  const end = item.end_line ?? item.line + sourceWindow(item).count - 1;
  return <Button href={annotateLink(path, start, end, item.revision)}>Annotate</Button>;
}

function FileBlock({ file, starts, ...nav }: Navigation & { file: Group; starts: Page['starts'] }) {
  return (
    <div>
      <FilePath path={file.path} go={nav.go} />
      {file.items.map((item, i) => (
        <S.Item key={i}>
          <Signature {...nav} item={item} />
          <S.Location>
            <span>{item.target}</span>
            <Annotate path={file.path} item={item} start={starts?.get(item.target)?.line} />
            <Button
              onClick={() => {
                nav.go({ mode: code.outline, targets: [item.target] });
              }}
            >
              Outline
            </Button>
            <Button
              onClick={() => {
                nav.go({ mode: code.impact, targets: [item.target] });
              }}
            >
              Impact
            </Button>
          </S.Location>
          <Source item={item} />
        </S.Item>
      ))}
    </div>
  );
}

function Reader({ page, ...nav }: Panel) {
  const { files } = page.result;
  return (
    <S.Reader>
      {files.map((file, i) => (
        <FileBlock key={i} {...nav} file={file} starts={page.starts} />
      ))}
    </S.Reader>
  );
}

export function Results({ page, list, ...nav }: Panel & { list?: Page }) {
  const { notice, files } = page.result;
  const targets = page.query.mode === code.search ? [] : page.query.targets;
  const side = list ?? page;
  const reader =
    page.query.mode === code.expand ||
    files.some((f) => f.items.some((item) => item.source !== undefined));
  return (
    <>
      {notice && <S.Message role="status">{notice}</S.Message>}
      {files.length === 0 ? (
        <S.Message>No results. Try another name or path.</S.Message>
      ) : (
        <S.Body data-split={reader}>
          <List key={JSON.stringify(side.query)} {...nav} page={side} targets={targets} />
          {reader && <Reader key={'reader:' + JSON.stringify(page.query)} {...nav} page={page} />}
        </S.Body>
      )}
    </>
  );
}
