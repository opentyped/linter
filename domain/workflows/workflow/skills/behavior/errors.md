# Distinguishing failure from absence

- During name resolution, continue after a local miss. Stop on an unknown result and explain why.
  Return candidates for ambiguity. Mark references outside the project as external.
- Never turn a failed search into zero matches.
- Preserve the cause and affected item. Map invalid input, absence, conflict, denial, unavailable
  services, I/O and unexpected failures to messages or status codes once per interface.
