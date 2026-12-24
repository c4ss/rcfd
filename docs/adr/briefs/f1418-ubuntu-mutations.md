# Brief: F-1418 (lead, 2026-12-24)

Size (lead): done; 0; 0; 1; 16039

/goal A committed mutation patch that a Windows runner cannot judge is verified on Ubuntu, in pull requests and in the weekly run.

## What is asked

- ADR 1527, item F-1418 "A planted fault that Windows runners cannot judge is verified on Ubuntu", on the base `lead-roadmap20-1224`.
  Found in pull request 60: `apps/studio-web/tests/e2e/workspace-first-open.spec.mutation.patch` was not caught, because its test skips.
- General: a declared property of the patch, or a list in one place, says "ubuntu"; no name is wired into a workflow. The Windows
  shards leave such patches out and the plan prints them.
- `required check` waits for the Ubuntu part; the weekly run has it too.
- "Premise not met" does not count as caught or as acceptable. The rule of F-1406 and every assertion stay as they are.
- A hosted run on a gate branch proves it. If the patch is not caught on the software adapter, tell the lead before anything else.
- `push_main.verify_patch` is not touched: the lead changes it.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
