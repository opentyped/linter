import { lazy, Suspense } from 'react';

import { Loading } from '../loading';
import type { MarkdownProps } from './editor';

const Editor = lazy(() => import('./editor'));

export function Markdown(props: MarkdownProps) {
  return (
    <Suspense fallback={<Loading label="Loading editor…" />}>
      <Editor {...props} />
    </Suspense>
  );
}

const Preview = lazy(() => import('./preview'));

export function MarkdownPreview({ value }: { value: string }) {
  return (
    <Suspense fallback={<Loading label="Loading preview…" />}>
      <Preview value={value} />
    </Suspense>
  );
}
