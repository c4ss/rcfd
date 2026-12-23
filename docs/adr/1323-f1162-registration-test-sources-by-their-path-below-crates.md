# ADR 1323: F-1162 registration: errors_catalogue_adr0730 leaves out test sources by their path below crates/

Status: **REGISTERED 2026-12-22, written before any code of F-1162 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers [the brief](briefs/scripts-1222c.md) `docs/adr/briefs/scripts-1222c.md` (the lead's message of 2026-12-22, filed by the agent) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `scripts-1222c`, base d1659c0e4 (origin/main). Scratch folder `E:/projects/cfd/w49i-work/scripts-1222c-scratch`.

Size (agent): done; 0; 1; 1; 40000

## What was read

AGENTS.md and the rules, whole; the item in `docs/roadmap.json`; `crates/rcfd-api/tests/errors_catalogue_adr0730.rs`, whole. No published source is needed.

## The fault and the design

`sources()` skips a file when its **full** path contains `tests`. In a checkout whose own path contains it, every file is skipped: the scan finds nothing and `found.len() > 10` fails. The name becomes the path below `crates/`, with `/`, and the
same word is looked for in that. In a checkout whose path does not contain the word nothing changes: the part of the path above `crates/` then never matched. The test prints the codes it found, so that two copies can be compared.

This edits an **existing test**, in the function that reads the sources and in one added print; no assertion changes. The item asks for exactly this, but rule 2 leaves the edit of an existing test to the maintainer: it is a commit of its own and is
listed for the maintainer's answer.

## Checks

One cargo build, `cargo test --release -p rcfd-api --test errors_catalogue_adr0730` in the worktree. The copies below hold `crates/` and `docs/` of the head; for each, the one test file is compiled by `rustc` against the library of that build with
`CARGO_MANIFEST_DIR` set to the copy, since that variable alone says where the test reads.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A | the test file in the worktree (its path holds no `tests`) | all pass | acceptance | 5 pass | exact | code verification |
| B | `every_rpc_code_of_any_crate_is_in_the_catalogue`, and the others of the file, in a copy under `.../with-tests-inside/` | pass | acceptance | pass | exact | code verification |
| C | the printed set of codes and files of B against that of a copy under `.../plain/` and that of A | equal | acceptance | equal | exact | code verification |
| D | the base's test file in both copies | fails in the first, passes in the second | negative control | as stated | exact | code verification |
| E | the codes and files the base's test finds in the plain copy (the print added in scratch) against C | equal | rule 3 | equal | exact | unchanged default output |
| M1 | the committed patch `errors_catalogue_adr0730.mutation.patch`: the full path is read again | in the copy under `with-tests-inside` the test fails; and, so that the push script catches it anywhere, the file's new test of the path rule fails in any checkout | acceptance; rule 16 | fails | exact | code verification |
| F | `rustfmt --check` of the file; clippy of the one test target, `-D warnings` | clean | rule 7 | clean | exact | code verification |

The new test `test_sources_are_told_by_the_path_below_crates` calls the path rule on a path whose root holds `tests` and whose part below `crates/` does not, and on one below `crates/x/src/tests/`.

## Decision rule

Done if every row is met. A missed row makes the item partial. If the maintainer refuses the edit the item stays todo.

## Not covered

Other tests that look for a word in a full path were not searched for.

## Addendum 1: results (2026-12-22)

Commits: the edit of the existing test (e6ed728da), the committed mutation (8868a7420). One cargo build, 2 jobs.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A | all pass | 6 of 6 (the five and the new one) | yes |
| B | pass in a copy under `with-tests-inside/` | 6 of 6 | yes |
| C | the sets of A, B and the copy under `plain/` equal | equal, 30 lines of code and file | yes |
| D | the base's file fails in the first copy, passes in the second | 4 of 5, `the scan found the codes` fails; 5 of 5 | yes |
| E | the base's set in the plain copy equals C | equal, 30 | yes |
| M1 | caught in the copy, and by the new test in any checkout | in the copy both the scan and the new test fail; in the worktree the new test fails | yes |
| F | clean | `rustfmt --check` and clippy clean | yes |

U1 of ADR 1321 covers the scripts of the branch. Deviations: none.

For the maintainer: `crates/rcfd-api/tests/errors_catalogue_adr0730.rs` is an existing test. Commit e6ed728da changes the function that lists the sources, prints what was found and adds one test; no assertion is changed.

Size (actual): done; 0; 1; 1; 40000

Decision by the registered rule: **done**, if the maintainer accepts the edit; otherwise the item stays todo.

Open questions for the maintainer: the edit above. Recommendation: accept it; the item asks for exactly this, and in a checkout without the word in its path the scan finds the same 30 entries.

### For the lead: roadmap entries

> status: done

> ADR 1323, 2026-12-22, done: errors_catalogue_adr0730 tells test sources by their path below crates/; in a copy whose path contains 'tests' the file passes where the earlier one failed, and it finds the same 30 entries of code and file as in a copy without the word and as the earlier test did there; the mutation that reads the full path again is caught in any checkout by a new test of the path rule. The edit of the existing test is a commit of its own, for the maintainer.

The same entries are in `docs/roadmap/proposals/1323-F-1162.json`.

## Addendum 2 (2026-12-23): the maintainer's answer, and landing alone

**The answer.** The question above was answered before it was asked: the maintainer's answer of 2026-12-05, 32 a, "errors_catalogue_adr0730 path filter fix (F-1162)", as the lead's record of that day gives it; the lead compared it with the edit on 2026-12-23.
With it the decision rule gives **done**.

**Landing alone.** Branch `f1162-errors-catalogue`, base 90b6e4ad9, takes from `scripts-1222c` only what belongs to F-1162: the edit (e6ed728da), its mutation patch (8868a7420), this ADR, its proposal and the brief. The brief is the filed record of one message about four items and
is taken whole; F-1245, F-1235 and F-1236 stay on `scripts-1222c`. This ADR holds no other item. ADR 1321 is not on this branch, so its name in Addendum 1 is no longer a link; no other word above is changed.

**Not run again.** Nothing was built for this branch. The results of Addendum 1 were measured on `scripts-1222c`, base d1659c0e4. The test file is the same byte for byte; the sources it reads have moved on since, so its next run is the gate's.

### For the lead: roadmap entries (in place of those above)

> status: done

> ADR 1323, 2026-12-23, done: errors_catalogue_adr0730 tells test sources by their path below crates/; in a copy whose path contains 'tests' the file passes where the earlier one failed, and it finds the same 30 entries of code and file as in a copy without the word and as the earlier test did there; the mutation that reads the full path again is caught in any checkout by a new test of the path rule. The maintainer allowed the edit of the existing test (answer of 2026-12-05, 32 a).
