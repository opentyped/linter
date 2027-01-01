---
template: requirements
directory: domain/parsing/crates/pack
dependencies:
  files:
  - domain/parsing/package.wit
  directories:
  - domain/parsing/crates/pack
reviewed:
  domain/parsing/crates/pack: d80c9e710d275e60
  domain/parsing/package.wit: c25c4c54c31d083d
---
# Package reader contract

## What it is given

Sandboxed `package.wit` readers receive only supplied text. Ancestor manifests accompany a manifest nearest first when available. A workspace file stands alone. An alias file comes with its name. A compatibility check takes a requirement and an optional version.

## What it gives back

A manifest describes the package’s names, layout, dependencies, replacements and workspace relationships. Standalone workspaces describe membership, linking, offers and replacements. Alias files describe mappings, inherited settings and coverage.

Keep value lines for Python and Composer dependency locations. Compatibility is yes, no or unknown. Unsupported comparisons return unknown. Unsupported file operations explain the failure. Preserve all error causes outermost first so the host can add the path.

## Rules

- Use `Text::line_of` for locations in a package file. Strip one leading byte order mark before parsing or counting byte offsets. Count lines from one by line feeds. For `a\nb\n`, byte 2 is on line 2 and byte 4 or later is on line 3. Report each key’s own line.
- Require a nonempty JSON value. Strict JSON rejects comments, trailing commas, unquoted keys, single quotes, extended escapes, hexadecimal, leading plus, numbers such as `.5` and nonfinite numbers. JSONC adds only comments and trailing commas. Decode escapes, combining surrogate pairs. Duplicate keys keep the last value, line and position. Keys `c, d, c` enumerate as `d, c`.
- Traverse TOML by successive table keys. A missing key or non-table step yields no value. In both formats only strings yield text, only objects or tables have keys and only arrays have ordered items. Selecting strings from a mixed TOML array skips other items.
- Trim written versions and requirements. Missing or blank text supplies no value. Only the manager can classify a value as unknown.
- By default code uses the package name and sees only declared dependencies. Start with no version, parent, workspace, layout entries, dependencies or replacements.
- Preserve dependency source lines and reader order. Cargo and npm group by section. By default each uses its own name, is required from the registry and has no stated version constraint, purpose or inheritance. Distinguish runtime use from build, peer, development and indirect needs.
- Express paths with `/` relative to the declaring file’s directory unless an alias explicitly uses the extending file. Default alias settings cover everything below the file and supply no mappings, base, extensions or references.
- Include the workspace root by default before applying patterns in order. A leading `!` excludes. Later matches win. `*` matches one name and `**` spans levels. A manager can omit the implicit root, as Go does.
- By default, link compatible members, treat the empty offer list as complete and apply no workspace replacements. Member replacements affect only their declaring member unless the manager specifies wider reach. A replacement covers every version without a fit check unless qualified.

## No requirements

No shared YAML, XML, JSON5 extensions or dotted-key shorthand. Managers own version comparison. Packs neither write manifests nor consult the disk or network.
