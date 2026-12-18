# Requirements: what is downloaded

It says what a file fetched from the network must be: its SHA-256. The source of the code, the spec's lock, the
architecture and the index ask it.

## What it is given

- Bytes, or a SHA-256 written as hex.

## What it gives back

1. **A SHA-256**: that of any bytes; read from 64 hex digits; written as them, in lower case.

## The rules it keeps

**A SHA-256** is 64 hex digits, or refused. It is read in either case, and written in lower case, as `sha256sum`
writes it. Serialized, it is its digits as written, and only those are read back.

## What is not required

- Any hash but SHA-256: nobody names one.
