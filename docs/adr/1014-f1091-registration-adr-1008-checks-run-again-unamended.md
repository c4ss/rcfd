# ADR 1014: F-1091 registration: ADR 1008's checks run again, with A3b in place of A3 from the start, no amendment

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code or test changes under this
registration. Before this text nothing was run for it: the branch is at 61bbcfa3b (ADR 1008's addendum), and `df -h /e`
gave 459 GB free on E:. Every number below that is not a limit is taken from ADR 1008, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's instruction of
2026-12-05 to the agent of ADR 1008 (rule 13: a further registration of F-1091 that runs ADR 1008's checks once with A3b
from the start and no amendment). It follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)),
version 6, and the brief of F-1091 ([the brief](briefs/f1091-build-recipes-annulus-pipe.md)). Branch
`f1091-build-recipes-annulus-pipe`, scratch folder `E:/projects/cfd/w49i-work/f1091-build-recipes-annulus-pipe-scratch`,
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=8`. Its parent is
[ADR 1008](1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md).

Size (agent): done; 0; 0; 1; 30000

## The item and what this registration does

The acceptance of F-1091 and its clauses a1 to a8 are ADR 1008's, unchanged. ADR 1008 met every check but A3, which
missed on its set-up (the case data holds every schema default, so "no key containing `periodic`" could not hold); its
amendment 1 registered A3b, met in one run, and the outcome was partial because the rule needs a run with no amendment.
Here ADR 1008's checks run once more on the code and tests as committed at 61bbcfa3b, with A3b in place of A3 from the
start. The ignored record `a3_pairs_are_carried_in_the_file` stays ignored and is not run. Limits unchanged; no code,
test, golden, hash table or `baseline_hashes.rs` is touched; the tool description of `build_mesh` is not touched (ADR
1008 open question 1 waits for the maintainer).

## What was read

ADR 1008 in full (registration, amendment 1, addendum 1), as its author in this conversation; the test file
`crates/rcfd-mcp/tests/build_mesh_annulus_pipe_f1091.rs` at 61bbcfa3b (test names and the ignore line of A3); the lead's
instruction. No outside source; none is needed (ADR 1008, "What was read").

## Checks

All in `crates/rcfd-mcp/tests/build_mesh_annulus_pipe_f1091.rs` unless named otherwise, as defined in ADR 1008 (A3b in its
amendment 1). Every limit is exact, so every margin is 1.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | ADR 1008 A1, `a1_each_family_builds_and_records_its_parameters` | 6 of 6 families as stated | the acceptance (a1); ADR 1008 A1 | 6 of 6 | 1 | code verification |
| A2 | a1 | ADR 1008 A2, `a2_refusals_are_located_and_write_nothing` | 5 of 5 as stated, 0 bytes changed | the acceptance (a1); ADR 1008 A2 | 5 of 5 | 1 | code verification |
| A3b | a2 | ADR 1008 amendment 1 A3b, `a3b_pairs_are_carried_in_the_file_no_periodic_setting` | every item as stated | the acceptance (a2); ADR 1008 amendment 1 | as stated | 1 | code verification |
| A4 | a3 | ADR 1008 A4, `a4_mixing_plane_on_the_built_stage_mesh` | as stated | the acceptance (a3); ADR 1008 A4 | as stated | 1 | code verification |
| A5 | a1 | ADR 1008 A5, `a5_verify_rebuilds_each_family` | 6 of 6 equal, 0 bytes changed | the acceptance (a1); ADR 1008 A5 | 6 of 6 | 1 | code verification |
| E1 | a4 | ADR 1008 E1, `e1_built_file_equals_the_generator_mesh` | 0 differences in every K, 0 refusals; the 11 named cases among the K | the acceptance (a4, E1 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 0; 12 cases | 1 | unchanged default output |
| E2 | a5 | ADR 1008 E2, `e2_derived_geometry_bit_for_bit` | 0 differing values in every K | the acceptance (a5); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| E3 | a6, a3 | ADR 1008 E3, `e3_runs_on_the_built_file_give_the_generator_bits` | every pair equal, 0 refusals; R1 to R8 in the set | the acceptance (a6); the tolerance table, row "Bit-identity of default output" | 10 runs, 0 differ | 1 | unchanged default output |
| T1 | a7 | `git grep -n migrate_case <commit> -- crates` at 61bbcfa3b and at the head before the addendum | no line at either | the acceptance (a7); ADR 1008 T1 | no line | 1 | code verification |
| NC1 | a4 | ADR 1008 NC1, `nc1_the_comparison_sees_a_different_mesh` | at least one difference each | rule 16; ADR 1008 NC1 | non-empty | 1 | code verification |
| DE | a8 | ADR 1008 DE, the same commands | 0 failed | rule 3; the acceptance (a8) | 0 failed | 1 | unchanged default output |
| G1 | a8 | ADR 1008 G1, the same commands | 0 failed | rule 3; the acceptance (a8) | 0 failed | 1 | unchanged default output |
| B1 | a8 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the acceptance (a8) | pass | 1 | unchanged default output |
| N1 | a8 | `git diff --stat 61bbcfa3b <head before the addendum>` names only this ADR and `docs/roadmap/proposals/1014-F-1091.json`; the committed patch of ADR 1008 passes `git apply --check` at that head without its first line | none else; applies | rule 2; rule 3; rule 9; the lead's instruction | none else; applies | 1 | unchanged default output |

The fixed commits of N1 and T1 are 61bbcfa3b and this work's own head, never `origin/main`. The addendum's own commit
changes this ADR alone.

**The registered run**, each command once, in the worktree, on the commit of this registration:

0. `cargo fmt -p rcfd-workspace -p rcfd-mcp --check`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D
   warnings`; `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` (a build, not a check);
1. `cargo test -p rcfd-mcp --release --test build_mesh_annulus_pipe_f1091 -- --test-threads=1 --nocapture` (A1, A2, A3b,
   A4, A5, E1 to E3, NC1; the ignored record A3 is not run);
2. ADR 1008 step 2 (DE), unchanged;
3. ADR 1008 step 3 (G1), unchanged;
4. ADR 1008 step 4 (B1);
5. after the proposal commit: `git diff --stat 61bbcfa3b HEAD`, `git apply --check` of the patch without its first line
   (N1), `git grep -n migrate_case 61bbcfa3b -- crates` and `git grep -n migrate_case HEAD -- crates` (T1); `cargo test
   -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1145
   docs/roadmap/proposals/1014-F-1091.json`; `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

## Mutations (rule 16)

ADR 1008's MU1 to MU6, unchanged, each applied alone to a `git archive` copy of this registration's commit by the same
exact text replacement (MU1 by the committed patch without its first line), built with `--target-dir` a scratch
`target-mutation`, the named tests run once; each must fail. Catchers: MU1 A1; MU2 A1 or E1; MU3 E1; MU4 A5; MU5 A1;
MU6 A1 or A3b. Each is checked to compile in that build.

## Decision rule

**Done** for F-1091 if every check above is met in its registered run with no amendment, and each of MU1 to MU6 is caught
by a registered check. **Partial** otherwise; a miss is recorded with its number and diagnosis (rule 2).

## Not covered

As ADR 1008: the tool description of `build_mesh` (its open question 1, still open), the translator (F-1102), refine and
coarse on built meshes (F-1099).

## Addendum 1: results (2026-12-05)

Steps 0 to 4 on 55f4f92ef (this registration's commit; no code or test changed since 61bbcfa3b), step 5 on c7a4933c7
(the proposal commit), release profile, each command once. The mutations ran on a `git archive` copy of 55f4f92ef.

| Check | Limit | Measured | Met |
|---|---|---|---|
| A1 | 6 of 6 families as stated | 6 of 6 | met |
| A2 | 5 of 5 as stated, 0 bytes changed | 5 of 5, 0 files changed | met |
| A3b | every item as stated | R6 theta_min and theta_max `Cyclic`, partners, rotation about z, bits equal to G0's; R7 zmin and zmax `Cyclic`, partners, no rotation; both K_file cases set no periodic key but to its default and start | met |
| A4 | as stated | `plane_out` (1256, 64, Wall) and `plane_in` (1320, 96, Wall) equal to G0's; R4's K_file with `[mixing_plane]` starts | met |
| A5 | 6 of 6 equal, 0 bytes changed | 6 of 6 | met |
| E1 | 0 differences, 0 refusals, the 11 named cases present | 12 cases, 0 differences, none missing | met |
| E2 | 0 differing values | 0 in 12 cases | met |
| E3 | every pair equal, R1 to R8 in the set | 10 runs, 10 equal; every (steps, hash) the same as in ADR 1008's run | met |
| T1 | no line at either commit | none at 61bbcfa3b, none at c7a4933c7 | met |
| NC1 | at least one difference each | 6 differences; E2 loop non-zero | met |
| DE | 0 failed | all passed (F-1088's four ignored records not run) | met |
| G1 | 0 failed | 15 tests passed, the golden unedited | met |
| B1 | pass | 3 passed, 1 ignored (its own) | met |
| N1 | none else; applies | `git diff --stat 61bbcfa3b c7a4933c7` names this ADR and `docs/roadmap/proposals/1014-F-1091.json` only; the patch applies | met |

Rule 7: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` of `rcfd-workspace` and `rcfd-mcp` passed;
`docs_site` 2 passed; `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1014-F-1091.json`:
"F-1091: todo -> done". `python scripts/process_report.py --check` gave two failures: `docs/adr/index.md` not current (a
generated file, the lead's) and "registration cites no brief file" for this ADR, whose text above links the brief as
`briefs/...` but does not write its repository path. **Correction of the record** (not of any check, limit or run): the
brief this registration answers is `docs/adr/briefs/f1091-build-recipes-annulus-pipe.md`, on the lead's instruction of
2026-12-05. The report was run once more after this addendum to confirm that only the generated file remains.

**Mutations**, each alone, each compiled: MU1 (the committed patch) failed A1; MU2 failed A1 and E1; MU3 failed E1; MU4
failed A5; MU5 failed A1; MU6 failed A1 and A3b. 6 of 6 caught.

**Deviations.** The proposal's `base` was written short and corrected to the full sha before any check read it (the
commit was amended before step 5). The process report ran twice, as stated above. Nothing else was run again.

Size (actual): done; 0; 0; 1; 25000

**Decision by the registered rule: done.** Every check is met in its registered run with no amendment of a check, the
defaults are bit-identical and each of MU1 to MU6 is caught.

## For the lead: roadmap entries

> Status: done.

> Note: ADR 1014, 2026-12-05, done: ADR 1008's checks run once more with A3b in place of A3 from the start and no amendment, on the code of ADR 1008 unchanged: all six families build with their options, the built file equals the generator mesh with 0 differences on 12 cases (E1, E2), all 10 runs that start give the generator's bits on it (E3, the same hashes as ADR 1008), the pairs theta_min / theta_max and zmin / zmax are in the file and need no case key, a mixing_plane case starts on the built stage mesh; 6 of 6 mutations caught; defaults bit-identical.

ADR 1008's open question 1 (the tool description of `build_mesh` in the tool-list goldens) stays open for the maintainer.
