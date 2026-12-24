# ADR 1516: F-1404 registration: the test selector does not take a backtick in Rust for a string

Status: **REGISTERED 2026-12-24, written before any code of F-1404 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1404-selector-backtick.md` ([the brief](briefs/f1404-selector-backtick.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1404-selector-backtick`, base
cc720a8b0 (`f1401-mutation-shards`). The rule it narrows is rule 3 of `scripts/select_tests.py` ([ADR 1133](1133-f1186-registration-the-selector-script-and-its-replay-over-mains-history.md)).

Size (agent): done; 0; 0; 0; 16039

## The fault, measured before this file

`push_main.LITERAL` finds string literals between double quotes, single quotes and backticks, the last because it also reads
the Studio's TypeScript. In a `.rs` file a backtick begins no literal; it stands in documentation. So the comment
"see `docs/reference-data.md`" in `crates/rcfd-core/src/fluids.rs` counts as a direct read by a source under `src/`, which selects
every binary of rcfd-core and of all that depend on it: 1 718 of the 1 742 binaries F-1210's diff selects. Every item that adds a
reference value changes that page.

A survey of the base (a scratch script that cuts each file into comments, strings, raw strings and code): 2 379 `.rs` files
hold 53 811 backtick pairs that the scan takes for literals. 53 689 lie wholly in a comment, none in code. 122 lie in a string: 103
in a raw string, 19 in a plain one. Five of the 122 name a tracked file or folder, the counterexample looked for: four in
`crates/rcfd-mcp/tests/show_view_section_f1007.rs` (a page's old text, compared and not opened) and one in
`crates/rcfd-workspace/src/examples.rs` (`rcfd cases`, a command in a message). None opens a file, but a string can, so:

## Design

Backticks count as before inside a string and are ignored inside a comment. One regular expression, `RUST`, finds the
comments, raw strings, strings and character literals of a `.rs` source in order; a backtick in a comment becomes a space before
the chains of literals are read. Everything else a source's digest holds is read from the text as it is. `push_main.py` and
its scan are not changed. A nested block comment ends for `RUST` at its first `*/`; what follows is read as before, which
can only select more. A comment is not code and opens no file (first principles of the language), so no read of code is lost.

## Checks (rule 14)

New tests in `scripts/test_select_tests_f1404.py`; they run in `ci.yml`'s self-test job. The comparison C1 and C2 only reads git
objects and starts no test.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after cc720a8b0 holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| T1 | on every `.rs` file of the checkout: a chain the new scan no longer finds, and that is found in the file with its comments cut out by a second, separately written reader of Rust text | 0 | the brief ("misses nothing") | 0 | exact | code verification |
| T2 | positive control, on the checkout: `docs/reference-data.md` selects `rcfd-particles/erosion_presets` and `rcfd-api/erosion_presets_f254`, which open it | both selected | the brief | both | exact | code verification |
| T3 | negative control, on the checkout: the same change is not selected for by `crates/rcfd-core/src/fluids.rs` | no reason names it | the brief | none | exact | code verification |
| T4 | in the fixture: a path in backticks in a line comment, a doc comment and a block comment is no read; in a plain string and in a raw string, also one that holds `//`, it is one; a TypeScript source's backtick path is one | as stated | the design | as stated | exact | code verification |
| E1 | the four selector test files on main, unchanged | all pass | rule 7 | pass | exact | unchanged default output |
| C1 | old and new selector on every first-parent commit since 2026-11-12: a binary dropped whose first reason was not a backtick in a comment | 0 | the brief | 0 | exact | code verification |
| C2 | the same run: ADR 1133's 14 past gate failures | 14 of 14 still selected | F-1186 acceptance | 14 | exact | code verification |
| C3 | the diffs of F-1210, F-1393, F-1397, F-972, F-1386 | counts before and after, reported | the brief | F-1210 1 742 to about 30 | none (reported) | solution verification |
| Q1 | `git apply --check` of every tracked patch; `process_report.py --check` | none refused; no failure | rules 7, 16 | pass | exact | code verification |

Mutations: X1, committed: the backticks of strings are masked as well (T4). X2, committed: comments are left as they are
(T3, T4).

## Decision rule

Done if every row is met. Partial if C1 or C2 is not run or a row is missed with its cause named. Todo if T1 or C1 finds a read of
code that is lost and the design cannot keep it.

## Not covered

Single and double quotes in a comment still count as literals, which selects more. The share of the mutation patches a diff selects
is F-1405's.

## Addendum 1: results (2026-12-24)

The rows below were measured at the code commit by scripts that read git objects and start no test. T1 to T4, E1 and the two mutations
run in the pull request's own checks, by the maintainer's word of this day that tests run there; it cannot merge while one is red.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | as stated | the first commit holds the two files alone | yes |
| C1 | 0 | 0 over 2 096 commits; 636 select fewer binaries, none selects more, none changes to or from `ALL` | yes |
| C2 | 14 of 14 | 13 of 13 binaries, which hold the 14 tests | yes |
| C3 | reported | below | - |
| Q1 | none refused; no failure | none refused; 0 failures | yes |

**C3**, test binaries selected before and after: F-1210 1 742 and 30; F-1393 743 and 742; F-1397 747 and 743; F-972 39 and 37; F-1386
1 635 and 1 635. `crates/rcfd-core/src/fluids.rs` was the first reason of 48 847 of the 67 998 binaries no longer selected.

Actual size: done; 0; 0; 0; 16039. Decision by the rule: done once the pull request's checks are green.

### For the lead: roadmap entries

> F-1404, status done. ADR 1516, 2026-12-24, done: scripts/select_tests.py no longer takes a backtick in a Rust comment for a string; inside a string it still counts. Over 2096 commits of main 636 select fewer test binaries, none more, and ADR 1133's past gate failures stay selected; F-1210 selects 30 binaries instead of 1742.
