# Interfaces

An interface names what several things can be asked, so that what asks is written once, for all of them. The best
are found, not designed: the same question is seen asked of several things, and given a name.

Go's `io.Reader` is the model: `Read(p []byte) (n int, err error)`. One method. A file, a network connection, a
gzip stream, a string, a hash being fed are all one; `io.Copy`, `bufio.Scanner`, `json.NewDecoder` are each written
once, and work for all of them, and for what nobody had thought of when they were written. "The bigger the
interface, the weaker the abstraction."

Well-known ones, before a new one:

- Go: `io.Reader`, `io.Writer`, `io.Closer` and their pairs; `fmt.Stringer` (`String() string`); `error`;
  `sort.Interface` (`Len`, `Less`, `Swap`); `http.Handler` (`ServeHTTP`); `context.Context`.
- Rust: `Iterator` (`next`), `IntoIterator`; `Display`, `Debug`; `From`/`Into`, `TryFrom`; `AsRef`, `Borrow`;
  `io::Read`, `io::Write`; `Default`, `Clone`; `Ord`, `Hash`; `FromStr`; `Deref`.
- TypeScript: a type is what it can be asked: an interface of one method is met by anything that has it.
  `Iterable`, `toString`, `toJSON`.
- Python: `__iter__`, `__len__`, `__str__`, context managers; `typing.Protocol` for one's own.

What the language has, a type should have where it is so. Each makes the type work where the language's own do,
with nothing new to learn:

- A type that holds a list, with an `iter()` of its own, or functions that loop over what it holds: it is
  `IntoIterator` (for `&T` too), and what walks it is an `Iterator`; then `for`, `map`, `filter` and `collect`
  take it. A function that gives back a `Vec` only to be looped over gives back an iterator.
- A function that makes a type into text, as `says`, `show`, `to_text`, or a `format!` of its fields written where it
  is shown: it is `Display` (`fmt::Display`, `String()` in Go, `__str__`, `toString`); then `{}` and `to_string`
  take it.
- A function that makes one type of another, as `of(x)`, `from_x`, `to_y`, `new(x)` that only wraps: it is `From`
  (or `TryFrom` where it can fail), and then `into()` and `?` take it; a function that reads a type from text is
  `FromStr`, and then `parse()` takes it.
- A type that is compared, sorted or a key by what it holds: `Ord`, `Hash`, `Eq`, derived where they can be. A type
  with one plain value to start from: `Default`. One whose text or path is asked for: `AsRef<str>`, `AsRef<Path>`.
  `Deref` only for a type that is what it wraps, as a list that is its items.

Go hard for them. Things that do the same for their callers are kin, whatever their names and shapes; what keeps
kin from one interface is mostly form, and form is changed to fit:

- Names: `read`, `load`, `parse`, `of` on five readers of five formats are one `read`.
- Shapes: one takes a path, another the text, a third a file: the interface takes what all can be given, and each
  gets there from it in its own place.
- Answers: one gives an `Option`, another a `Result`, a third panics: the interface says what can go wrong, once.
- Wrappers and lists: a list of them answers what each answers, so it is one too (a composite).

Only a different meaning keeps them apart. Then the code reads alike everywhere: who knows one of them knows all.

How one is found:

- The same question, asked of several things: methods of the same name and shape on several types, or functions
  that do the same to different types, each written again. `save` on `User`, `Order` and `Invoice`, each opening
  the same connection, is a `Saved` waiting to be named.
- The same work, written once per type, around a difference that is one method: a `match` over kinds that calls a
  different function for each, or a function copied with only the type changed. What differs is the method; the rest
  is written once against it.
- A function that takes a concrete type but uses only one or two of its methods: it wants an interface.
- Look across levels: a list, an item of it, and a part of the item may all answer the same question. When
  `Services`, `Service` and `Process` each have to write their log to a file, one interface of a method or two lets
  one function take any of them, or a list of them. It is the hardest to see, and worth the most.

What it must be, to be one:

- One meaning. The same name with two meanings is two things: `close` of a file and `close` of a dialog are not one
  `Closer`, even where the shapes agree. Say what the method means in one sentence, true of every one that has it.
- Small: one method where it can be, two or three at most. A large one is several, and each is asked for alone.
- Of what the caller needs, not of what the types have: the interface is written where it is used, for what that
  use asks. Take interfaces, give back concrete types.
- Named as the field names it: `Reader`, `Display`, `Iterator`; a verb with `-er` in Go, the capability in Rust.
- Worth it: at least two that have it now, and a caller that is written once because of it. One type and one caller
  is no interface, but a name more to read.
