# When implementations can share an interface

- Compare partial results, exhaustion and errors as well as inputs. Identify caller branches
  that would disappear.
- Check across levels. A service and a group of services can both write logs to the same destination.
- Before defining an interface, check Go's `io.Reader`, Python's iteration protocol or TypeScript's
  `Iterable` where applicable.
- In Rust, check `Iterator` and `IntoIterator` for traversal, `Display` for formatting, `From`,
  `TryFrom` and `FromStr` for conversion, and `AsRef` or `Borrow` for borrowed access.
