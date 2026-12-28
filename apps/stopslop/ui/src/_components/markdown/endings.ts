import { invertedEffects } from '@codemirror/commands';
import { type EditorState, StateEffect, StateField, type Transaction } from '@codemirror/state';

// CodeMirror represents every line break as one position, even for CRLF.
type Endings = { preferred: string; breaks?: string[] };
const restore = StateEffect.define<Endings>();

function update(before: Endings, transaction: Transaction) {
  // Grouped undo applies the earliest snapshot last.
  const saved = transaction.effects.findLast((effect) => effect.is(restore));
  if (saved?.is(restore)) return saved.value;
  const { breaks: original, preferred } = before;
  if (!transaction.docChanged || !original) return before;
  const { doc } = transaction.startState;
  const breaks: string[] = [];
  let cursor = 0;
  transaction.changes.iterChanges((from, to, _a, _b, inserted) => {
    const first = doc.lineAt(from).number - 1;
    const last = doc.lineAt(to).number - 1;
    if (first === last && inserted.lines === 1) return;
    while (cursor < first) breaks.push(original[cursor++] ?? preferred);
    for (let i = 1; i < inserted.lines; i++) breaks.push(preferred);
    cursor = last;
  });
  if (cursor === 0 && breaks.length === 0) return before;
  return { preferred, breaks: breaks.concat(original.slice(cursor)) };
}

const endings = StateField.define<Endings>({
  create: () => ({ preferred: '\n' }),
  update,
  provide: (field) =>
    invertedEffects.of((tr) =>
      tr.docChanged && tr.startState.field(field).breaks
        ? [restore.of(tr.startState.field(field))]
        : [],
    ),
});

export function lineEndings(source: string) {
  const breaks = source.match(/\r\n?|\n/g) ?? [];
  const preferred = breaks[0] ?? '\n';
  const initial = breaks.every((b) => b === preferred) ? { preferred } : { preferred, breaks };
  return endings.init(() => initial);
}

export function markdownSource(state: EditorState) {
  const { preferred, breaks } = state.field(endings);
  if (!breaks) return state.doc.sliceString(0, state.doc.length, preferred);
  let index = 0;
  return state.doc.toString().replace(/\n/g, () => breaks[index++] ?? preferred);
}
