import styled from '@emotion/styled';
import { Autocomplete, Button, MenuItem, TextField } from '@mui/material';
import { useMemo, useRef } from 'react';

import { type Group, newGroup, type Stage, type Task } from './model';
import { type Action, Order, rearrange } from './order';
import { CatalogItem, catalogOptions, TaskPicker } from './picker';
import * as S from './styles';
import { consolidation } from './task';
import {
  addTask,
  contextDescriptions,
  contextLabels,
  editTask,
  groupTitle,
  localName,
  outputNames,
  taskId,
  uniqueName,
} from './workflow';

type Props = {
  stage: Stage;
  index: number;
  select: (index: number) => void;
  update: (stage: Stage) => void;
  tasks: Task[];
  preview: (task: number) => void;
};

export function GroupEditor({ stage, index, select, update, tasks, preview }: Props) {
  const { groups } = stage;
  const group = groups[index];
  const offset = groups.slice(0, index).reduce((sum, g) => sum + g.tasks.length, 0);

  function change(patch: Partial<Group>) {
    if (group) update({ ...stage, groups: groups.with(index, { ...group, ...patch }) });
  }

  function add() {
    const names = groups.map((g) => g.name);
    const name = uniqueName('group', names);
    update({ ...stage, groups: [...groups, newGroup(name)] });
    select(groups.length);
  }

  function act(action: Action) {
    if (!action && group?.tasks.length && !confirm('Remove this group and its tasks?')) return;
    const next = rearrange(groups, index, action);
    update({
      ...stage,
      groups: next,
      consolidation: next.length < 2 ? 'combine' : stage.consolidation,
    });
    select(Math.max(0, Math.min(index + action, next.length - 1)));
  }

  return (
    <Inspector>
      <GroupBar role="group" aria-label="Parallel groups">
        <GroupNames stage={stage} index={index} select={select} />
        <Button size="small" onClick={add}>
          + Add group
        </Button>
        {group && (
          <Order name={'group ' + group.name} index={index} count={groups.length} act={act} />
        )}
      </GroupBar>
      {group && (
        <GroupFields
          key={index}
          group={group}
          tasks={tasks}
          change={change}
          preview={(i) => {
            preview(offset + i);
          }}
        />
      )}
    </Inspector>
  );
}

function GroupNames({ stage, index, select }: Pick<Props, 'stage' | 'index' | 'select'>) {
  if (stage.groups.length < 2) return null;
  return stage.groups.map((group, i) => (
    <Button
      key={i}
      size="small"
      aria-pressed={i === index}
      onClick={() => {
        select(i);
      }}
    >
      {groupTitle(group)}
    </Button>
  ));
}

type GroupProps = {
  group: Group;
  tasks: Task[];
  change: (patch: Partial<Group>) => void;
  preview: (task: number) => void;
};

function GroupFields(props: GroupProps) {
  const { group, change } = props;
  return (
    <Details>
      <Column>
        <Identity {...props} />
        <TextField
          size="small"
          label="Objective"
          required
          multiline
          value={group.objective}
          onChange={(e) => {
            change({ objective: e.target.value });
          }}
        />
        {(!group.context || group.context === 'project' || !!group.scope?.length) && (
          <TextField
            size="small"
            label="Scope"
            multiline
            value={group.scope?.join('\n') ?? ''}
            placeholder="src/**/*.rs"
            helperText="One glob per line, relative to the project. Blank includes all."
            onChange={(e) => {
              change({ scope: e.target.value ? e.target.value.split('\n') : [] });
            }}
          />
        )}
        <Publish {...props} />
      </Column>
      <Column>
        <TaskList {...props} />
      </Column>
    </Details>
  );
}

function Identity({ group, change }: GroupProps) {
  const context = group.context ?? 'project';
  return (
    <div>
      <NameRow>
        <TextField
          size="small"
          required
          label="Group name"
          value={group.name}
          onChange={(e) => {
            change({ name: e.target.value });
          }}
        />
        <TextField
          size="small"
          select
          label="Context"
          value={context}
          onChange={(e) => {
            change({ context: e.target.value as Group['context'] });
          }}
        >
          {Object.entries(contextLabels).map(([c, label]) => (
            <MenuItem key={c} value={c}>
              {label}
            </MenuItem>
          ))}
        </TextField>
      </NameRow>
      <small>{contextDescriptions[context]}</small>
    </div>
  );
}

function TaskList({ group, tasks, change, preview }: GroupProps) {
  const choices = useMemo(
    () => catalogOptions(tasks.filter((t) => t.id !== consolidation)),
    [tasks],
  );
  return (
    <>
      <div>
        <b>Tasks in order</b>
        {group.tasks.map((ref, i) => {
          const id = taskId(ref);
          return (
            <TaskRow key={i}>
              <span>{i + 1}</span>
              <S.ViewTask
                title="Preview instructions"
                onClick={() => {
                  preview(i);
                }}
              >
                <CatalogItem label={choices.titles.get(id) ?? id} id={id} />
              </S.ViewTask>
              <Alias group={group} index={i} change={change} />
              <Order
                index={i}
                count={group.tasks.length}
                name={localName(ref)}
                act={(action) => {
                  change(
                    action ? { tasks: rearrange(group.tasks, i, action) } : editTask(group, i),
                  );
                }}
              />
            </TaskRow>
          );
        })}
      </div>
      <TaskPicker
        choices={choices}
        add={(id) => {
          change(addTask(group, id));
        }}
      />
    </>
  );
}

// Always rename from the start of this edit. Intermediate keystrokes may
// briefly match a sibling's alias and must not redirect its publications.
function Alias({ group, index, change }: Pick<GroupProps, 'group' | 'change'> & { index: number }) {
  const original = useRef<Group | undefined>(undefined);
  const ref = group.tasks[index];
  if (!ref) return null;
  const duplicate = group.tasks.some(
    (other, i) => i !== index && localName(other) === localName(ref),
  );
  return (
    <TextField
      size="small"
      label="Alias"
      value={typeof ref === 'string' ? '' : ref.as}
      error={duplicate}
      onFocus={() => {
        original.current = group;
      }}
      onChange={(e) => {
        change(editTask(original.current ?? group, index, e.target.value));
      }}
      onBlur={() => {
        if (duplicate && original.current) change(original.current);
        original.current = undefined;
      }}
    />
  );
}

function Publish({ group, tasks, change }: GroupProps) {
  const outputs = outputNames(group, tasks);
  const all = group.publish == null;
  return (
    <>
      <TextField
        size="small"
        select
        label="Share with later stages"
        value={all ? 'all' : 'selected'}
        onChange={(e) => {
          change({ publish: e.target.value === 'all' ? undefined : [] });
        }}
      >
        <MenuItem value="all">All outputs</MenuItem>
        <MenuItem value="selected">Selected outputs</MenuItem>
      </TextField>
      {!all && (
        <Autocomplete
          size="small"
          multiple
          options={[...new Set(outputs)]}
          value={group.publish ?? []}
          filterSelectedOptions
          onChange={(_, publish) => {
            change({ publish });
          }}
          renderInput={(params) => (
            <TextField
              {...params}
              label="Published outputs"
              helperText="Leave empty to keep these outputs within this stage."
            />
          )}
        />
      )}
    </>
  );
}

const Inspector = styled.div`
  container-type: inline-size;
  width: 100%;
  min-width: min(280px, 100%);
  max-width: 1000px;
`;

const GroupBar = styled.div`
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  margin-bottom: 12px;
  > :last-child:not(button) {
    margin-inline-start: auto;
  }
  button[aria-pressed] {
    text-transform: none;
    overflow-wrap: anywhere;
    max-width: 100%;
  }
  button[aria-pressed='true'] {
    box-shadow: inset 0 -2px currentColor;
    font-weight: 700;
  }
`;

const Details = styled.div`
  display: grid;
  gap: 16px;
  @container (min-width: 680px) {
    grid-template-columns: 1fr 1.2fr;
  }
`;

const Column = styled.div`
  container-type: inline-size;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  align-content: start;
  gap: 12px;
`;

const NameRow = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr) 112px;
  gap: 8px;
`;

const TaskRow = styled.div`
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) minmax(68px, 26%) auto;
  align-items: center;
  gap: 6px;
  padding: 6px 0;
  font-size: 12px;
  border-bottom: 1px solid var(--line);
  > button {
    min-width: 0;
    overflow-wrap: anywhere;
    white-space: normal;
  }
  > span:first-of-type {
    color: var(--soft);
  }
  @container (max-width: 339px) {
    grid-template-columns: auto minmax(0, 1fr) auto;
    > button {
      grid-column: 2 / -1;
    }
    > span:first-of-type {
      grid-row: span 2;
      align-self: start;
    }
  }
`;
