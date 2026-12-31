import { type MouseEvent, useId, useState } from 'react';

/** A popup takes its accessible name from the button that opens it. */
export function usePopup(kind: 'menu' | 'dialog') {
  const id = useId();
  const [anchor, open] = useState<HTMLElement | null>(null);
  const close = () => {
    open(null);
  };
  const button = {
    id,
    'aria-haspopup': kind,
    'aria-expanded': !!anchor,
    onClick: (event: MouseEvent<HTMLElement>) => {
      open(event.currentTarget);
    },
  };
  return { button, anchor, close, label: { 'aria-labelledby': id } };
}

export function useMenu() {
  const { button, anchor, close, label } = usePopup('menu');
  const menu = {
    anchorEl: anchor,
    open: !!anchor,
    onClose: close,
    slotProps: { list: label },
  };
  return { button, menu, close };
}
