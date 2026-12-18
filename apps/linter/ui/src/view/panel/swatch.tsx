import { paint } from "../../repo/theme";

/** The color of a line or a layer, beside its name. */
export function Swatch({ hue }: { hue: string }) {
  return <i className="swatch" style={{ background: paint(hue) }} />;
}
