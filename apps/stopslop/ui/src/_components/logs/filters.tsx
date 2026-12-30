import styled from '@emotion/styled';
import Button from '@mui/material/Button';
import type { SubmitEvent } from 'react';

import { filterNames, type Filters } from './entries';

export function filtersOf(values: FormData | URLSearchParams) {
  const filters: Filters = {};
  for (const name of filterNames) {
    const value = values.get(name);
    if (typeof value === 'string' && value.trim()) filters[name] = value.trim();
  }
  return filters;
}

export type Apply = (filters: Filters) => void;

export function FilterBar({ filters, apply }: { filters: Filters; apply: Apply }) {
  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    apply(filtersOf(new FormData(event.currentTarget)));
  }

  return (
    <Form aria-label="Filter logs" onSubmit={submit}>
      <label>
        Level
        <select name="level" defaultValue={filters.level ?? ''}>
          <option value="">All levels</option>
          {['error', 'warn', 'info', 'debug', 'trace'].map((level) => (
            <option key={level} value={level}>
              {level}
            </option>
          ))}
        </select>
      </label>
      <label>
        Target
        <input name="target" defaultValue={filters.target} placeholder="All targets" />
      </label>
      <label>
        Run
        <input name="run" defaultValue={filters.run} placeholder="Run ID" />
      </label>
      <label>
        Assignment
        <input name="assignment" defaultValue={filters.assignment} placeholder="Assignment ID" />
      </label>
      <label>
        Field
        <input
          name="field"
          defaultValue={filters.field}
          placeholder="key=value"
          pattern="[^=]+=.*"
          title="Enter key=value"
        />
      </label>
      <div>
        <Button type="submit" variant="contained">
          Apply
        </Button>
        <Button
          type="reset"
          onClick={() => {
            apply({});
          }}
        >
          Clear
        </Button>
      </div>
    </Form>
  );
}

const Form = styled.form`
  display: grid;
  grid-template-columns: minmax(100px, 0.7fr) 1fr 1fr 1fr 1.4fr auto;
  align-items: end;
  gap: 10px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--line);
  label {
    min-width: 0;
    font-weight: 600;
    font-size: 12px;
    color: var(--soft);
  }
  input,
  select {
    display: block;
    margin-top: 5px;
    width: 100%;
    border: 1px solid var(--edge);
    background: var(--surface);
    color: var(--ink);
    height: 34px;
    border-radius: 6px;
    padding: 0 9px;
    font-size: 13px;
    &:focus-visible {
      outline: 2px solid var(--focus);
    }
  }
  div {
    display: flex;
    gap: 4px;
    height: 34px;
  }
  @container (max-width: 860px) {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  @container (max-width: 530px) {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    padding: 12px;
    gap: 8px;
  }
`;
