import styled from '@emotion/styled';

const primary = 'light-dark(#905400, #ffca79)';

export const Legend = styled.section`
  white-space: nowrap;
  b {
    color: ${primary};
  }
  i {
    width: 22px;
    margin-left: 6px;
    border-top: 2px solid var(--accent);
    &.dashed {
      border-top: 2px dashed var(--dashed-link);
    }
  }
`;

export const Diagram = styled.div`
  position: relative;
  flex: none;
  &[data-dense='true'] {
    .entity strong {
      white-space: nowrap;
      text-overflow: ellipsis;
    }
    .relation[data-active='false'] {
      opacity: 0.32;
    }
    &[data-tracing='true'] .relation[data-active='false'] {
      opacity: 0.08;
    }
  }
  .relation {
    color: var(--accent);
    cursor: pointer;
    fill: none;
    .line {
      stroke: currentColor;
      stroke-width: 1.8;
    }
    &[data-dashed='true'] {
      color: var(--dashed-link);
      .line {
        stroke-dasharray: 6 4;
      }
    }
    rect {
      fill: var(--plane);
    }
    text {
      fill: currentColor;
      font: 600 12px var(--mono);
      text-rendering: geometricPrecision;
    }
    &:is(:hover, :focus-visible) .line {
      stroke-width: 2.8;
    }
    &:is([data-active='true'], [aria-current]) {
      .line {
        stroke-width: 2.8;
      }
      rect {
        fill: currentColor;
      }
      text {
        fill: var(--surface);
      }
    }
  }
  .entity {
    position: absolute;
    transform: translate(-50%, -50%);
    text-decoration: none;
    color: var(--ink);
    background: var(--surface);
    border: 1px solid color-mix(in srgb, var(--accent) 24%, var(--line));
    border-radius: 9px;
    box-shadow: 0 2px 6px #15243b0c;
    overflow: hidden;
    strong {
      display: block;
      background: color-mix(in srgb, var(--accent) 7%, var(--surface));
      border-bottom: 1px solid var(--line);
      padding: 6px 10px;
      margin-bottom: 4px;
      overflow: hidden;
      font: 650 15px/20px var(--mono);
      letter-spacing: -0.3px;
      word-break: break-all;
    }
    span,
    small {
      display: flex;
      align-items: center;
      gap: 3px;
    }
    span {
      padding-inline: 10px;
      height: 22px;
      gap: 6px;
      &[data-active='true'] {
        background: var(--selected);
      }
    }
    small {
      min-width: 31px;
    }
    b {
      font-size: 10px;
      line-height: 16px;
      color: var(--accent);
      background: color-mix(in srgb, currentColor 9%, transparent);
      padding: 0 4px;
      border-radius: 4px;
      &.primary {
        color: ${primary};
      }
      &.dashed {
        color: var(--dashed-link);
      }
    }
    code,
    em {
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    code {
      font-size: 13px;
    }
    em {
      display: block;
      color: var(--soft);
      padding: 2px 10px;
      font-size: 12px;
      line-height: 16px;
      font-style: normal;
    }
    &[data-active='true'] {
      border-color: var(--accent);
    }
    &:is(:hover, :focus-visible) {
      border-color: var(--accent);
      box-shadow: 0 0 0 2px var(--selected);
    }
    &[aria-current] {
      z-index: 1;
      box-shadow: 0 0 0 2px var(--accent);
      strong {
        background: var(--accent);
        color: var(--surface);
      }
    }
  }
`;
