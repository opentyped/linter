import Open from '@mui/icons-material/FolderOpenOutlined';
import {
  Autocomplete,
  type AutocompleteRenderInputParams,
  createFilterOptions,
  IconButton,
  InputAdornment,
  TextField,
  Tooltip,
} from '@mui/material';
import { useState } from 'react';

import { Browser } from './browser';
import type { Choice, Options } from './listing';
import { directoryName, rootLabel, targetText, toolPaths } from './model';
import { Field } from './styles';

type Props = Options & {
  label?: string;
  name?: string;
  placeholder?: string;
  helperText?: string;
  issue?: string;
  required?: boolean;
  multiple?: boolean;
  value: string;
  onChange: (value: string) => void;
  onPick?: (choice: Choice) => void;
};

function Browse({
  label,
  open,
  show,
  root,
}: {
  label: string;
  open: boolean;
  show: () => void;
  root: boolean;
}) {
  const title = 'Browse ' + label.toLowerCase();
  return (
    <InputAdornment position="end">
      {root && <small>{rootLabel}</small>}
      <Tooltip title={title}>
        <IconButton
          size="small"
          aria-label={title}
          aria-haspopup="dialog"
          aria-expanded={open}
          onClick={show}
        >
          <Open fontSize="small" />
        </IconButton>
      </Tooltip>
    </InputAdornment>
  );
}

const suggestions = createFilterOptions<string>({ limit: 100 });

function Input({ props, browse, label }: { props: Props; browse: React.ReactNode; label: string }) {
  const { name, value, onChange, required, placeholder, multiple, folders } = props;
  const issue = props.issue ?? (value ? props.validate?.(value) : undefined);

  function render(params?: AutocompleteRenderInputParams) {
    return (
      <TextField
        {...params}
        fullWidth
        size="small"
        {...{ label, name, required, placeholder }}
        {...(!params && {
          value,
          onChange: (event) => {
            onChange(event.target.value);
          },
        })}
        autoComplete="off"
        multiline={multiple}
        maxRows={multiple ? 5 : undefined}
        inputRef={(node: HTMLInputElement | HTMLTextAreaElement | null) => {
          node?.setCustomValidity(issue ?? '');
        }}
        helperText={issue ?? props.helperText}
        error={!!issue}
        slotProps={{
          ...params?.slotProps,
          inputLabel: { ...params?.slotProps.inputLabel, shrink: true },
          htmlInput: { ...params?.slotProps.htmlInput, spellCheck: false, autoCapitalize: 'off' },
          input: { ...params?.slotProps.input, endAdornment: browse },
          formHelperText: { 'aria-live': 'polite' },
        }}
      />
    );
  }

  if (!folders) return render();
  return (
    <Autocomplete
      selectOnFocus
      clearOnBlur={false}
      value={null}
      forcePopupIcon={false}
      options={folders}
      filterOptions={(choices, state) =>
        suggestions(choices, state.inputValue === '.' ? { ...state, inputValue: '' } : state)
      }
      getOptionDisabled={(path) => !!props.validate?.(path)}
      getOptionLabel={directoryName}
      inputValue={value}
      onInputChange={(_, text, reason) => {
        if (reason === 'input') onChange(text);
      }}
      onChange={(_, path) => {
        if (path && props.onPick) props.onPick({ path, target: path });
        else onChange(path ?? '');
      }}
      renderInput={render}
    />
  );
}

/** Typing edits the draft. Browsing commits a single choice or appends to a list. */
export function PathInput(props: Props) {
  const { value, onChange, onPick, multiple, kind, folders, symbols, validate } = props;
  const label = props.label ?? (kind === 'directory' ? 'Directory path' : 'File path');
  const [open, show] = useState(false);
  const paths = multiple ? toolPaths(value, symbols) : [value];

  function close() {
    show(false);
  }

  function choose(entry: Choice) {
    if (onPick) onPick(entry);
    else if (!multiple) onChange(entry.target);
    else if (!paths.includes(entry.target)) {
      const target = symbols ? targetText(entry.target) : entry.target;
      onChange(value + (value && !value.endsWith('\n') ? '\n' : '') + target);
    }
    close();
  }

  return (
    <Field>
      <Input
        label={label}
        props={props}
        browse={
          <Browse
            {...{ label, open }}
            root={kind !== 'file' && value === '.'}
            show={() => {
              show(true);
            }}
          />
        }
      />
      {open && (
        <Browser
          {...{ kind, folders, symbols, validate, choose, close }}
          value={paths.at(-1) ?? ''}
        />
      )}
    </Field>
  );
}
