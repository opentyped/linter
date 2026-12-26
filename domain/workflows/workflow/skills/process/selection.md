# When to add a dependency

- Try the standard library, project code and installed packages first.
- Run the same cases against each candidate, including the current implementation.
- Compare code removed, guarantees lost, compatibility, maintenance and switching costs.
  Reject a replacement if it drops a required case.
