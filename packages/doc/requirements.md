# Requirements: what a file of code says of itself

A rule says what it is from its own source, and so does the spec: the comment its file begins with.

## What it is given

**The text of a source file**, of which only its first lines matter. Nothing else: no disk, no clock, no setting.

## What it gives back

What the file says of itself, as text.

## Rules

It is the lines a file begins with that begin `//!`, the `//!` taken off and one space after it, any further
indentation kept, joined by line breaks. The first line that does not begin so ends it, an empty line too; what
comes after says nothing. `//! One.` / `//!` / `//!     two` / (empty) / `//! not this` says `One.`, an empty
line, `    two`. A file that does not begin so says nothing.
