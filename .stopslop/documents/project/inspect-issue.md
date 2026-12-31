---
template: use-case
directory: '.'
dependencies:
  files:
  - apps/stopslop/ui/src/_components/finding.tsx
  - apps/stopslop/ui/src/_components/report.tsx
  - apps/stopslop/ui/src/_components/source/index.tsx
  - apps/stopslop/ui/src/api/findings.ts
  - apps/stopslop/ui/src/layout.tsx
  - apps/stopslop/ui/src/pages/issues/details.tsx
  - apps/stopslop/ui/src/pages/issues/page.tsx
  - apps/stopslop/ui/src/pages/issues/styles.ts
  - apps/stopslop/ui/src/pages/overview/page.tsx
  - apps/stopslop/ui/src/root.tsx
reviewed:
  apps/stopslop/ui/src/_components/finding.tsx: 20f2d8455a5e24ff
  apps/stopslop/ui/src/_components/report.tsx: 8d000fde983fa7c3
  apps/stopslop/ui/src/_components/source/index.tsx: d6b45c96f33e16f5
  apps/stopslop/ui/src/api/findings.ts: bec71e27e20ce1f1
  apps/stopslop/ui/src/layout.tsx: 714b9462ab597195
  apps/stopslop/ui/src/pages/issues/details.tsx: 20cb14b1e1cf90a0
  apps/stopslop/ui/src/pages/issues/page.tsx: bd9c0ac6b31c1514
  apps/stopslop/ui/src/pages/issues/styles.ts: bfa9da77d2d6427f
  apps/stopslop/ui/src/pages/overview/page.tsx: fae5f361c80f34c9
  apps/stopslop/ui/src/root.tsx: 0cdae3ffad4911b3
---
# Inspect the line behind an issue

## What

Open Overview or Issues under Project to review the same completed check.

## How

If the project has no rules yet, follow the link for existing code or a new project to preview setup. Ask your agent to run it and follow progress in Runs.

Overview, Layers and Issues share completed checks. An interrupted check needs a refresh. Select a finding on Overview to open it in Issues. If the finding has gone, Issues says so. A current preview highlights the checked line. A changed file prompts a recheck. A missing excerpt or line makes the source unavailable. At 740 pixels or narrower, the inspector replaces the list. Choose Close issue to return.

## Why

Match the file to the revision that produced the finding. An issue without a checked location has no preview. Closing the inspector brings the list back on a phone.