---
template: use-case
directory: '.'
---
# Who decides whether day 14 counts?

## What

A librarian must approve loans over 14 days. One reading includes day 14. The other starts at day 15.

## How

For the same terms, meanings and participants, changing a rule’s threshold changes the claim ID. The disputed relationship challenges the active claim. The active claim remains in the knowledge graph during review. The developer can reject the candidate, replace the conflicting claim or keep both for distinct scopes.

## Why

Both readings require approval on day 15. The disagreement concerns the threshold on day 14. Until review, an in-scope policy check reports the conflict. Another quotation for an identical claim adds evidence without changing its ID.