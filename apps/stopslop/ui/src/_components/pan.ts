import { select } from 'd3-selection';
import { type D3ZoomEvent, zoom } from 'd3-zoom';

export function panZoom<T extends HTMLElement>(
  node: T,
  draw: (event: D3ZoomEvent<T, unknown>) => void,
) {
  const pan = zoom<T, unknown>().clickDistance(3).on('zoom', draw);
  const surface = select(node).call(pan).on('dblclick.zoom', null);
  return {
    surface,
    pan,
    detach: () => {
      surface.on('.zoom', null);
      pan.on('zoom', null);
    },
  };
}
