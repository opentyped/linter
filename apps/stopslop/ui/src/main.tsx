import { Global } from '@emotion/react';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { Root } from './root';
import { globals } from './theme';

const root = document.getElementById('root');
if (root) {
  createRoot(root).render(
    <StrictMode>
      <Global styles={globals} />
      <Root />
    </StrictMode>,
  );
}
