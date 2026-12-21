# Ports

Whatever code does that is not its own subject, it does through the narrowest contract the field's giants already
agree on; which implementation stands behind the contract is chosen once, where the program starts; and whatever is
added around it is a decorator of the same contract. A shop's code is about orders and payments, not about where a
cover image is kept: it says `images.get(key)`, and whether that is a folder, a bucket or memory is decided where the
program starts.

The test is the one of good architecture: a backend or a behaviour is added or taken away, and no line of the domain
changes. Where one would, the contract is wrong: too wide, or speaking of one implementation.

What a capability is:

- A verb on a resource the domain does not own: keep bytes and get them back, fetch from elsewhere, look up by a key,
  publish and wait for what is published, put work in a queue, remember an answer, read a stream.
- It shows in what the code takes from outside: the file system, the network, a client of a service, a cache, a
  database driver, a channel; and in the domain's own types that wrap them.

Its contract is named by its standard, not by an implementation: bytes by a key are an object store (S3's get, put,
head, delete and list); a stream is a reader (`io.Reader`); a value by a key is a key-value store; rows are SQL;
messages by a subject are publish and subscribe (NATS's). The narrowest is the right one: the operations the domain
calls, each with a caller, seldom more than five. Where the domain needs what no standard has, a rename, a permission,
a path, it is either leaning on one implementation, and is narrowed, or it needs the next standard up.

What implements it is a library first. A giant's library that carries the contract with several backends, one of
them in memory for tests, is taken as it is: nothing is built, and what was the domain's chore is now someone
else's. A contract is written in the repository only where no such library is, and then as plainly as `io.Reader`:
the fewest operations, each a verb, none naming a backend.

Which implementation is used is decided once, where the program starts, and the domain is handed the contract and
never names a backend. How it is decided is the program's: often from its configuration, and an address is one plain
way to say both the backend and where it is, `file:///var/shop/images`, `s3://host/images`, `memory://`,
`sqlite://shop.db`, `postgres://host/shop`, `nats://host`; a program may as well pick one in its code, or by its
platform. A well-known thing is an adapter unless the project says otherwise.

What is added around a capability is a decorator: something that takes the contract and gives the same contract.
A local cache in front of a remote store, a check of what was fetched against its digest, a retry, a time limit, a
count. Each is one behaviour; they stack where the program starts, in the order said there, and each can be taken
away alone. A behaviour written inside the domain, or inside one adapter, is a decorator not yet found.

What this is not:

- A framework. A contract is made for a capability the code uses today, with the operations it calls today; its
  growth is shown by the standard it borrows, not by guesses.
- A wrapper of a library for the wrapper's sake. Where the library's own contract is narrow enough, the domain uses
  it as it is.
- The domain's own subject. An order is not an adapter: the shop's rules stay in the shop.
