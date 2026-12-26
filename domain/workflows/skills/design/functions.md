# Functions, and how they are put together

A function of its own is there for one of three reasons, and otherwise its code is where it is called:

1. It is called from two places or more.
2. It makes something, as a constructor.
3. It is a piece worth testing alone, or made faster alone.

- From about 5 to 50 lines is right. Under 5 is often better written where it is used, even twice. Over 50 does too
  much, or the domain is cut wrong; what starts a program and puts it together may be longer.
- Constructors come in steps, each adding one thing:

  ```
  Server::from_config_path(path)  reads the file, and calls
  Server::from_config(config)     checks it, and calls
  Server { … }                    the value itself
  ```

Putting things together:

- The smallest interface wins: one function, as `io.Reader` and `io.Writer`, fits nearly everything.
- A known one before a new one: formatting, input and output, iteration, conversion.
- Look for what things at several levels share. When `Services`, `Service` and `Process` each have to write their log
  to a file, one interface of a function or two lets one function take any of them, or a list of them. It is hard to
  see, and worth the most.
- A list does what is done with lists: `Books` sorts, filters, pages and keeps, and these are not free functions
  around it.
- Something that lives long and is passed down, as Go's `context.Context`, carries what belongs to one request:
  when to stop, and its trace.
