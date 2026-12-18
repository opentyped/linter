# What people see

The same problem as the rest, on another surface. Two kinds of component, and the line between them drawn early:

- **Generic**: `Button`, `Input`, `Modal`, `Chart`. Used anywhere, they know nothing of the domain. They are together,
  in one folder of their own.
- **Of the domain**: `HomepageHero`, `OrderConfirmation`. Made of generic ones, they mean something of the domain. Each
  is beside the page or feature it belongs to.

```
src/
  pages/
    home/
      _components/
      page.tsx
    orders/
      page.tsx
  _components/
    button/
    modal/
```

- Names are singular and one word: `page`, `layout`, `button`, `chart`, `card`. One that needs more words is a folder.
- A generic component that names something of the domain is not generic: pass that in.
- A page puts components together, and decides nothing that a component of the domain could.
