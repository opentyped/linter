# Python

- A package with a `pyproject.toml` is a border; within one, its top folders are, held by `uses`.
- What runs when a module is imported runs for everybody: start things in an entrypoint.
- `__init__.py` says what a package offers, and does nothing else.
- Circles between modules show only when they run: `cycles "files"` finds them before.
