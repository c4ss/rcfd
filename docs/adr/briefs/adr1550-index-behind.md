# Brief: the generated pages that every pull request touches (lead, 2026-12-25)

Size (lead): done; 0; 0; 1; 26995

/goal docs/adr/index.md no longer turns main red or makes pull requests clash when two pull requests that add ADRs merge one after the other.

## What is asked

- Measure first: which generated files the pull requests merged since 2026-12-24 changed, how often they clashed or went stale, and
  which of their lines depend on other pull requests.
- The smallest cure. Main must still say truthfully when a page is really wrong.
- The same for the counts in `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md`; where that needs an edit of
  an existing test, a proposal with the exact texts instead.
- Nothing built on a job that pushes to main (F-1196). No edit of an existing test, a planted fault or a workflow's required check.
- ADR 1550, short; a draft pull request.

## Reading list

- AGENTS.md 1851
- docs/process/README.md 1739
- docs/process/agent-rules.md 15042
- docs/process/pull-requests.md 8363
