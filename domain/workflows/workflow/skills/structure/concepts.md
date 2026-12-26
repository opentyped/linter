# When a concept deserves its own type

- State the rule only this type enforces. If it merely bundles borrowed inputs for one calculation,
  use a function.
- Separate identity from location. One class declared across three files remains one class.
- Split fields that change independently unless one rule constrains both.
- When two implementations answer the same question, look for the missing owner of that operation
  before extracting shared helpers.
