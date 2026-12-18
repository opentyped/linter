import type { File, Repo } from "../../model/repo";
import { Files } from "./file";

type Props = { repo: Repo; query: string; onSelect: (file: File | null) => void };

/** The files whose path has every word of `query`. */
export function Search({ repo, query, onSelect }: Props) {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const found = repo.files.filter(({ path }) => {
    const text = path.toLowerCase();
    return words.every((word) => text.includes(word));
  });
  return (
    <section className="fill">
      <h2>{found.length.toLocaleString()} files</h2>
      <Files files={found} onSelect={onSelect} />
    </section>
  );
}
