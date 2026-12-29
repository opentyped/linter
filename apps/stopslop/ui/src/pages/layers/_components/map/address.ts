import { useMemo } from 'react';
import { useLocation, useNavigate } from 'react-router';

import type { Repo } from '@/api';
import { layerLink } from '@/api/routes';
import { useReplace, useRoute } from '@/route';

import { descend, type Parent, type View } from './units';

function view(repo: Repo, address: string, search: string): View {
  const mode = new URLSearchParams(search).get('by');
  if (mode === 'levels' || mode === 'cluster' || mode === 'package') return mode;
  if (!repo.byPath.has(address) && /^(clusters$|cluster \d+|around )/.test(address))
    return 'cluster';
  return address ? 'package' : 'levels';
}

export function useAddress(repo: Repo, address: string) {
  const { search } = useLocation();
  const { session } = useRoute();
  const push = useNavigate();
  const replace = useReplace();
  const by = view(repo, address, search);
  const requested = useMemo(() => new URLSearchParams(search).getAll('in'), [search]);
  const levels = useMemo(() => descend(repo, requested), [repo, requested]);

  function link(path: string, mode: View, parents: Parent[]) {
    const url = path ? layerLink(path).slice(1) : '/layers';
    const params = new URLSearchParams();
    if (view(repo, path, '') !== mode) params.set('by', mode);
    for (const { key } of parents) params.append('in', key);
    return params.size ? url + '?' + params.toString().replaceAll('%2F', '/') : url;
  }

  function navigate(to: string, mode = by, depth?: number) {
    replace(link(to, mode, levels.parents.slice(0, depth)));
  }

  // Following a reference into another view is a destination, like opening a child level.
  function follow(to: string, mode: View) {
    void push(link(to, mode, levels.parents), { state: session });
  }

  function previousView() {
    void push(-1);
  }

  function onOpen(path: Parent[]) {
    void push(link('', 'levels', path), { state: session });
  }

  return { by, navigate, follow, previousView, onOpen, ...levels };
}
