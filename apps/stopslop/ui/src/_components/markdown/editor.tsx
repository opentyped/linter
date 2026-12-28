import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { Compartment, EditorState } from '@codemirror/state';
import { EditorView, keymap } from '@codemirror/view';
import { useDeferredValue, useEffectEvent, useLayoutEffect, useRef, useState } from 'react';

import { controls } from './commands';
import { lineEndings, markdownSource } from './endings';
import { language } from './language';
import Preview from './preview';
import * as S from './styles';

export type MarkdownProps = {
  value: string;
  onChange: (value: string) => void;
  label: string;
  readOnly?: boolean;
  hideBar?: boolean;
};

function useSource({ value, label, readOnly = false, onChange }: MarkdownProps) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const notify = useEffectEvent(onChange);
  const sync = useRef<((text: string, locked: boolean) => void) | null>(null);
  useLayoutEffect(() => {
    if (!host.current) return;
    const access = new Compartment();
    const permissions = (locked: boolean) => [
      EditorView.contentAttributes.of({
        'aria-label': label,
        'aria-readonly': String(locked),
        tabindex: '0',
      }),
      EditorState.readOnly.of(locked),
      EditorView.editable.of(!locked),
    ];
    const extensions = (locked: boolean, source = '') => [
      lineEndings(source),
      language,
      EditorView.lineWrapping,
      access.of(permissions(locked)),
      history(),
      keymap.of([...controls.filter((c) => c.key), ...defaultKeymap, ...historyKeymap]),
      EditorView.updateListener.of((update) => {
        if (update.docChanged) notify(markdownSource(update.state));
      }),
    ];
    const editor = new EditorView({
      parent: host.current,
      extensions: extensions(false),
    });
    view.current = editor;
    sync.current = (text, locked) => {
      if (markdownSource(editor.state) !== text) {
        // External replacements (including Reset) start a clean undo history.
        editor.setState(EditorState.create({ doc: text, extensions: extensions(locked, text) }));
      } else if (editor.state.readOnly !== locked) {
        editor.dispatch({ effects: access.reconfigure(permissions(locked)) });
      }
    };
    return () => {
      sync.current = null;
      view.current = null;
      editor.destroy();
    };
  }, [label]);

  useLayoutEffect(() => {
    sync.current?.(value, readOnly);
  }, [value, label, readOnly]);
  return { host, view };
}

export default function Editor(props: MarkdownProps) {
  const { host, view } = useSource(props);
  const [mode, select] = useState<'Write' | 'Split' | 'Preview'>('Split');
  const preview = useDeferredValue(props.value);
  useLayoutEffect(() => {
    if (mode !== 'Preview') view.current?.requestMeasure();
  }, [mode, view]);
  return (
    <S.Editor>
      {!props.hideBar && (
        <S.Bar>
          <span>{props.label}</span>
          {!props.readOnly && mode !== 'Preview' && (
            <div role="group" aria-label="Markdown formatting">
              {controls.map(({ label, Icon, run }) => (
                <button
                  key={label}
                  type="button"
                  title={label}
                  aria-label={label}
                  onMouseDown={(event) => {
                    event.preventDefault();
                  }}
                  onClick={() => {
                    const editor = view.current;
                    if (editor) {
                      run(editor);
                      editor.focus();
                    }
                  }}
                >
                  <Icon fontSize="inherit" />
                </button>
              ))}
            </div>
          )}
          <div className="modes" role="group" aria-label="Markdown view">
            {(['Write', 'Split', 'Preview'] as const).map((option) => (
              <button
                key={option}
                type="button"
                aria-pressed={option === mode}
                onClick={() => {
                  select(option);
                }}
              >
                {option === 'Write' && props.readOnly ? 'Source' : option}
              </button>
            ))}
          </div>
        </S.Bar>
      )}
      <S.Panes data-view={mode}>
        <div>
          <S.Caption>Markdown</S.Caption>
          <S.Source ref={host} />
        </div>
        <div>
          <S.Caption>Preview</S.Caption>
          <S.Preview role="region" aria-label={props.label + ' preview'} tabIndex={0}>
            <Preview value={preview} />
          </S.Preview>
        </div>
      </S.Panes>
    </S.Editor>
  );
}
