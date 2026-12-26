# Shared controls or feature components

- Keep `Button` and `Modal` together. Pass in labels and callbacks. If a control must know what
  an order is, keep it beside the orders feature.
- Use singular names. Move the qualifier into the path, as in `orders/confirmation`.
- Assemble components on the page. Keep pricing and eligibility decisions in the domain.
