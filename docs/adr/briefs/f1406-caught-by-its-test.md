# Brief: F-1406 (lead, 2026-12-24)

Size (lead): done; 0; 0; 1; 16893

/goal A planted fault counts as caught only when its own test ran and failed.

## What is asked

- ADR 1518, item F-1406 "A planted fault counts as caught only when its test ran and failed", on the branch of F-1197, its own draft
  pull request. Found in F-1405: a patch counted as caught because its test file could not be imported.
- For cargo the output must show that the named test ran and failed. A compile error, or a command that selects no test, is red with
  the reason, unless the patch itself says that it is meant to stop the build.
- For scripts and the Studio the same command must pass without the patch, or its output must name the failed test.
- First measure from the logs at hand, changing nothing: how many committed patches were caught for another reason than their test.
- If an existing test forbids the change, send the lead its text and leave it alone.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 15042
