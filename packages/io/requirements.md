# Requirements: io

What Rust's `std::io` and Go's `io` would have, and have not, for what a program writes and reads. A program that
prints an answer asks it: its reader may go away before it is all written, and that is no failure.

## What it is given

A writer, any that takes bytes, and the text of a line.

## What it gives back

Whether the line was written and is still read; the failure, when there is one that is not the reader's going.

## Rules

**A line.** The text is written without the blanks it ends in, and then the end of a line, so that a text that ends
its own line is not followed by an empty one. A writer whose reader went away (`ErrorKind::BrokenPipe`, as `| head`
leaves it) has written nothing more and is told so, without an error: who writes stops. Any other failure (a full
disk under `> file`, a closed device) is the error it is, and the caller answers it.

## No requirements

No standard output: which writer is the caller's, and printing is an app's. No reading yet.
