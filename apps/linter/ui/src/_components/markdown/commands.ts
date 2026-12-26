import { redo, undo } from "@codemirror/commands";
import type { Command } from "@codemirror/view";
import FormatBold from "@mui/icons-material/FormatBold";
import FormatItalic from "@mui/icons-material/FormatItalic";
import Title from "@mui/icons-material/Title";
import FormatListBulleted from "@mui/icons-material/FormatListBulleted";
import Checklist from "@mui/icons-material/Checklist";
import Code from "@mui/icons-material/Code";
import Link from "@mui/icons-material/Link";
import Undo from "@mui/icons-material/Undo";
import Redo from "@mui/icons-material/Redo";

function wrap(left: string, right = left): Command {
  return (view) => {
    if (view.state.readOnly) return false;
    const { from, to } = view.state.selection.main;
    const text = view.state.sliceDoc(from, to);
    const anchor = from + left.length;
    view.dispatch({
      changes: { from, to, insert: left + text + right },
      selection: { anchor, head: anchor + text.length },
      scrollIntoView: true,
      userEvent: "input.format",
    });
    return true;
  };
}

function prefix(marker: string): Command {
  return (view) => {
    if (view.state.readOnly) return false;
    const { doc, selection } = view.state;
    const { from, to } = selection.main;
    const first = doc.lineAt(from);
    const last = doc.lineAt(Math.max(from, to - 1));
    const lines = doc.sliceString(first.from, last.to).split("\n");
    const remove = lines.every((line) => line.startsWith(marker));
    view.dispatch({
      changes: lines.map((_, i) => {
        const start = doc.line(first.number + i).from;
        return remove
          ? { from: start, to: start + marker.length }
          : { from: start, insert: marker };
      }),
      scrollIntoView: true,
      userEvent: "input.format",
    });
    return true;
  };
}

export const controls: { label: string; Icon: typeof Title; run: Command; key?: string }[] = [
  { label: "Heading", Icon: Title, run: prefix("## ") },
  { label: "Bold", Icon: FormatBold, run: wrap("**"), key: "Mod-b" },
  { label: "Italic", Icon: FormatItalic, run: wrap("*"), key: "Mod-i" },
  { label: "Inline code", Icon: Code, run: wrap("`") },
  { label: "Link", Icon: Link, run: wrap("[", "](https://)") },
  { label: "Bullet list", Icon: FormatListBulleted, run: prefix("- ") },
  { label: "Task list", Icon: Checklist, run: prefix("- [ ] ") },
  { label: "Undo", Icon: Undo, run: undo },
  { label: "Redo", Icon: Redo, run: redo },
];
