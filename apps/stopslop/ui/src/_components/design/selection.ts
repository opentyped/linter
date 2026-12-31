import type { KnowledgeView } from '@/api/http';
import { graphPath, ontologyPath } from '@/api/routes';

export function ontologySelection(view: KnowledgeView, detail: string) {
  const keys = Object.keys(view.ontologies).sort();
  const name = detail || (keys[0] ?? '');
  const definition = Object.hasOwn(view.ontologies, name) ? view.ontologies[name] : undefined;
  return { keys, name, definition };
}

export function designLinks(view: KnowledgeView, page: string, detail: string) {
  if (page === 'graph')
    return { '/ontology': ontologyPath(view.graph.ontology), '/graph': graphPath(view) };
  const { name } = ontologySelection(view, detail);
  const matching = view.graphs.filter((g) => g.ontology === name);
  const graph_name = matching.length === 1 ? matching[0]?.name : undefined;
  return { '/ontology': ontologyPath(name), '/graph': graphPath({ graph_name: graph_name ?? '' }) };
}
