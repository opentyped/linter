type Props = { title: string; onClose: () => void };

/** What a panel is about, and the way out of it. */
export function Head({ title, onClose }: Props) {
  return (
    <div className="title">
      <h2>{title}</h2>
      <button onClick={onClose}>Close</button>
    </div>
  );
}
