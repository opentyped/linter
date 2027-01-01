import { zoomIdentity, zoomTransform } from 'd3-zoom';

import { panZoom } from '@/_components/pan';

export const maxScale = 4;
type Size = { width: number; height: number };

export function viewport(
  pane: HTMLDivElement,
  drawing: HTMLDivElement,
  update: (k: number) => void,
) {
  let automatic = true;
  let home = zoomIdentity;
  const { surface, pan, detach } = panZoom(pane, ({ transform, sourceEvent }) => {
    if (sourceEvent) automatic = false;
    const { x, y, k } = transform;
    drawing.style.setProperty('--diagram-scale', String(k));
    drawing.style.transform = `translate(${x}px, ${y}px) scale(${k})`;
    update(k);
  });

  function fit() {
    automatic = true;
    pan.transform(surface, home);
  }

  function center(target: Element) {
    const area = pane.getBoundingClientRect();
    const box = target.getBoundingClientRect();
    const dx = area.left - box.left + (area.width - box.width) / 2;
    const dy = area.top - box.top + (area.height - box.height) / 2;
    const { k } = zoomTransform(pane);
    pan.translateBy(surface, dx / k, dy / k);
  }

  function resize(size: Size, minimum: number, scale: number) {
    const x = (pane.clientWidth - size.width * scale) / 2;
    const y = (pane.clientHeight - size.height * scale) / 2;
    home = zoomIdentity.translate(x, y).scale(scale);
    pan.scaleExtent([minimum, maxScale]);
    if (automatic) fit();
  }

  return {
    fit,
    resize,
    reveal(target?: Element) {
      if (automatic) return;
      const current = target ?? drawing.querySelector('[aria-current]');
      if (current) center(current);
    },
    scale(factor: number) {
      automatic = false;
      pan.scaleBy(surface, factor);
    },
    move(x: number, y: number) {
      automatic = false;
      const { k } = zoomTransform(pane);
      pan.translateBy(surface, x / k, y / k);
    },
    detach,
  };
}
