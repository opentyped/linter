import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { Compartment, EditorState } from '@codemirror/state';
import { EditorView, keymap } from '@codemirror/view';
import {
  type Ref,
  type RefObject,
  useDeferredValue,
  useEffectEvent,
  useId,
  useImperativeHandle,
  useLayoutEffect,
  useRef,
  useState,
} from 'react';

import { controls } from './commands';
import { lineEndings, markdownSource } from './endings';
import { language } from './language';
import Preview from './preview';
import * as S from './styles';
import { trimWhitespace } from './whitespace';

type Section = {
  value: string;
  onChange: (value: string) => void;
  label: string;
  template?: string;
};

export type MarkdownProps = (Section | { label: string; sections: readonly Section[] }) & {
  readOnly?: boolean;
  hideBar?: boolean;
  reset?: number;
};

const modes = ['Write', 'Split', 'Preview'] as const;
type Mode = (typeof modes)[number];

function useSource({ value, label, onChange }: Section, readOnly: boolean, reset: number) {
  const host = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView | null>(null);
  const notify = useEffectEvent(onChange);
  const lastReset = useRef(reset);
  const sync = useRef<((text: string, locked: boolean, replace: boolean) => void) | null>(null);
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
    sync.current = (text, locked, replace) => {
      if (replace || markdownSource(editor.state) !== text) {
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
    sync.current?.(value, readOnly, lastReset.current !== reset);
    lastReset.current = reset;
  }, [value, label, readOnly, reset]);
  return { host, view };
}

type ToolbarProps = {
  label: string;
  mode: Mode;
  select: (mode: Mode) => void;
  readOnly: boolean;
  view: RefObject<EditorView | null>;
};

function Toolbar({ label, mode, select, readOnly, view }: ToolbarProps) {
  const id = useId();
  return (
    <S.Bar>
      <span id={id}>{label}</span>
      {!readOnly && mode !== 'Preview' && (
        <div role="group" aria-label="Markdown formatting" aria-describedby={id}>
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
        {modes.map((option) => (
          <button
            key={option}
            type="button"
            aria-pressed={option === mode}
            onClick={() => {
              select(option);
            }}
          >
            {option === 'Write' && readOnly ? 'Source' : option}
          </button>
        ))}
      </div>
    </S.Bar>
  );
}

type PanesProps = {
  section: Section;
  mode: Mode;
  compact: boolean;
  readOnly: boolean;
  reset: number;
  ref?: Ref<EditorView | null>;
  onFocus: () => void;
};

function Panes({ section, mode, compact, readOnly, reset, ref, onFocus }: PanesProps) {
  const { label, value, template } = section;
  const { host, view } = useSource(section, readOnly, reset);
  useImperativeHandle<EditorView | null, EditorView | null>(ref, () => view.current, [view]);
  const preview = useDeferredValue(value);
  useLayoutEffect(() => {
    if (mode !== 'Preview') view.current?.requestMeasure();
  }, [mode, view]);
  return (
    <S.Panes data-view={mode}>
      <div hidden={mode === 'Preview'}>
        <S.Caption>
          {compact ? label : 'Markdown'}
          {template && !readOnly && !trimWhitespace(value) && (
            <button
              type="button"
              aria-label={'Insert template for ' + label}
              onClick={() => {
                const editor = view.current;
                if (!editor) return;
                editor.dispatch({
                  changes: { from: 0, to: editor.state.doc.length, insert: template },
                  selection: { anchor: template.split('\n')[0]?.length ?? 0 },
                });
                editor.focus();
              }}
            >
              Insert template
            </button>
          )}
        </S.Caption>
        <S.Source ref={host} onFocus={onFocus} />
      </div>
      <div hidden={mode === 'Write'}>
        <S.Caption>{compact && mode === 'Preview' ? label : 'Preview'}</S.Caption>
        <S.Preview role="region" aria-label={label + ' preview'} tabIndex={0}>
          <Preview value={preview} />
        </S.Preview>
      </div>
    </S.Panes>
  );
}

export default function Editor(props: MarkdownProps) {
  const { readOnly = false, reset = 0 } = props;
  const compact = 'sections' in props;
  const sections = compact ? props.sections : [props];
  const [mode, select] = useState<Mode>('Split');
  const [active, activate] = useState(0);
  const view = useRef<EditorView | null>(null);
  const label = mode === 'Preview' ? props.label : (sections[active]?.label ?? props.label);
  return (
    <S.Editor data-compact={compact} role="group" aria-label={props.label}>
      {!props.hideBar && <Toolbar {...{ label, mode, select, readOnly, view }} />}
      {sections.map((section, index) => (
        <Panes
          key={section.label}
          {...{ section, mode, compact, readOnly, reset }}
          ref={index === active ? view : undefined}
          onFocus={() => {
            activate(index);
          }}
        />
      ))}
    </S.Editor>
  );
}
