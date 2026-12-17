import { OrthographicView, type OrthographicViewState, type PickingInfo } from "@deck.gl/core";
import DeckGL from "@deck.gl/react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import type { Box } from "../../model/box";
import type { Cell, Layout } from "../../model/layout";
import type { File } from "../../model/repo";
import type { Theme } from "../../model/theme";
import { draw } from "./layers";

/** What is looked at: a file, a box, or all. */
export type Picked = { file: File | null; box: Box | null };

type Props = {
  layout: Layout;
  theme: Theme;
  wrong: ReadonlySet<string>;
  picked: Picked;
  onPick: (picked: Picked) => void;
};

const VIEW = new OrthographicView({ flipY: true });
const NOTHING: Picked = { file: null, box: null };

export function Map({ layout, theme, wrong, picked, onPick }: Props) {
  const stage = useRef<HTMLDivElement>(null);
  const [view, setView] = useState<OrthographicViewState>({ target: [0, 0], zoom: 0 });
  const [over, setOver] = useState<Picked>(NOTHING);

  const fit = useCallback(() => {
    if (stage.current) setView(whole(layout.root, stage.current.getBoundingClientRect()));
  }, [layout]);
  useEffect(() => {
    if (!stage.current) return;
    const watch = new ResizeObserver(fit);
    watch.observe(stage.current);
    return () => {
      watch.disconnect();
    };
  }, [fit]);

  // Names come and go with the zoom, in steps: a layer is not made anew for each frame.
  const zoom = typeof view.zoom === "number" ? Math.round(view.zoom * 5) / 5 : 0;
  const { file, box } = picked.file || picked.box ? picked : { file: null, box: over.box };
  const layers = useMemo(
    () => draw({ layout, theme, wrong, file, box, scale: 2 ** zoom }),
    [layout, theme, wrong, file, box, zoom],
  );
  return (
    <div ref={stage} className="map">
      <DeckGL
        views={VIEW}
        viewState={view}
        onViewStateChange={({ viewState }) => {
          setView(viewState);
        }}
        controller={{ doubleClickZoom: false }}
        layers={layers}
        onHover={(info) => {
          const now = what(info, layout);
          setOver((was) => (was.file === now.file && was.box === now.box ? was : now));
        }}
        onClick={(info) => {
          const { file, box } = what(info, layout);
          onPick({ file, box: file ? null : box });
        }}
        getCursor={({ isDragging }) => (isDragging ? "grabbing" : over.box ? "pointer" : "grab")}
        getTooltip={(info) => tip(what(info, layout))}
      />
    </div>
  );
}

/** The file under the pointer and the innermost box around it. */
function what({ layer, object }: PickingInfo, layout: Layout): Picked {
  if (layer?.id === "cells" && object) {
    const { file } = object as Cell;
    return { file, box: layout.boxes.findLast((box) => box.files.includes(file)) ?? null };
  }
  return { file: null, box: layer?.id.startsWith("fill") && object ? (object as Box) : null };
}

/** The view that has all of `root` in it. */
function whole({ x, y, w, h }: Box, { width, height }: DOMRect): OrthographicViewState {
  if (!w || !width) return { target: [0, 0], zoom: 0 };
  const scale = Math.min((width - 40) / w, (height - 40) / h);
  const zoom = Math.min(Math.log2(scale), 1);
  return { target: [x + w / 2, y + h / 2], zoom, minZoom: -12, maxZoom: 5 };
}

function tip({ file, box }: Picked) {
  if (!file && !box) return null;
  const text = file
    ? `${file.path}\n${file.lines.toLocaleString()} lines, uses ${file.uses.length}, used by ${file.usedBy.length}`
    : `${box?.name ?? ""}\n${box?.files.length ?? 0} files`;
  return { text, className: "tip", style: {} };
}
