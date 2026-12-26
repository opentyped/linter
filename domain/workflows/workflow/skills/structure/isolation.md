# When to split a component

- Keep a short private step with its sole caller. Look for a separate component when several
  callers pass the same arguments together or handle the same failures.
- Move the data and operations together. A cursor can track and advance a position within text.
- Give a fresh reader only the public contract. Ask them to predict valid call orders,
  results and early exits. Identify any answer that requires reading the implementation.
