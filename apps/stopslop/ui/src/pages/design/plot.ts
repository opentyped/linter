import styled from '@emotion/styled';

export const Column = styled.div`
  --wire: light-dark(#98aac5, #677c9a);
  --gap: clamp(26px, 3vw, 58px);
  display: grid;
  grid-template-columns: minmax(0, 1fr) var(--gap) minmax(0, 1fr) var(--gap) minmax(0, 1fr);
  grid-auto-rows: minmax(0, 1fr);
  text-align: center;
  align-items: center;
  min-width: 0;
  flex: 1;
  padding: 12px 18px;
  & + & {
    border-left: 1px dashed var(--line);
  }
  > svg {
    align-self: stretch;
    min-width: 0;
    min-height: 0;
    width: 100%;
    overflow: visible;
    pointer-events: none;
    color: var(--wire);
    g[data-active='true'] {
      color: var(--verb);
    }
    path {
      stroke: currentColor;
      stroke-width: 1.6;
      vector-effect: non-scaling-stroke;
      fill: none;
    }
    polygon {
      fill: currentColor;
    }
  }
  .note {
    position: absolute;
    top: -5px;
    right: -4px;
    background: var(--surface);
    border-radius: 3px;
    font-size: 15px;
    color: var(--accent);
  }
  .predicate {
    position: relative;
    min-width: 0;
  }
  .term-note {
    display: grid;
    place-items: center;
    position: absolute;
    top: -9px;
    left: -9px;
    width: 24px;
    height: 24px;
  }
  .term-note .note {
    position: static;
  }
  .noun {
    --tint: var(--accent);
    min-width: 0;
  }
  .noun a,
  .noun button,
  .verb {
    width: 100%;
    min-width: 0;
    min-height: 38px;
    max-height: 48px;
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 3px;
    position: relative;
    padding: 5px 8px;
    color: var(--ink);
    background: var(--surface);
    border: 1px solid color-mix(in srgb, var(--tint) 27%, var(--line));
    box-shadow:
      0 2px 3px #162b4c08,
      0 5px 12px #162b4c06;
    font: inherit;
    font-weight: 600;
    line-height: 1.3;
    border-radius: 9px;
    text-decoration: none;
    cursor: pointer;
    span {
      overflow-wrap: anywhere;
      display: -webkit-box;
      -webkit-box-orient: vertical;
      -webkit-line-clamp: 2;
      overflow: hidden;
    }
    small {
      display: flex;
      align-items: center;
      gap: 3px;
      max-width: 100%;
      white-space: nowrap;
      overflow: hidden;
      color: var(--tint);
      font-size: 11px;
      font-weight: 550;
      svg {
        font-size: 14px;
        color: var(--warn);
      }
    }
    &:hover,
    &:focus-visible {
      border-color: var(--tint);
      text-decoration: none;
      box-shadow: 0 0 0 3px color-mix(in srgb, var(--tint) 12%, transparent);
    }
  }
  .noun a::before,
  .noun button::before {
    content: '';
    position: absolute;
    inset-inline-start: -1px;
    top: 28%;
    height: 44%;
    width: 3px;
    border-radius: 2px;
    background: var(--accent);
  }
  .verb {
    --tint: var(--verb);

    color: var(--tint);
    background: color-mix(in srgb, var(--tint) 6%, var(--surface));
    border-radius: 22px;
    &[data-tone='proposal'] {
      border-style: dashed;
    }
  }
  [data-tone='proposal'] {
    --tint: var(--warn);
  }
  [data-tone='negative'],
  [data-tone='prohibited'] {
    --tint: var(--negative);
  }
  .noun[data-focus='true'] > *,
  .verb[aria-current] {
    border-color: var(--tint);
    box-shadow: 0 0 0 4px color-mix(in srgb, var(--tint) 12%, transparent);
    background: color-mix(in srgb, var(--tint) 11%, var(--surface));
  }
  @container (max-width: 490px) {
    --gap: 19px;
    padding: 4px 8px;
    .noun a,
    .noun button,
    .verb {
      padding: 2px 3px;
      gap: 1px;
      min-height: 28px;
      max-height: 34px;
      font-size: 12px;
      line-height: 1.15;
      small {
        font-size: 9px;
      }
    }
  }
`;
