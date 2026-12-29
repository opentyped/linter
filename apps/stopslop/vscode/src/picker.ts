import * as vs from 'vscode';

import { noteText, titlePrefix, type Target } from './model';
import { setting } from './project';
import type { Anchor } from './target';

function highlight(editor: vs.TextEditor | undefined, target: Target) {
  if (!editor || target.scope !== 'lines') return;
  const type = vs.window.createTextEditorDecorationType({
    isWholeLine: true,
    backgroundColor: new vs.ThemeColor('editor.rangeHighlightBackground'),
  });
  editor.setDecorations(type, [new vs.Range(target.start_line - 1, 0, target.end_line - 1, 0)]);
  return type;
}

type Choice = vs.QuickPickItem & { message: string };

export function presets(uri: vs.Uri) {
  return setting<string[]>(uri, 'presets').filter((s) => typeof s === 'string' && s.trim());
}

// The first row is always the user's text once they type. Enter never substitutes a fuzzy match.
export async function compose(uri: vs.Uri, anchor: Anchor, draft?: string) {
  const suggestions: Choice[] = presets(uri).map((message) => ({ label: message, message }));
  const marker = highlight(anchor.editor, anchor.target);
  const picker = vs.window.createQuickPick<Choice>();
  picker.title = titlePrefix + anchor.title;
  picker.placeholder = 'Type your own note or pick a preset';
  picker.ignoreFocusOut = false;
  function choices(value: string) {
    const message = value.trim();
    const own: Choice = {
      label: '$(pencil) ' + message,
      description: 'Custom note',
      message,
      alwaysShow: true,
    };
    picker.items = message ? [own, ...suggestions] : suggestions;
    picker.activeItems = picker.items.slice(0, 1);
  }
  picker.onDidChangeValue(choices);
  picker.value = draft ?? '';
  choices(picker.value);
  try {
    return await new Promise<string | undefined>((resolve) => {
      picker.onDidAccept(() => {
        const choice = picker.selectedItems[0] ?? picker.activeItems[0];
        const text = choice?.message ?? picker.value;
        if (text.trim()) resolve(text);
      });
      picker.onDidHide(() => resolve(undefined));
      picker.show();
    });
  } finally {
    marker?.dispose();
    picker.dispose();
  }
}

export function messageError(text: string) {
  try {
    noteText(text);
  } catch (error) {
    return String(error);
  }
  return undefined;
}
