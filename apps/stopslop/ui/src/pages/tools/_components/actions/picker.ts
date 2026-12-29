import type { AutocompleteProps } from '@mui/material/Autocomplete';
import { useState } from 'react';

type Search<T> = Pick<
  AutocompleteProps<T, false, false, false>,
  'inputValue' | 'onInputChange' | 'onChange' | 'onBlur'
>;

// A draft guard can reject a selection after Autocomplete has already changed its text.
// Only keep the search phrase while typing. The committed ID always comes from the form.
export function usePicker<T>(id: string, select: (value: T | null) => void): Search<T> {
  const [query, type] = useState<string>();
  return {
    inputValue: query ?? id,
    onInputChange: (_, text, reason) => {
      type(reason === 'input' ? text : undefined);
    },
    onChange: (_, next) => {
      type(undefined);
      select(next);
    },
    onBlur: () => {
      type(undefined);
    },
  };
}
