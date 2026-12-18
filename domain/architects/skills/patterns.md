# Patterns

A pattern is the answer to one problem. Find the problem in the code first: the pattern follows from it. Where the
problem is not there, the pattern is one more thing to understand, and is no gain. The list is that of
[Design Patterns for Humans](https://github.com/nilbuild/design-patterns-for-humans) (CC BY 4.0), said here as what
to look for.

## How things are made

- **Simple factory**: who needs a thing builds it by hand, the same way in several places. One function makes it.
- **Factory method**: a type does its work alike, and only what it makes differs between its kinds. Each kind says
  what it makes; the work stays in one place.
- **Abstract factory**: things that have to fit together are made in sets, and a set is chosen in many places. One
  maker for each set.
- **Builder**: a constructor with many arguments, several of them optional, or many constructors for the variants.
  Build it in steps, each named.
- **Prototype**: a new thing is made by setting up what an existing one already has. Copy it, and change what differs.
- **Singleton**: there must be exactly one, and that is a rule of the field. Where it is only handy it is a global
  in disguise: pass the one thing in instead.

## How things are put together

- **Adapter**: what is wanted and what is there do the same thing behind different shapes, and the shapes are fitted
  at every call. One type fits them, once.
- **Bridge**: kinds multiply in two directions, as every shape in every colour. Two lists that are joined, not one of
  every pair.
- **Composite**: a whole and its parts are asked the same questions, and the code asks differently whether it holds
  one or many. Both answer alike.
- **Decorator**: something is added to a thing in several combinations: a type for each combination, or flags inside
  one. Wrappers, each adding one, put together as needed.
- **Facade**: who uses a part has to know many of its pieces, and calls them in the same order each time. One door
  for that use.
- **Flyweight**: very many things carry the same data, each its own copy. They share what is the same.
- **Proxy**: what is done before or after reaching a thing (checking, waiting, counting, fetching) is repeated at
  every call. One stand-in does it, and has the same shape.

## How things work together

- **Chain of responsibility**: a list of `if`s, each trying one way to handle a request, and handing it on when it
  cannot. Each way is a link; the order is a list.
- **Command**: what is to be done is decided in one place and done in another, later, again, or undone. The action is
  a value.
- **Iterator**: who goes through a collection knows how it is stored. The collection gives its elements, one by one.
- **Mediator**: many things call each other, and each knows the others. One knows them all, and they know only it.
- **Memento**: state is saved and put back by who should not know what is in it. The thing gives a closed record of
  itself, and takes it back.
- **Observer**: who changes something calls by hand each one that has to know. Those that have to know say so, and are
  told.
- **Visitor**: a set of kinds is fixed, but what is done with them grows, and each new operation is spread over all
  kinds. Each operation is one type that visits all of them.
- **Strategy**: one step of the work differs by situation, chosen with an `if` or a `match` deep inside it. The step is
  passed in.
- **State**: a thing behaves differently by what state it is in, and each function matches on that state. Each state
  is a type with its own behaviour.
- **Template method**: several pieces of work have the same steps in the same order, and differ in some steps. The
  order is written once, and each says only its own steps.

## What is no fault

- A `match` over a closed set of kinds that does not grow. That is what it is for.
- A pattern missing where the problem is not: two kinds do not need a factory.
- Code that solves the problem in the language's own way: a closure is a strategy, a trait object a bridge, an
  iterator in the standard library an iterator. Name the pattern, and keep the plain form.
