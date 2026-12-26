# Failure cases to probe

- Interrupt consecutive writes. Check for partial updates, held locks and open handles.
- Reorder calls and overlap writers. Repeat with empty input or missing files.
- Look for defaults that hide failures and background errors that never reach the caller.
- Trace untrusted input into commands, paths, queries and rendered pages.
- Check what bounds each queue, cache, whole-file read and repeated scan. For loops, identify
  what advances on every path and when iteration stops.
