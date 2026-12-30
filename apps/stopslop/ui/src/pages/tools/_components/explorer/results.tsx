import Check from '@mui/icons-material/Check';
import Copy from '@mui/icons-material/ContentCopy';
import Folder from '@mui/icons-material/FolderOutlined';
import File from '@mui/icons-material/InsertDriveFileOutlined';
import Button from '@mui/material/Button';
import { useContext, useState } from 'react';

import Source from '@/_components/source';
import { code, follow, type Go, type Group, type Item, type Page, sourceWindow } from '@/api/code';
import { annotateLink } from '@/api/routes';
import { toolLabel } from '@/api/tools';

import { Checkout } from './checkout';
import { Path } from './location';
import * as S from './styles';

// The three batch operations share Navigation.targets.maxItems in the public API.
export const targetLimit = 25;

type Navigation = { selected: string[]; toggle: (target: string) => void; go: Go };
type RowProps = Navigation & { item: Item; active?: boolean; folder?: string };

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

function checkbox(target: string, selected: string[]) {
  const checked = selected.includes(target);
  return { checked, disabled: !checked && selected.length >= targetLimit };
}

function Signature({ item, selected, toggle, go, active, folder }: RowProps) {
  const { target, label, role } = item;
  const directory = role === 'directory';
  const file = role === 'file';
  const action = directory ? 'Browse' : 'Read source for';
  const display =
    folder && (file || directory) && target.startsWith(folder + '/')
      ? target.slice(folder.length + 1)
      : label || target;
  return (
    <S.Signature data-active={active}>
      {!directory && (
        <input
          type="checkbox"
          aria-label={`Select ${target}`}
          {...checkbox(target, selected)}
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
        <span>{display}</span>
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
  return (
    <S.Path>
      <Path path={path} go={go} />
    </S.Path>
  );
}

type Panel = Navigation & { page: Page };

function List({ page, targets, ...nav }: Panel & { targets: string[] }) {
  const { files } = page.result;
  const query = page.query;
  const folder =
    query.mode === code.outline && query.targets.length === 1 ? query.targets[0] : undefined;
  const count = files.reduce((sum, f) => sum + f.items.length, 0);
  return (
    <S.List>
      <S.Heading>
        {query.mode === code.impact && 'Affected code · '}
        {query.mode === code.outline && query.kind === 'function' && 'Functions · '}
        {count} {count === 1 ? 'result' : 'results'}
        {count !== files.length && ` in ${files.length} ${files.length === 1 ? 'file' : 'files'}`}
      </S.Heading>
      {files.map((group, index) => (
        <div key={index}>
          {!redundant(group) && group.path !== folder && <FilePath path={group.path} go={nav.go} />}
          {group.items.map((item, i) => (
            <Signature
              key={i}
              item={item}
              active={targets.includes(item.target)}
              folder={folder}
              {...nav}
            />
          ))}
        </div>
      ))}
    </S.List>
  );
}

function Annotate({ path, item, start = item.line }: { path: string; item: Item; start?: number }) {
  if (useContext(Checkout) || !item.source || !start || !item.line) return null;
  const end = item.end_line ?? item.line + sourceWindow(item).count - 1;
  return <Button href={annotateLink(path, start, end, item.revision)}>Annotate</Button>;
}

function FileBlock({
  file,
  starts,
  showPath,
  ...nav
}: Navigation & { file: Group; showPath: boolean; starts: Page['starts'] }) {
  return (
    <div>
      {showPath && <FilePath path={file.path} go={nav.go} />}
      {file.items.map((item, i) => (
        <S.Item key={i}>
          {item.source === undefined && <Signature {...nav} item={item} />}
          {item.source !== undefined && (
            <S.Location>
              <span title={item.target}>
                {item.role === 'selected'
                  ? item.line
                    ? `Line ${item.line}`
                    : 'Source'
                  : item.role}
              </span>
              <CopyTarget target={item.target} />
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
                {toolLabel(code.impact)}
              </Button>
            </S.Location>
          )}
          {item.source !== undefined && !!item.annotations?.length && (
            <S.Annotations aria-label={`Annotations for ${item.target}`}>
              {item.annotations.map((note, index) => (
                <li key={index}>{note}</li>
              ))}
            </S.Annotations>
          )}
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
        <FileBlock
          key={i}
          {...nav}
          file={file}
          showPath={
            page.query.mode !== code.expand ||
            page.query.targets.length !== 1 ||
            page.query.targets[0]?.split(':')[0] !== file.path
          }
          starts={page.starts}
        />
      ))}
    </S.Reader>
  );
}

export function Results({ page, list, ...nav }: Panel & { list?: Page }) {
  const { notice, files } = page.result;
  const targets = page.query.mode === code.search ? [] : page.query.targets;

  const reader =
    page.query.mode === code.expand ||
    files.some((f) => f.items.some((item) => item.source !== undefined));
  return (
    <>
      {notice && <S.Message role="status">{notice}</S.Message>}
      {files.length === 0 ? (
        <S.Message>No results. Try another name or path.</S.Message>
      ) : (
        <S.Body data-split={reader && !!list}>
          {list && <List key={JSON.stringify(list.query)} {...nav} page={list} targets={targets} />}
          {reader && <Reader key={'reader:' + JSON.stringify(page.query)} {...nav} page={page} />}
        </S.Body>
      )}
    </>
  );
}
