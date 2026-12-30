import styled from '@emotion/styled';
import Play from '@mui/icons-material/PlayArrowRounded';
import Tune from '@mui/icons-material/TuneRounded';
import { Alert, Button, IconButton, MenuItem, TextField } from '@mui/material';
import { useState } from 'react';

import { type KnowledgeView, runFlow, type Schema } from '@/api/http';
import { loadError } from '@/store/app';

type Props = {
  name: string;
  view: KnowledgeView;
  scenarios: Schema['Flow']['scenarios'];
  show: (trace?: Schema['FlowTrace']) => void;
};

function integer(text: string) {
  return /^-?\d+$/.test(text) && Number.isSafeInteger(Number(text));
}

function Inputs({
  values,
  edit,
  disabled,
  reset,
}: {
  values: Record<string, string>;
  edit: (key: string, value: string) => void;
  disabled: boolean;
  reset: () => void;
}) {
  return (
    <div className="inputs">
      {Object.entries(values).map(([key, value]) => (
        <TextField
          key={key}
          label={key}
          value={value}
          disabled={disabled}
          error={!integer(value)}
          onChange={(event) => {
            edit(key, event.target.value);
          }}
          helperText={!integer(value) ? 'Enter a safe integer' : undefined}
        />
      ))}
      <Button disabled={disabled} onClick={reset}>
        Reset inputs
      </Button>
    </div>
  );
}

function useScenario({ name, view, scenarios, show }: Props) {
  const [scenario, choose] = useState(Object.keys(scenarios)[0] ?? '');
  const [edits, update] = useState<Record<string, string>>({});
  const [pending, busy] = useState(false);
  const [error, fail] = useState('');
  const defaults = Object.entries(scenarios[scenario] ?? {});
  const values = Object.fromEntries(defaults.map(([k, v]) => [k, String(v)]));
  Object.assign(values, edits);
  const changed = defaults.some(([key, value]) => values[key] !== String(value));
  const valid = Object.values(values).every(integer);

  function change(next: string, overrides: Record<string, string>) {
    choose(next);
    update(overrides);
    fail('');
    show();
  }

  async function simulate() {
    busy(true);
    fail('');
    show();
    const inputs = Object.fromEntries(Object.entries(values).map(([k, v]) => [k, Number(v)]));
    try {
      show(
        await runFlow(name, {
          graph: view.graph_name,
          version: view.version ?? undefined,
          revision: view.revision,
          ...(changed ? { inputs } : { scenario }),
        }),
      );
    } catch (reason) {
      fail(loadError(reason));
    } finally {
      busy(false);
    }
  }

  return { scenario, values, changed, valid, pending, error, simulate, change };
}

export function Simulation(props: Props) {
  const { scenario, values, changed, valid, pending, error, simulate, change } = useScenario(props);
  const [open, expand] = useState(false);
  const inputs = Object.keys(values).length;
  return (
    <Controls>
      <div className="controls">
        <TextField
          label="Scenario"
          select
          value={scenario}
          disabled={pending}
          onChange={(event) => {
            change(event.target.value, {});
          }}
        >
          {Object.keys(props.scenarios).map((key) => (
            <MenuItem key={key} value={key}>
              {key}
            </MenuItem>
          ))}
        </TextField>
        {inputs > 0 && (
          <IconButton
            title="Edit simulation inputs"
            aria-expanded={open}
            color={open || changed ? 'primary' : 'default'}
            onClick={() => {
              expand(!open);
            }}
          >
            <Tune fontSize="small" />
          </IconButton>
        )}
        <Button
          startIcon={<Play />}
          variant="contained"
          loading={pending}
          disabled={!valid || !scenario}
          onClick={() => {
            void simulate();
          }}
        >
          Simulate
        </Button>
      </div>
      {open && inputs > 0 && (
        <Inputs
          values={values}
          disabled={pending}
          reset={() => {
            change(scenario, {});
          }}
          edit={(key, value) => {
            change(scenario, { ...values, [key]: value });
          }}
        />
      )}
      {changed && <small>{valid ? 'Custom inputs' : 'Check your inputs'}</small>}
      {error && <Alert severity="error">{error}</Alert>}
    </Controls>
  );
}

const Controls = styled.div`
  display: grid;
  gap: 6px;
  min-width: 0;
  .controls {
    display: flex;
    align-items: center;
    gap: 6px;
    > :first-child {
      flex: 1;
      min-width: 0;
    }
    .MuiButton-root {
      height: 36px;
      padding-inline: 14px;
    }
    .MuiSelect-select {
      font-size: 13px;
    }
    .MuiIconButton-root[aria-expanded='true'] {
      background: var(--selected);
    }
  }
  .inputs {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
    align-items: start;
    gap: 14px 8px;
    max-height: 24vh;
    overflow-y: auto;
    padding: 10px 2px 2px;
    input {
      font: 13px var(--mono);
    }
  }
  small {
    font-size: 11.5px;
    color: var(--soft);
    text-align: end;
  }
  [role='alert'] {
    max-height: 120px;
    overflow: auto;
    overflow-wrap: anywhere;
  }
`;
