import styled from "@emotion/styled";
import { useState } from "react";
import { Markdown } from "@/_components/markdown";
import type { Template } from "../model";

export function Templates({ templates }: { templates: Template[] }) {
  const [selected, select] = useState<string>();
  const current = templates.find((template) => template.id === selected) ?? templates[0];
  if (!current) return <Empty role="status">No templates available.</Empty>;

  return (
    <Browser>
      <Choices aria-label="Document templates">
        {templates.map(({ id }) => (
          <button
            type="button"
            key={id}
            aria-pressed={current.id === id}
            onClick={() => {
              select(id);
            }}
          >
            {id}
          </button>
        ))}
      </Choices>
      <Details key={current.id}>
        <h2>{current.id}</h2>
        <p>{current.description}</p>
        <Limits template={current} />
        <Sample>
          <Markdown
            label={current.starter ? "Starter Markdown" : "Starter Markdown · Blank document"}
            value={current.starter}
            readOnly
            onChange={() => undefined}
          />
        </Sample>
      </Details>
    </Browser>
  );
}

function Limits({ template }: { template: Template }) {
  const { min_files: min, max_files: max, sections } = template;
  const allowed = "package_allowed" in template && template.package_allowed;
  return (
    <Facts>
      <div>
        <dt>Character limit</dt>
        <dd>{template.max_chars.toLocaleString()}</dd>
      </div>
      <div>
        <dt>Files</dt>
        <dd>{min === max ? `Exactly ${min}` : `${min}–${max}`}</dd>
      </div>
      <div>
        <dt>Package</dt>
        <dd>{allowed ? "Optional" : "Not allowed"}</dd>
      </div>
      <div>
        <dt>Required sections</dt>
        <dd>{sections.length ? sections.join(" → ") : "None"}</dd>
      </div>
    </Facts>
  );
}

const Empty = styled.p`
  padding: 20px;
  color: var(--soft);
`;

const Browser = styled.div`
  --template-blue: var(--docs-blue, light-dark(#1759d9, #95bcff));
  container-type: inline-size;
  display: flex;
  flex-wrap: wrap;
  align-content: flex-start;
  width: 100%;
  min-width: 0;
  height: 100%;
  overflow: auto;
  background: var(--surface);
  color: var(--ink);
  font-size: 13px;
  line-height: 1.5;
`;

const Choices = styled.nav`
  display: flex;
  flex: 0 0 clamp(168px, 21%, 240px);
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  padding: 14px 12px;
  border-right: 1px solid var(--line);
  button {
    padding: 8px 11px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    text-transform: capitalize;
    overflow-wrap: anywhere;
    cursor: pointer;
    &:hover {
      background: var(--selected);
    }
    &[aria-pressed="true"] {
      color: var(--template-blue);
      background: color-mix(in srgb, var(--template-blue) 10%, var(--surface));
      font-weight: 600;
    }
    &:focus-visible {
      outline: 2px solid var(--template-blue);
    }
  }
  @container (max-width: 800px) {
    flex: 0 0 100%;
    flex-flow: row wrap;
    padding: 8px;
    border-right: none;
    border-bottom: 1px solid var(--line);
  }
`;

const Details = styled.section`
  flex: 1;
  min-width: 0;
  padding: clamp(14px, 2cqi, 24px);
  overflow-wrap: anywhere;
  > h2 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
    text-transform: capitalize;
  }
  > p {
    margin: 3px 0 16px;
    color: var(--soft);
  }
`;

const Facts = styled.dl`
  display: flex;
  flex-wrap: wrap;
  gap: 12px 32px;
  margin: 0 0 18px;
  padding: 12px 0;
  border-block: 1px solid var(--line);
  dt {
    color: var(--soft);
    font-size: 12px;
  }
  dd {
    margin: 2px 0 0;
    font-weight: 500;
  }
`;

const Sample = styled.div`
  > div {
    --md-height: clamp(220px, 42dvh, 540px);
  }
`;
