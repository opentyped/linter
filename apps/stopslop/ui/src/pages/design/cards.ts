import styled from '@emotion/styled';

export const MapFrame = styled.div`
  --wire: light-dark(#8496b3, #75859e);
  position: relative;
  width: 100%;
  height: 100%;
  & > svg {
    display: block;
    pointer-events: none;
  }
  & > svg > path {
    stroke: var(--wire);
    stroke-width: 1.55px;
    fill: none;
    &[data-active='true'] {
      stroke: var(--accent);
      stroke-width: 2.2px;
    }
  }
  a:is(.entity, .relation) {
    display: flex;
    text-decoration: none;
    color: var(--ink);
    position: absolute;
    inset: auto;
    transform: translate(-50%, -50%);
    transition:
      box-shadow 0.12s,
      border-color 0.12s;
    &:focus-visible {
      z-index: 2;
    }
  }
  .entity {
    --hue: light-dark(#1c56c7, #8cb8fc);
    &[data-color='1'] {
      --hue: light-dark(#097366, #62d9c4);
    }
    &[data-color='2'] {
      --hue: light-dark(#7d439f, #cda4ff);
    }
    &[data-color='3'] {
      --hue: light-dark(#8e530e, #fbc77e);
    }
    &[data-color='4'] {
      --hue: light-dark(#206b95, #90d3fd);
    }
    &[data-color='5'] {
      --hue: light-dark(#a23860, #f0a0c8);
    }
    padding: 9px 11px;
    gap: 3px;
    flex-direction: column;
    justify-content: center;
    border-radius: 9px;
    background: var(--surface);
    border: 1px solid color-mix(in srgb, var(--hue) 27%, var(--line));
    box-shadow:
      0 2px 6px #15243b0a,
      0 1px 2px #15243b08;
    small {
      display: flex;
      align-items: center;
      gap: 4px;
      font-weight: 600;
      font-size: 12px;
      line-height: 16px;
      color: var(--hue);
    }
    svg {
      font-size: 15px;
    }
    small b {
      font-weight: inherit;
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
    }
    b + svg {
      margin-left: auto;
    }
    strong,
    span {
      display: -webkit-box;
      -webkit-box-orient: vertical;
      -webkit-line-clamp: 2;
      overflow: hidden;
    }
    strong {
      font-weight: 650;
      font-size: 15px;
      line-height: 18px;
      letter-spacing: -0.2px;
      text-wrap: balance;
    }
    span {
      font-size: 12px;
      line-height: 15px;
      color: var(--soft);
    }
  }
  &[data-compact='true'] .entity {
    padding: 6px 8px;
    gap: 2px;
    span {
      display: none;
    }
  }
  [data-active='true'] .entity {
    border-color: var(--hue);
  }
  .entity:is(:hover, [aria-current]) {
    background: color-mix(in srgb, var(--hue) 6%, var(--surface));
    box-shadow:
      0 0 0 1.5px var(--hue),
      0 4px 12px #25385414;
    border-color: var(--surface);
  }
  &[data-dense='true'] {
    .entity {
      flex-direction: row;
      align-items: center;
      justify-content: flex-start;
      gap: 8px;
      padding: 2px 8px;
      border-left: 4px solid var(--hue);
      border-radius: 6px;
      background: color-mix(in srgb, var(--hue) 6%, var(--surface));
      small {
        position: absolute;
        right: 3px;
        top: -9px;
        background: var(--surface);
      }
      strong {
        font-size: 15px;
        line-height: 16px;
        overflow-wrap: anywhere;
      }
      em {
        position: absolute;
        top: 100%;
        left: 3px;
        max-width: 100%;
        overflow: hidden;
        white-space: nowrap;
        text-overflow: ellipsis;
        padding: 0 4px;
        background: var(--surface);
        color: var(--accent);
        font-style: normal;
        font-weight: 600;
        font-size: 13px;
        line-height: 18px;
        z-index: 1;
      }
    }
    > svg a {
      pointer-events: stroke;
      cursor: pointer;
      fill: none;
      stroke: var(--wire);
      stroke-width: 1.6;
      stroke-linejoin: round;
      opacity: 0.34;
    }
    &[data-tracing='true'] {
      svg a {
        opacity: 0.05;
      }
      svg a[data-active='true'] {
        stroke: var(--accent);
        stroke-width: 3;
        opacity: 1;
      }
      [data-active='false'] .entity {
        opacity: 0.4;
      }
      [data-active='true'] .entity {
        border-color: var(--accent);
      }
      .entity:is(:hover, :focus-visible, [aria-current]) {
        background: var(--accent);
        color: var(--surface);
      }
    }
  }
  .relation {
    width: max-content;
    padding: 3px 6px;
    gap: 3px;
    font-size: 13px;
    line-height: 17px;
    border-radius: 5px;
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--line);
    color: var(--ink);
    font-weight: 600;
    align-items: center;
    justify-content: center;
    white-space: nowrap;
    svg {
      flex: none;
      font-size: 14px;
    }
    span,
    small {
      overflow: hidden;
      text-overflow: ellipsis;
    }
    small {
      display: block;
      font-size: 12px;
      font-weight: 500;
      line-height: 16px;
    }
  }
  [data-active='true'] .relation {
    color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  .relation[data-tone='required'],
  .relation[data-tone='proposal'] {
    color: var(--warn);
  }
  .relation[data-tone='negative'],
  .relation[data-tone='prohibited'] {
    color: var(--negative);
  }
  .relation:is(:hover, [aria-current]) {
    color: var(--surface);
    background: var(--accent);
  }
`;
