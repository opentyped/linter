# Names

- Short. A long name of a type is a sign: demand a short one.
- A name of several words is a namespace that is missing, or a wrong name. Fix the namespace first: `exchange.Pair`,
  not `ExchangePair`; `book.Shelf`, not `book.BookShelf`.
- A prefix only where the namespace is too full to tell things apart. Otherwise the package is the prefix.
- An entity and its list go together: `book.Book` and `book.Books`, `Service` and `Services`.
- A type that wraps a map is named by what it holds, with `Map`: `BookMap`, `MemberMap`, `ArityMap`. It is the one
  name of two words that is right: the suffix says how it is asked, by a key. A list is a plural; a map is a `Map`.
- A namespace is made for several entities that live together. One type alone is no reason for one.
- The same convention everywhere. On a list: `find_*` gives a list, empty when there is nothing;
  `get_*` gives one, and fails when there is none. `Books.find_by_author` and `Books.get_by_id`.

Files:

- A file is named for an organ or for an action. An organ is a thing: `book.rs`, `book.go`, `book.ts`. An action is
  something done: `reduce`, `add`, `create`.
- No `utils`, `helpers`, `common`, `misc`: they are code that was never classified.
