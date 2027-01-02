import styled from '@emotion/styled';
import ExpandMore from '@mui/icons-material/ExpandMore';

import type { Stage, Task } from './model';
import { outputLabel } from './task';
import {
  coordinator,
  coordinatorPosition,
  groupTitle,
  localName,
  readableName,
  stageOutcome,
  stageTitle,
  taskId,
  taskTitle,
} from './workflow';

export function publications(stage: Stage, tasks: Task[]) {
  return stage.groups.flatMap((group) =>
    group.tasks.flatMap((ref) => {
      const task = tasks.find((t) => t.id === taskId(ref));
      if (!task) return [];
      return Object.entries(task.outputs).map(([name, output]) => {
        const key = localName(ref) + '.' + name;
        return {
          group: groupTitle(group),
          label: taskTitle(task),
          key,
          name,
          output,
          shared: !group.publish || group.publish.includes(key),
        };
      });
    }),
  );
}

type ToggleProps = {
  stage: Stage;
  outputs: ReturnType<typeof publications>;
  expanded: boolean;
  toggle: (expanded: boolean) => void;
};

export function Toggle({ stage, outputs, expanded, toggle }: ToggleProps) {
  const names = outputs.map((o) => readableName(o.name));
  return (
    <button
      aria-label={'Outputs of ' + stage.name}
      title={names.join(', ')}
      aria-expanded={expanded}
      onClick={() => {
        toggle(!expanded);
      }}
    >
      Outputs <b>{outputs.length}</b>
      <ExpandMore />
    </button>
  );
}

type DetailProps = {
  stage: Stage;
  next?: Stage;
  outputs: ReturnType<typeof publications>;
  preview: (task: number) => void;
};

function sharing(next: Stage | undefined, parallel: boolean) {
  if (!next) return 'The final results appear in Runs.';
  if (next.groups.every((g) => g.context === 'blind'))
    return 'Blind designers receive only the requirements brief.';
  return parallel
    ? 'Later stages can use the shared outputs and review decision.'
    : 'Later stages can use the shared outputs.';
}

export function Details({ stage, next, outputs, preview }: DetailProps) {
  const position = coordinatorPosition(stage);
  const parallel = position !== undefined;
  const compare = parallel && stage.consolidation === 'compare';
  return (
    <Panel>
      <header>
        <strong>
          {next ? 'Next · ' + stageTitle(next) + (next.when ? ' (conditional)' : '') : 'Run result'}
        </strong>
        {parallel && (
          <button
            aria-label={'Preview lead review for ' + stage.name}
            onClick={() => {
              preview(position);
            }}
          >
            {coordinator.label}
          </button>
        )}
      </header>
      <p>
        {stageOutcome(stage)} {sharing(next, parallel)}
      </p>
      {outputs.map(({ group, label, key, name, output, shared }, i) => (
        <div key={i}>
          <div title={group + ' · ' + key}>
            <b>{readableName(name)}</b>
            <small>{parallel ? group + ' · ' + label : label}</small>
          </div>
          <span>{output.description}</span>
          <small>
            {readableName(outputLabel(output.type))}
            {output.optional ? ' · optional' : ''}
          </small>
          <small data-shared={shared}>
            {shared ? (compare ? 'If selected' : 'Shared') : 'Stage only'}
          </small>
        </div>
      ))}
    </Panel>
  );
}

const Panel = styled.div`
  background: var(--plane);
  border-radius: 8px;
  padding: 10px 14px;
  font-size: 13px;
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 4px;
    button {
      font-size: 12px;
      color: var(--accent);
      padding: 4px;
    }
  }
  p {
    color: var(--soft);
    margin: 3px 0 8px;
  }
  > div {
    display: grid;
    grid-template-columns: minmax(155px, 23%) 1fr 114px 80px;
    align-items: center;
    gap: 12px;
    padding-block: 9px;
    border-top: 1px solid var(--line);
  }
  small {
    display: block;
    color: var(--soft);
    font-size: 12px;
  }
  [data-shared='true'] {
    color: var(--accent);
    font-weight: 600;
  }
  @container (max-width:840px) {
    > div {
      grid-template-columns: 1fr auto;
      gap: 5px;
      > div,
      > span {
        grid-column: 1/-1;
      }
    }
  }
`;
