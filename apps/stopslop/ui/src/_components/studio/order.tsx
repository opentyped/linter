import ArrowDownward from '@mui/icons-material/ArrowDownward';
import ArrowUpward from '@mui/icons-material/ArrowUpward';
import DeleteOutline from '@mui/icons-material/DeleteOutlined';

import * as S from './styles';

export type Action = -1 | 0 | 1;

export function rearrange<T>(list: T[], index: number, action: Action) {
  const next = list.slice();
  const removed = next.splice(index, 1);
  if (action) next.splice(index + action, 0, ...removed);
  return next;
}

type OrderProps = {
  index: number;
  count: number;
  name: string;
  act: (action: Action) => void;
};

export function Order({ index, count, name, act }: OrderProps) {
  const controls = [
    [-1, 'Move earlier ', ArrowUpward, !index],
    [1, 'Move later ', ArrowDownward, index === count - 1],
    [0, 'Remove ', DeleteOutline, false],
  ] as const;
  return (
    <S.Order>
      {controls.map(([action, label, Icon, disabled]) => (
        <button
          key={action}
          type="button"
          disabled={disabled}
          aria-label={label + name}
          title={label + name}
          onClick={() => {
            act(action);
          }}
        >
          <Icon fontSize="small" />
        </button>
      ))}
    </S.Order>
  );
}
