import { Button, type ButtonProps } from '@mui/material';
import { type ReactNode, useState } from 'react';

type Props = Pick<ButtonProps, 'size' | 'variant' | 'disabled'> & {
  label: string;
  children: (close: () => void) => ReactNode;
};

// Each opening starts a fresh draft or review. The dialog decides when it can close.
export function DialogButton({ label, children, ...button }: Props) {
  const [open, setOpen] = useState(false);
  const close = () => {
    setOpen(false);
  };
  return (
    <>
      <Button
        {...button}
        onClick={() => {
          setOpen(true);
        }}
      >
        {label}
      </Button>
      {open && children(close)}
    </>
  );
}
