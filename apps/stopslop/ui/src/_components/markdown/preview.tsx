import { type ComponentProps, memo } from 'react';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';

import * as S from './styles';

function Table({ children }: ComponentProps<'table'>) {
  return (
    <S.TableScroll>
      <table>{children}</table>
    </S.TableScroll>
  );
}

export default memo(function Preview({ value }: { value: string }) {
  return (
    <S.Render>
      <ReactMarkdown
        skipHtml
        remarkPlugins={[remarkGfm]}
        components={{
          table: Table,
          img: ({ alt }: ComponentProps<'img'>) => (
            <span data-image="">[Image{alt ? ' · ' + alt : ''}]</span>
          ),
          a: ({ href, children }: ComponentProps<'a'>) =>
            href ? (
              <a href={href} target="_blank" rel="noopener noreferrer">
                {children}
              </a>
            ) : (
              <span>{children}</span>
            ),
        }}
      >
        {value}
      </ReactMarkdown>
    </S.Render>
  );
});
