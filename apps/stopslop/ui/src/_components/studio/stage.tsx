import styled from '@emotion/styled';
import Close from '@mui/icons-material/Close';
import { Button, IconButton, MenuItem, TextField } from '@mui/material';
import { useEffect, useRef } from 'react';

import { GroupEditor } from './group';
import type { Stage, Task } from './model';
import { Order, rearrange } from './order';
import * as S from './styles';
import { approvalTask, consolidation } from './task';
import {
  consolidationLink,
  coordinatorPosition,
  policyChanged,
  stageTitle,
  taskId,
} from './workflow';

function StageFields({ stage, update }: { stage: Stage; update: (stage: Stage) => void }) {
  return (
    <>
      <TextField
        label="Stage title"
        value={stage.title ?? ''}
        placeholder="Confirm requirements"
        onChange={(e) => {
          update({ ...stage, title: e.target.value.trim() ? e.target.value : undefined });
        }}
      />
      <TextField
        label="Stage description"
        value={stage.description ?? ''}
        placeholder="What should this stage accomplish?"
        multiline
        maxRows={4}
        onChange={(e) => {
          update({ ...stage, description: e.target.value.trim() ? e.target.value : undefined });
        }}
      />
      <S.Actions>
        <TextField
          required
          sx={{ flex: 1, minWidth: 116 }}
          label="Stage ID"
          value={stage.name}
          onChange={(e) => {
            update({ ...stage, name: e.target.value });
          }}
        />
        {(stage.groups.length > 1 || stage.consolidation === 'compare') && (
          <TextField
            select
            sx={{ minWidth: 125 }}
            label="Strategy"
            value={stage.consolidation ?? 'combine'}
            onChange={(e) => {
              update({ ...stage, consolidation: e.target.value as Stage['consolidation'] });
            }}
          >
            <MenuItem value="combine">Combine</MenuItem>
            <MenuItem value="compare" disabled={stage.groups.length < 2}>
              Compare
            </MenuItem>
          </TextField>
        )}
      </S.Actions>
      {(stage.when === policyChanged ||
        stage.groups.some((g) => g.tasks.some((ref) => taskId(ref) === approvalTask))) && (
        <TextField
          select
          label="Request approval"
          value={stage.when ?? 'always'}
          onChange={(event) => {
            const next = { ...stage };
            if (event.target.value === 'always') delete next.when;
            else next.when = policyChanged;
            update(next);
          }}
          helperText="Conditional approval must follow a policy proposal. Changes to the Goal always require approval."
        >
          <MenuItem value="always">Every run</MenuItem>
          <MenuItem value={policyChanged}>Only if the policy or lock changes</MenuItem>
        </TextField>
      )}
      {stage.groups.length > 1 && (
        <small>
          {stage.consolidation === 'compare'
            ? 'Keep one group’s result. The coordinator reviews all alternatives and explains the choice.'
            : 'Keep all groups’ results. The coordinator resolves conflicts before the next stage.'}
        </small>
      )}
    </>
  );
}

type Props = {
  index: number;
  group: number;
  stages: Stage[];
  tasks: Task[];
  change: (stages: Stage[]) => void;
  edit: (stage: number, group: number) => void;
  insert: (index: number) => void;
  preview: (task: number) => void;
  close: () => void;
};

export function StageEditor(props: Props) {
  const { stages, index, group, tasks, change, edit, preview, close } = props;
  const stage = stages[index];
  const panel = useRef<HTMLElement>(null);
  useEffect(() => {
    panel.current?.focus({ preventScroll: true });
  }, [index]);
  if (!stage) return null;
  const update = (value: Stage) => {
    change(stages.with(index, value));
  };

  return (
    <Inspector
      ref={panel}
      tabIndex={-1}
      aria-label="Stage editor"
      onKeyDown={(e) => {
        if (e.key === 'Escape' && !e.defaultPrevented) close();
      }}
    >
      <StageTools {...props} stage={stage} />
      <Details>
        <StageFields stage={stage} update={update} />
        <GroupEditor
          key={index}
          stage={stage}
          tasks={tasks}
          index={group}
          update={update}
          preview={preview}
          select={(g) => {
            edit(index, g);
          }}
        />
        <Review>
          <strong>Coordinator</strong>
          <span>
            When every group finishes, the agent running this workflow assigns a separate reviewer.
            The reviewer checks the results and records what to do next.
          </span>
          <S.Actions>
            <Button
              onClick={() => {
                props.preview(coordinatorPosition(stage));
              }}
            >
              Preview coordinator
            </Button>
            <a href={consolidationLink} target="_blank" rel="noreferrer">
              {consolidation} ↗
            </a>
          </S.Actions>
        </Review>
      </Details>
    </Inspector>
  );
}

function StageTools({
  stage,
  stages,
  index,
  group,
  edit,
  change,
  close,
  insert,
  preview,
}: Props & { stage: Stage }) {
  return (
    <Tools>
      <strong>
        Stage {index + 1} · {stageTitle(stage)}
      </strong>
      <Order
        name={'stage ' + stage.name}
        index={index}
        count={stages.length}
        act={(action) => {
          if (!action && !confirm('Remove this stage and all its groups?')) return;
          change(rearrange(stages, index, action));
          if (action) edit(index + action, group);
          else close();
        }}
      />
      <IconButton title="Close stage editor" aria-label="Close stage editor" onClick={close}>
        <Close fontSize="small" />
      </IconButton>
      <S.Actions>
        <Button
          onClick={() => {
            preview(0);
          }}
        >
          Preview instructions
        </Button>
        <Button
          onClick={() => {
            insert(index + 1);
          }}
        >
          + Insert after
        </Button>
      </S.Actions>
    </Tools>
  );
}

const Inspector = styled.section`
  width: clamp(390px, 39%, 790px);
  max-width: 100%;
  display: flex;
  flex-direction: column;
  background: var(--surface);
  color: var(--ink);
  z-index: 6;
  border-left: 1px solid var(--line);
  outline: none;
  @container (max-width: 760px) {
    position: absolute;
    inset: 0;
    width: auto;
    border: 0;
  }
`;

const Tools = styled.header`
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  padding: 8px 12px;
  border-bottom: 1px solid var(--line);
  strong {
    font-size: 14px;
  }
  > div {
    width: 100%;
  }
`;

const Details = styled.div`
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 12px;
  padding: 18px 16px;
  overflow: auto;
  align-content: start;
  font-size: 13px;
  small {
    font-size: 12px;
    color: var(--soft);
  }
  @media (max-width: 420px) {
    padding: 14px 10px;
  }
`;

const Review = styled.div`
  display: grid;
  gap: 5px;
  padding-top: 12px;
  border-top: 1px solid var(--line);
  font-size: 12px;
  span {
    color: var(--soft);
  }
  a {
    color: var(--accent);
  }
`;
