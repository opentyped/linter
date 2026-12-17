# Where things break

- What is believed and not checked: that a list has something in it, that a file is there, that two calls come in this
  order, that nobody else writes meanwhile.
- A failure that is not seen: an empty answer in the place of an error, a default in the place of a value, something done
  in the background of which nobody asks whether it was.
- Something half done: two writes of which one fails, a lock that is held where it can end, what is opened and not closed.
- What grows without an end: a cache, a queue, a file that is read whole, a loop over all in a loop over all.
- What everything uses and no test looks at.
- What comes from outside and is used as it is: in a query, a path, a command, a page.
- Not weak is what cannot happen. Say how it does, or leave it.
