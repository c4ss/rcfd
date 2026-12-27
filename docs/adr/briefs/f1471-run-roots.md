# Brief: F-1471 (lead, 2026-12-26)

Branch: f1471-run-roots
Items: F-1471
ADR: 1602
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; not given; not given; not given; 15042

The lead gave this work as a message, not as a file; the agent filed it here afterwards.

## Goal

/goal Every test run and loop iteration works in a temporary root of its own that is gone afterwards: a passing, a failing, a timed-out and a force-killed run followed by the next sweep leave no new direct entry in the Windows Temp folder, shown with counts; a gate fails for a planted leak and names the test; gate_test.py, the script tests, the Studio tests and the two Docker starters use it; the rule stands in agent-rules.md, lead-process.md and test-process.md; the planted faults are caught; in a draft pull request whose hosted checks show that the changed TEMP path breaks no existing test.

## Reading list

- docs/process/agent-rules.md 15042

## Task, in the lead's words

> Keep it small: one module, no framework. The first commit is the registration alone. An edit of an existing test beyond the cleanup calls (`rmtree` with `ignore_errors=True`) and the marker line goes on a list for the lead, not into the branch. At most two hosted runs at a time.

Branch from origin/main. For this item only, by the maintainer's request for the counts of the shared machine, `scripts/test_run_root.py` and its small scenarios may run there.
