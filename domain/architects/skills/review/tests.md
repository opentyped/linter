# Tests

A test is code: it is kept, read and changed with what it tests, and costs as any code does. It is worth what it
proves about what the program does for those who use it. Most of that is proved from the outside: a request goes
into the program the way a user's does, the answer comes out, and the answer is checked.

Tests are of three kinds, and are weighed in this order:

- End to end: the program is driven through one of its entrypoints, a command, an endpoint, a tool, in its own
  process. A shop's test builds a request for an order, sends it through the shop's router, and reads the response;
  the router never listens on a port, and its store is `memory://`. It catches the models on the way, which is why
  a broad test is worth more than a narrow one.
- Unit: one function or type, alone. By default there is none: a test of one method is left out, and a broad test
  stands for it. One is written only where the code branches a great deal, or where much depends on it, and a broad
  test would not reach each case. A unit test of plain code a broad test already passes through is weight, not
  safety: it is taken away.
- Against a real driver: where the driver is what must hold. A database is the usual one: a test runs against a
  real database, each test in a transaction it begins and rolls back, so it leaves nothing and runs alone. No
  repository layer is made only so that a test can swap the database for another: two implementations kept for
  the tests' sake cost more than the real one does. Where the code already reaches its data through a contract
  with another driver, that driver may stand in; it is seldom worth making one. Elsewhere the test driver stands
  in: a bus in memory, not a real broker; a store in memory, not a bucket.

Every test is deterministic and leaves nothing behind: no real disk outside a place it removes, no network, no port,
no clock or chance it does not set, no order between tests that matters. Run a thousand times, it answers the same.

That is what ports are for. Each capability the program uses goes through a narrow contract with a driver for tests,
and the program's entrypoint is given the test drivers where the program starts. A test that must touch the disk, the
network or a real service shows a capability with no such contract: that is the finding, not the test.

What makes a test weak:

- It checks what the code does, not what it must: the calls made inside, not the answer that comes out.
- It is narrow where a broad one would prove more, and so many narrow tests stand where one broad test would do.
- It depends on what is outside it: a file left by another test, the time of day, the network, the machine.
- It proves a case nobody asked for, or misses the one a requirement names.
