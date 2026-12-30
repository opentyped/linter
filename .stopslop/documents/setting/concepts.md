---
template: concepts
directory: domain/linting/crates/setting
dependencies:
  directories:
    - domain/linting/crates/setting
reviewed:
  domain/linting/crates/setting: 344c29b2da9eb065
---
# Spec directives and their values

## Entities

| Entity | Definition | Parts |
| --- | --- | --- |
| `Float` | A finite 64-bit number written with a decimal point. | — |
| `Value` | A single argument or property value expressed as text, a signed 64-bit integer, a float or a boolean. | `Float` |
| `Arguments` | A directive’s positional values in order, with one read mark for the whole list. | `Value` |
| `Property` | The value under one key, with its own read mark. | `Value` |
| `PropertyMap` | A directive’s properties in key order, one per key. | `Property` |
| `Setting` | One named directive with arguments, properties and a block of child directives in source order. | `Arguments`, `PropertyMap` |
| `Fault` | One invalid, missing or unread input to a directive. | `Value` |
| `Refusal` | A directive’s name paired with the fault in its input. | `Fault` |
