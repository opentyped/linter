import { Chips } from "../styles";
import { useEffect, useState } from "react";
import { code, read, type Group } from "@/api/code";
import { validPath } from "@/pages/docs/model";

type Props = { files: string[]; changed: string[]; max: number; update: (files: string[]) => void };

export function Files({ files, changed, max, update }: Props) {
  const [browse, setBrowse] = useState(false);
  const [input, setInput] = useState("");
  const path = input.trim();
  const full = files.length >= max;
  function add(file: string) {
    if (full || !validPath(file) || files.includes(file)) return;
    update([...files, file]);
    setInput("");
    setBrowse(false);
  }
  return (
    <div className="docs-files">
      <form
        className="docs-row"
        onSubmit={(event) => {
          event.preventDefault();
          add(path);
        }}
      >
        <b>
          Files {files.length}/{max}
        </b>
        {!full && (
          <>
            <input
              aria-label="Repository path"
              placeholder="Repository path"
              value={input}
              onChange={(event) => {
                setInput(event.target.value);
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
              {browse ? "Close" : "Browse"}
            </button>
          </>
        )}
      </form>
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

function Browser({ files, add }: { files: string[]; add: (path: string) => void }) {
  const { folder, offset, page, go } = useFolder();
  return (
    <div className="docs-browser">
      <div className="docs-row">
        <button
          className="docs-btn"
          disabled={folder === "." && !offset}
          onClick={() => {
            go(folder.split("/").slice(0, -1).join("/") || ".");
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
      {!page && "Loading files…"}
      {page?.notice}
      {page?.files
        .flatMap((group) => group.items)
        .map((item) => {
          const directory = item.role === "directory";
          const target = item.target.replace(/^\.\//, "").replace(/\/$/, "");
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
              {directory ? "▸ " : "+ "}
              {item.label || target}
            </button>
          );
        })}
    </div>
  );
}

function useFolder() {
  const [folder, setFolder] = useState(".");
  const [offset, setOffset] = useState(0);
  const [page, setPage] = useState<{ files: Group[]; next?: number; notice?: string }>();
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
        if (live) setPage({ files: [], notice: String(error) });
      },
    );
    return () => {
      live = false;
    };
  }, [folder, offset]);
  return { folder, offset, page, go };
}
