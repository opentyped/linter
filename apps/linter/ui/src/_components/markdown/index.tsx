import { lazy, Suspense } from "react";

import type { MarkdownProps } from "./editor";

const Editor = lazy(() => import("./editor"));

export function Markdown(props: MarkdownProps) {
  return (
    <Suspense fallback={<div role="status">Loading {props.label}…</div>}>
      <Editor {...props} />
    </Suspense>
  );
}

const Preview = lazy(() => import("./preview"));

export function MarkdownPreview({ value }: { value: string }) {
  return (
    <Suspense fallback={<div role="status">Loading preview…</div>}>
      <Preview value={value} />
    </Suspense>
  );
}
