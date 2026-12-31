---
template: use-case
directory: '.'
---
# Trace a change to an endpoint

## What

A developer knows what an endpoint does but cannot remember its name. Which callers and tests could an edit affect?

## How

The description of the behavior guides code search. Text ranking uses matching terms to order declarations. A matching declaration has a reusable target. A source line inside a function can also locate its declaration. The developer follows confirmed callers to a chosen depth. The affected test search starts from the selected file. It can find an affected test through any number of confirmed uses.

## Why

Another declaration in the same file can explain a distant test. Check each possible name match at its use site before treating it as a call.