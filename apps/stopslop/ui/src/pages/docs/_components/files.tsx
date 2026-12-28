import { useEffect, useState } from 'react';

import { Loading, progress } from '@/_components/loading';
import { code, type Group, read } from '@/api/code';
import { validPath } from '@/pages/docs/model';

import { Chips } from '../styles';

type Props = { files: string[]; changed: string[]; max: number; update: (files: string[]) => void };

export function Files({ files, changed, max, update }: Props) {
  const [browse, setBrowse] = useState(false);
  const [path, setPath] = useState('');
  const full = files.length >= max;

  function add(file: string) {
    if (full || !validPath(file) || files.includes(file)) return;
    update([...files, file]);
    setPath('');
    setBrowse(false);
  }

  return (
    <div className="docs-files">
      {!full && (
        <form
          className="docs-row"
          onSubmit={(event) => {
            event.preventDefault();
            add(path);
          }}
        >
          <input
            aria-label="File path"
            placeholder="Enter a file path"
            value={path}
            onChange={(event) => {
              setPath(event.target.value);
            }}
          />
          <button className="docs-btn" disabled={!validPath(path) || files.includes(path)}>
            Add
          </button>
          <button
            type="button"
            className="docs-btn"
            aria-expanded={browse}
            onClick={() => {
              setBrowse(!browse);
            }}
          >
            {browse ? 'Close' : 'Browse'}
          </button>
        </form>
      )}
      {path && !validPath(path) && (
        <small>Enter a relative file path without . or .. segments.</small>
      )}
      {files.includes(path) && <small>Already linked.</small>}
      {browse && !full && <Browser files={files} add={add} />}
      <Chips>
        {files.map((file) => (
          <button
            key={file}
            className="docs-btn"
            aria-label={`Remove ${file}`}
            title={`Remove ${file}`}
            onClick={() => {
              update(files.filter((item) => item !== file));
            }}
          >
            <span data-changed={changed.includes(file)}>{file}</span> ×
          </button>
        ))}
      </Chips>
    </div>
  );
}

type FolderPage = { files: Group[]; next?: number; notice?: string; error?: string };

function FolderStatus({ page, retry }: { page?: FolderPage; retry: () => void }) {
  if (!page) return <Loading label={progress.files} inline />;
  if (page.error)
    return (
      <div role="alert">
        {page.error}
        <button type="button" className="docs-btn" onClick={retry}>
          Retry
        </button>
      </div>
    );
  if (page.notice) return page.notice;
  return page.files.length ? null : <p>No files in this folder.</p>;
}

function Browser({ files, add }: { files: string[]; add: (path: string) => void }) {
  const { folder, offset, page, go, retry } = useFolder();
  return (
    <div className="docs-browser">
      <div className="docs-row">
        <button
          className="docs-btn"
          disabled={folder === '.' && !offset}
          onClick={() => {
            go(folder.split('/').slice(0, -1).join('/') || '.');
          }}
        >
          ↑ Up
        </button>
        <code>{folder}</code>
        {offset > 0 && (
          <button
            className="docs-btn"
            onClick={() => {
              go(folder);
            }}
          >
            First
          </button>
        )}
        {page?.next != null && (
          <button
            className="docs-btn"
            onClick={() => {
              go(folder, page.next);
            }}
          >
            Next
          </button>
        )}
      </div>
      <FolderStatus page={page} retry={retry} />
      {page?.files
        .flatMap((group) => group.items)
        .map((item) => {
          const directory = item.role === 'directory';
          const target = item.target.replace(/^\.\//, '').replace(/\/$/, '');
          return (
            <button
              className="docs-item"
              key={target}
              disabled={files.includes(target) || (!directory && !validPath(target))}
              onClick={() => {
                if (directory) go(target);
                else add(target);
              }}
            >
              {directory ? '▸ ' : '+ '}
              {item.label || target}
            </button>
          );
        })}
    </div>
  );
}

function useFolder() {
  const [folder, setFolder] = useState('.');
  const [offset, setOffset] = useState(0);
  const [page, setPage] = useState<FolderPage>();
  const [attempt, setAttempt] = useState(0);

  function retry() {
    setPage(undefined);
    setAttempt((n) => n + 1);
  }

  function go(target: string, start = 0) {
    setPage(undefined);
    setFolder(target);
    setOffset(start);
  }

  useEffect(() => {
    let live = true;
    void read({ mode: code.outline, targets: [folder], offset }).then(
      ({ result }) => {
        if (live) setPage(result);
      },
      (error: unknown) => {
        if (live) setPage({ files: [], error: String(error) });
      },
    );
    return () => {
      live = false;
    };
  }, [folder, offset, attempt]);
  return { folder, offset, page, go, retry };
}
