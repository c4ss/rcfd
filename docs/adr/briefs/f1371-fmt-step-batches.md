# Brief: F-1371 (lead, 2026-12-24)

Branch: f1371-fmt-step-batches
Items: F-1371
ADR: 1461
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 154074

The lead gave this work as two messages, not as a file; the agent filed them here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal The gate's format step passes and fails on the formatting alone, however many test files a crate has, on Windows and Linux.

## Reading list

- docs/process/agent-rules.md 14341
- .github/workflows/gate.yml 23330
- scripts/fmt_check.py 2431
- scripts/test_fmt_check.py 3400
- scripts/test_gate_selection_f1186.py 32345
- docs/test-process.md 76070
- CONTRIBUTING.md 2157

## Task

> (2) Then a new item, F-1371, ADR 1461: "The gate's format step works however many test files a crate has". Build the lasting fix on its own branch f1371-fmt-step-batches: the fmt step of gate.yml through scripts/fmt_check.py (or a better form), every place that hands a whole crate to cargo fmt on Windows found and treated the same (push_main.py already uses fmt_check.py), the check still red on one badly formatted file in any target or module (mutation), and a test that a crate with 1000 test files passes. test_d1b in scripts/test_gate_selection_f1186.py is on main: do not edit it on the branch; give the exact old and new text (one more pair in its replacement list, as ADR 1161 did) as a question for the maintainer, prove it in a scratch copy, and hold the gate.yml change with it so that no commit of the branch is red by itself: put everything that does not need the yes in one commit, the gate.yml change with the test edit as a patch file in your scratch folder. Do not look for a form that merely hides the changed command from d1b. Rules as before; no local cargo builds beyond fmt.

The second message, after the agent found that `test_d1b` does not see the command:

> Then commit the gate.yml change on f1371-fmt-step-batches, as one separate commit together with the new test that runs the loop and sees the command; no existing test is edited, and d1b's pair stays out. Write into ADR 1461 plainly that d1b never saw this loop (its python stand-in prints nothing), that the change was therefore not noticed by it, and that the new test covers that gap. The new test must fail when the loop is skipped, when a package is left out, and when the exit status of a package is lost. F-1371 is urgent because it blocks batch 20: hand it back first, before F-1212's hosted run has ended.
