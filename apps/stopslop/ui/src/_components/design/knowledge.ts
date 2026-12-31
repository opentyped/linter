import { useCallback, useMemo, useState } from 'react';
import { useLocation } from 'react-router';

import { getKnowledge, type KnowledgeView } from '@/api/http';
import { graphAt, graphPath, ontologyPath } from '@/api/routes';
import { useResource } from '@/store/app';

import { designLinks } from './selection';

export type DesignPage = ReturnType<typeof useKnowledge> & { view: KnowledgeView; detail: string };

export function useKnowledge(page: string, detail: string, projectVersion: number) {
  const catalog = page === 'ontology';
  const enabled = catalog || page === 'graph';
  const { search } = useLocation();
  const { graph_name, version } = graphAt(catalog ? '' : search);
  const selection = catalog ? ontologyPath() : graphPath({ graph_name, version });
  // Only retain the previous diagram while reloading this graph and revision.
  const [request, load] = useState<{
    selection: string;
    depth?: number;
    previous?: KnowledgeView;
  }>();
  const { previous, depth: level } = request?.selection === selection ? request : {};
  const read = useCallback(
    (signal: AbortSignal) =>
      getKnowledge(signal, { depth: level, graph: graph_name || undefined, version, catalog }),
    [level, graph_name, version, catalog],
  );
  const [attempt, retry] = useState(0);
  const { data, error } = useResource(read, projectVersion + attempt, enabled);
  const view = data ?? (enabled ? previous : undefined);
  const links = useMemo(() => view && designLinks(view, page, detail), [view, page, detail]);

  function refresh(depth = level) {
    load({ selection, depth, previous: view });
    retry((n) => n + 1);
  }

  return {
    view,
    links,
    error,
    pending: !data && !error,
    depth: level,
    refresh,
    reload: () => {
      refresh();
    },
  };
}
