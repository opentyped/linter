import { useId } from 'react';

type Props = { path: string; hitWidth: number };

export function Arrow({ path, hitWidth }: Props) {
  const marker = useId();
  return (
    <>
      <defs>
        <marker
          id={marker}
          viewBox="0 0 10 10"
          refX="10"
          refY="5"
          markerWidth="6"
          markerHeight="6"
          orient="auto"
        >
          <path d="M0 0L10 5L0 10Z" />
        </marker>
      </defs>
      <path d={path} stroke="transparent" strokeWidth={hitWidth} />
      <path className="line" d={path} markerEnd={`url(#${marker})`} />
    </>
  );
}
