import { createContext } from 'react';

import { type Page, type Query, read } from '@/api/code';
import { rawTool } from '@/api/http';

export const Checkout = createContext<string | undefined>(undefined);

// /api/selections and annotation links always address the original project.
export async function readPage(
  assignment: string | undefined,
  query: Query,
  previous?: Page,
): Promise<Page> {
  if (!assignment) return read(query, previous);
  const { mode, ...args } = query;
  const result = JSON.parse(await rawTool(mode, { ...args, assignment })) as Page['result'];
  return { query, result };
}
