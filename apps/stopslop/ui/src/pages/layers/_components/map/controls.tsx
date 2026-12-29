import styled from '@emotion/styled';
import Add from '@mui/icons-material/Add';
import Center from '@mui/icons-material/CenterFocusStrong';
import Fit from '@mui/icons-material/FitScreen';
import List from '@mui/icons-material/FormatListBulleted';
import Remove from '@mui/icons-material/Remove';
import Button from '@mui/material/Button';
import IconButton from '@mui/material/IconButton';

const Strip = styled.div`
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
  padding: 5px 12px;
  border-top: 1px solid var(--line);
  background: var(--surface);
  color: var(--soft);
  font-size: 12px;
  [role='group'] {
    display: flex;
    align-items: center;
    margin-left: auto;
  }
  [role='group'] button {
    color: var(--soft);
    width: 34px;
    height: 34px;
  }
  output {
    min-width: 46px;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
  .guide {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-left: 8px;
  }
  i {
    display: inline-block;
    margin-right: 5px;
    vertical-align: middle;
    width: 14px;
    height: 2px;
    background: var(--ink);
  }
  .incoming {
    background: var(--focus);
  }
  .issue {
    height: 10px;
    border: 1.5px solid var(--critical);
    background: none;
  }
  @container (max-width: 810px) {
    .guide {
      display: none;
    }
  }
  @container (max-width: 400px) {
    padding-inline: 5px;
    gap: 2px;
    .MuiButton-startIcon,
    output {
      display: none;
    }
    button {
      min-width: 0;
    }
  }
`;

type Props = {
  onBrowse: () => void;
  browsing: boolean;
  zoom: (factor: number) => void;
  fit: () => void;
  center?: () => void;
  percent: number;
  issues: boolean;
};

export function Controls({ onBrowse, browsing, zoom, fit, center, percent, issues }: Props) {
  return (
    <Strip>
      <Button startIcon={<List />} aria-expanded={browsing} onClick={onBrowse}>
        Browse map
      </Button>
      <div className="guide">
        {center ? (
          <>
            <span>
              <i />
              Uses
            </span>
            <span>
              <i className="incoming" />
              Used by
            </span>
          </>
        ) : (
          <span>Select a file or group to trace dependencies</span>
        )}
        {issues && (
          <span>
            <i className="issue" />
            File with issues
          </span>
        )}
      </div>
      <div role="group" aria-label="Map controls">
        {center && (
          <IconButton title="Zoom to selection" onClick={center}>
            <Center fontSize="small" />
          </IconButton>
        )}
        <IconButton title="Fit map" onClick={fit}>
          <Fit fontSize="small" />
        </IconButton>
        <IconButton
          title="Zoom out"
          onClick={() => {
            zoom(1 / 1.4);
          }}
        >
          <Remove fontSize="small" />
        </IconButton>
        <output aria-label="Zoom" aria-live="off">
          {percent}%
        </output>
        <IconButton
          title="Zoom in"
          onClick={() => {
            zoom(1.4);
          }}
        >
          <Add fontSize="small" />
        </IconButton>
      </div>
    </Strip>
  );
}
