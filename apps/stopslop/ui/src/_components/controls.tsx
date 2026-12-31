import ExpandMore from '@mui/icons-material/ExpandMoreRounded';
import type { Components } from '@mui/material/styles';

const menuPaper = {
  background: 'var(--surface)',
  color: 'var(--ink)',
  border: '1px solid var(--control-border)',
  borderRadius: 8,
  boxShadow: 'var(--menu-shadow)',
};

const menuOption = {
  fontSize: 13,
  padding: '6px 9px',
  borderRadius: 4,
  whiteSpace: 'normal',
  overflowWrap: 'anywhere',
  '&:hover, &.Mui-focused, &.Mui-focusVisible': { backgroundColor: 'var(--control-hover)' },
  '&[aria-selected="true"], &.Mui-selected': {
    backgroundColor: 'var(--line)',
    '&:hover, &.Mui-focused, &.Mui-focusVisible': { backgroundColor: 'var(--line)' },
  },
  '&.Mui-focusVisible': { outline: '2px solid var(--focus)', outlineOffset: -2 },
} as const;

const select = {
  defaultProps: { IconComponent: ExpandMore },
  styleOverrides: {
    icon: { fontSize: 18, color: 'var(--soft)' },
    standard: {
      '&:focus-visible': { outline: '2px solid var(--focus)', outlineOffset: 1 },
    },
  },
};

export const controls: Components = {
  MuiTab: { styleOverrides: { root: { minHeight: 40 } } },
  MuiTabs: { styleOverrides: { root: { minHeight: 40 } } },

  MuiButton: {
    defaultProps: { size: 'small', disableElevation: true },
    styleOverrides: {
      root: {
        borderRadius: 6,
        '&.Mui-focusVisible': { outline: '2px solid var(--focus)', outlineOffset: 2 },
        variants: [
          {
            props: ({ color }) => color === 'primary' || color === 'secondary',
            style: {
              '&:where(button.MuiButton-text)': {
                color: 'var(--ink)',
                '&:hover': { backgroundColor: 'var(--control-hover)' },
              },
              '&:where(.MuiButton-outlined)': {
                color: 'var(--ink)',
                backgroundColor: 'var(--surface)',
                borderColor: 'var(--control-border)',
                boxShadow: 'var(--control-shadow)',
                '&:hover': {
                  backgroundColor: 'var(--control-hover)',
                  borderColor: 'var(--control-hover-border)',
                },
              },
              '&:where(.MuiButton-contained)': {
                color: 'var(--button-ink)',
                backgroundColor: 'var(--button-bg)',
                border: '1px solid var(--button-bg)',
                boxShadow: 'var(--control-shadow)',
                '&:hover': { backgroundColor: 'var(--button-hover)' },
              },
              '&.Mui-disabled:not(.MuiButton-text)': {
                backgroundColor: 'var(--control-hover)',
                borderColor: 'var(--line)',
                boxShadow: 'none',
              },
              '&.Mui-disabled:not(.MuiButton-loading)': { color: 'var(--soft)' },
            },
          },
        ],
      },
      sizeSmall: { minHeight: 30, lineHeight: 1.5 },
    },
  },
  MuiTextField: { defaultProps: { size: 'small' } },
  MuiOutlinedInput: {
    styleOverrides: {
      root: {
        borderRadius: 6,
        backgroundColor: 'var(--surface)',
        boxShadow: 'var(--control-shadow)',
        '&.MuiInputBase-sizeSmall': {
          fontSize: 14,
          '& > .MuiOutlinedInput-input:not(textarea)': { paddingBlock: 6 },
          '&.MuiInputBase-multiline': { paddingBlock: 7 },
        },
        '&:hover:not(.Mui-disabled, .Mui-error, .Mui-focused) .MuiOutlinedInput-notchedOutline': {
          borderColor: 'var(--control-hover-border)',
        },
        '&.Mui-focused:not(.Mui-error)': {
          boxShadow: '0 0 0 3px color-mix(in srgb, var(--focus) 14%, transparent)',
          '& .MuiOutlinedInput-notchedOutline': { borderWidth: 1 },
        },
        '&.Mui-disabled': { backgroundColor: 'var(--control-hover)', boxShadow: 'none' },
      },
      notchedOutline: { borderColor: 'var(--control-border)', transition: 'border-color 120ms' },
    },
  },
  MuiInputLabel: {
    styleOverrides: {
      outlined: {
        '&.MuiInputLabel-sizeSmall': {
          fontSize: 14,
          transform: 'translate(14px, 6px)',
          '&.MuiInputLabel-shrink': { transform: 'translate(14px, -7px) scale(0.75)' },
          '&:not(.MuiInputLabel-shrink):has(+ .MuiSelect-root, + .MuiInputBase-adornedEnd)': {
            maxWidth: 'calc(100% - 48px)',
          },
        },
      },
    },
  },
  MuiSelect: select,
  MuiNativeSelect: select,
  MuiMenu: { styleOverrides: { paper: menuPaper, list: { padding: 4 } } },
  MuiMenuItem: { styleOverrides: { root: menuOption } },
  MuiAutocomplete: {
    defaultProps: { size: 'small', popupIcon: <ExpandMore sx={{ fontSize: 18 }} /> },
    styleOverrides: {
      root: {
        minWidth: 0,
        // MUI adds 2.5px inside the input and reserves the right edge for both icons.
        '& .MuiOutlinedInput-root.MuiInputBase-sizeSmall': { paddingBlock: 3.5 },
      },
      paper: menuPaper,
      listbox: { padding: 4, '& .MuiAutocomplete-option': menuOption },
    },
  },
};
