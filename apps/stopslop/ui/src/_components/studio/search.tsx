import { Autocomplete, TextField } from '@mui/material';
import { useCallback, useMemo, useState } from 'react';

import { useResource } from '@/store/app';

import {
  type Document,
  type Kind,
  searchCatalog,
  skillDomains,
  type SkillTag,
  skillTags,
} from './model';

export function useCatalogSearch(kind: Kind, items: Document[]) {
  const [text, setText] = useState('');
  const [tag, filter] = useState<SkillTag | ''>('');
  const [attempt, request] = useState(0);
  const query = text.trim();
  const load = useCallback(
    (signal: AbortSignal) => searchCatalog(kind, query, tag, signal),
    [kind, query, tag],
  );
  const { data, error } = useResource(load, attempt, attempt > 0);
  const available = useMemo(
    () => (tag ? items.filter((item) => skillTags(item).includes(tag)) : items),
    [items, tag],
  );
  // Keep the server's ranking, including hits that don't contain the literal query.
  const results = useMemo(() => {
    if (!data) return;
    const byId = new Map(available.map((item) => [item.id, item]));
    const matches = data.matches.flatMap((match) => {
      const item = byId.get(match.id);
      return match.kind === kind && item ? [{ ...match, item }] : [];
    });
    return { ranking: data.ranking, matches };
  }, [available, data, kind]);

  function change(text: string) {
    setText(text);
    request(0);
  }

  function submit() {
    if (query) request((n) => n + 1);
  }

  return {
    text,
    change,
    query,
    tag,
    filter,
    submit,
    available,
    results,
    error,
    pending: attempt > 0 && !data && !error,
  };
}

type TagProps = {
  label?: string;
  tag: SkillTag | '';
  filter: (tag: SkillTag | '') => void;
};

export function TagFilter({ tag, filter, label = 'Filter by tag' }: TagProps) {
  return (
    <Autocomplete
      size="small"
      options={skillDomains}
      autoHighlight
      value={tag || null}
      onChange={(_, value) => {
        filter(value ?? '');
      }}
      noOptionsText="No matching domains"
      renderInput={(params) => <TextField {...params} label={label} placeholder="All domains" />}
    />
  );
}
