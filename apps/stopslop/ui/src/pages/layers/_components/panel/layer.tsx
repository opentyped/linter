import type { Layout } from '../map/layout';
import type { Box } from '../map/tree';
import { List } from './list';

type Props = { layout: Layout; onSelect: (key: string) => void };

export function Layers({ layout, onSelect }: Props) {
  const { boxes, flows, up } = layout;
  const against = [...up].sort((a, b) => b.count - a.count);
  const uses = Map.groupBy(flows, (flow) => flow.from);
  return (
    <section>
      <p>
        Groups contain source files. Larger tiles represent longer files. Arrows point to
        dependencies.
      </p>
      {!!against.length && (
        <>
          <h3>References against layer order</h3>
          <List items={against} size={44}>
            {({ from, to, count }) => (
              <button
                onClick={() => {
                  onSelect(from.key);
                }}
              >
                <strong className="against">{from.name}</strong> uses {to.name} {count}×
              </button>
            )}
          </List>
        </>
      )}
      <h3>
        Groups <span>{boxes.length}</span>
      </h3>
      <List items={boxes} size={52}>
        {(box) => {
          const dependencies = uses.get(box)?.sort((a, b) => b.count - a.count) ?? [];
          return (
            <button
              style={{ paddingLeft: 8 + Math.min(box.depth - 1, 5) * 12 }}
              onClick={() => {
                onSelect(box.key);
              }}
            >
              <strong>{box.name}</strong> · {contents(box)}
              {!!dependencies.length && (
                <p>Uses {dependencies.map((flow) => flow.to.name).join(', ')}</p>
              )}
            </button>
          );
        }}
      </List>
    </section>
  );
}

const contents = ({ boxes, files }: Box) =>
  boxes.length ? `${boxes.length} parts, ${files.length} files` : `${files.length} files`;
