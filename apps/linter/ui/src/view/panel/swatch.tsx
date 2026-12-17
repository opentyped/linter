import { paint } from "../../model/theme";

/** The color of a line or a layer, beside its name. */
export function Swatch({ hue }: { hue: string }) {
  return <i className="swatch" style={{ background: paint(hue) }} />;
}
