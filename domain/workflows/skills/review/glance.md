# At a glance

A path is read before the code is: `shop/order/line.rs` is a promise of what is inside, and a reader who knows the
field acts on it. Where the promise is wrong, every reader is misled once, and the code is read to find out.

The path is read whole, as a URL is: from the top of the repository down to the file, `domain/sales/crates/shop/src/
order/line.rs`, and in the code as it is written where it is used, `shop::order::Line`. Each must make sense at the
first look, as one address of one thing.

Every part of a path is a sub-concept of the part before it, in the parent's own words. A concept known to the field
brings its own vocabulary, and a child is one of its words, in one of four ways:

- a part of it: a catalog has records; an order has lines;
- a kind of it: a card catalog is a catalog; a refund is a payment;
- what is done with it, in its field's word: a catalog is searched; an order is paid;
- what it gives: a search gives hits; a payment gives a receipt.

A child that is none of these comes from another world, and the reader has to invent the bridge: `catalog/answer`
joins a library's catalog to a conversation, though nobody says a catalog has answers; `catalog/search` and
`catalog/hit` need no bridge. Where the word comes from shows where it belongs: question and answer, request and
reply are how a caller talks to the program, words of its surface, and live in the app that speaks them; inside the
domain a thing is named for what it does, not for who calls it.

The first part of a package, its name, has no parent in the code to be a sub-concept of: it is the parent, and
names a field, a body of knowledge with words of its own, large enough to hold many children. A name that is itself
a word of some field, `header` for the first lines of an HTTP message, is the child of a package nobody named.

A directory is a namespace for the parts of one concept, and it earns its place by holding parts: two or more. A
directory with one file is classed, in this order, and the first that holds decides where the file goes:

1. Generic: it knows nothing of the domain. It goes to a library, or to a generic package, as the generic skill says.
2. A copy: the same concept is already declared elsewhere, in another package or a library. Its callers use that one.
3. The parent again: what it holds is the parent's own, split off. It goes back into the parent.
4. A part only its parent uses: it goes into the parent's file, which may hold the parts its type is made of.
5. Used beyond its parent: then it is no part of the parent. It goes beside it, or to those who use it.

That it will grow is shown, not said: the next parts its concept holds that this code will need, each fitting under
it. What cannot be shown so is a part only its parent uses.

A path that reads well:

- Reads as a phrase, from the outside in, and the phrase is true: `shop/order/line.rs` is a line of an order of the
  shop. Each part narrows what the one before it says; none repeats it, and none says something else.
- Says what it holds, as a noun of the field: `order`, `cart`, `invoice`. A file in it is one thing of that: a
  `line` in `order`. An action is a verb only where the file is that action: `checkout.rs`.
- Is guessed right: one who has not opened it says what is in it, and is right. What would surprise them is in the
  wrong place, or the path says too little.

What reads badly:

- A part that names a kind of code, not a thing: `model`, `types`, `primitives`, `values`, `core`, `base`, `common`.
  It says how the code was sorted, not what it is about.
- A part that is true of one thing in it, and taken for all: a module `price` that also holds a currency, a date and an
  id, because the price was the first of them.
- A word with two meanings in one path, or one thing under two words in two paths: `order` for a purchase and for a
  sorting; `customer`, `client` and `buyer` for one person.
- A name that only the code explains: an adjective or a manner used as a noun, a `Pending`, a `Rest`, a `Done`. If
  the reader needs the code to know what it is, the name has not said it.
- A thing put where it was made, not where it is used: the words a search cuts from a text, kept with names because
  names are cut too. What a thing is for is told by who uses it; it lives with them.
- A part repeated as a prefix below it: `order/order_line.rs`, `cart::CartItem`.

A way to fix it is a path that would have been guessed right, and it is said with the finding: where it goes, what it
is called, and what goes with it.
