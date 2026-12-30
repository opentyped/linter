import { useCallback, useContext, useState } from 'react';
import { useLocation } from 'react-router';

import { getKnowledge, type KnowledgeView } from '@/api/http';
import { graphAt } from '@/api/routes';
import { ProjectVersion, useResource } from '@/store/app';

export function useKnowledge() {
  const { graph_name, version } = graphAt(useLocation().search);
  const [request, load] = useState<{ depth?: number; previous?: KnowledgeView }>({});
  const { previous, depth } = request;
  // Retain the diagram during a depth change, never across graphs or revisions.
  const same = previous?.graph_name === graph_name && (previous.version ?? undefined) === version;
  const level = same ? depth : undefined;
  const read = useCallback(
    (signal: AbortSignal) => getKnowledge(signal, level, graph_name, version),
    [level, graph_name, version],
  );
  const [attempt, retry] = useState(0);
  const { data, error } = useResource(read, useContext(ProjectVersion) + attempt);
  const view = data ?? (same ? previous : undefined);

  function refresh(depth = level) {
    load({ depth, previous: view });
    retry((n) => n + 1);
  }

  return {
    view,
    error,
    pending: !data && !error,
    depth: level,
    refresh,
    reload: () => {
      refresh();
    },
  };
}
