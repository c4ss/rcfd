# ADR 1025: F-1029 registration: the checks of ADR 1021 run again unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause
of its own; it closes the partial outcome of F-1029 in ADR 1021, which met every check but needed two amendments of the
format check of step 0. Before this text the branch was at 788cf66ef, and `df -h /e` gave 437 GB free on E:. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05 (the answers to ADR 1021's open questions 2 and 3, option (a) of 3, on the maintainer's standing instruction of
2026-11-26), within the brief `docs/adr/briefs/f1029-periodic-pairs-case-key.md`
([the brief](briefs/f1029-periodic-pairs-case-key.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f1029-periodic-pairs-case-key`, at 788cf66ef. Scratch folder
`E:/projects/cfd/w49i-work/f1029-periodic-pairs-case-key-scratch`; `CARGO_TARGET_DIR` is its `target` (`target/mutation`
for the mutations); `CARGO_BUILD_JOBS=8`; `TMP` and `TEMP` its folder `tmp`.

Size (agent): done; 0; 0; 1; 40000

## Why

[ADR 1021](1021-f1029-registration-mesh-periodic-pairs-case-key.md) met every check and caught 7 of 7 mutations. Its
verdict was partial because its step 0 needed Amendment 1 (the registered `cargo fmt -p rcfd-core -p rcfd-api --check`
stops on Windows with os error 206, so `python scripts/fmt_check.py` is used) and Amendment 2 (the format check missed on
one line of `crates/rcfd-api/src/lib.rs`, corrected in 12f31d2bb). This registration runs ADR 1021's checks once more,
with step 0 in its working form from the start. It changes no code and no test.

## What was read

The rules (version 6), AGENTS.md and the brief, read in full in this conversation, again after its summary. ADR 1021 in
full, as written in this conversation, with its amendments 1 and 2 and addendum 1. The lead's message.

Arithmetic beforehand: none. Compilation beforehand, as the lead asked: each mutation MU1 to MU7 of ADR 1021 was applied
alone to a `git archive` copy of 788cf66ef, and `cargo test --release -p rcfd-api --target-dir <scratch>/target/mutation
--test periodic_pairs_f1029 --no-run` was run on it; all seven compiled (exit 0). No test was run.
`git diff 12f31d2bb 788cf66ef -- crates` is empty.

## Checks

The rows are those of ADR 1021's table, with their checks, limits, sources, estimates, margins and kinds unchanged, the
same tests in `crates/rcfd-api/tests/periodic_pairs_f1029.rs` and the same meshes and cases (S, T, Q, SW, CH, SWt). N1 is
restated against fixed commits.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | `p1_rotational_pair_on_a_mesh_file`, as ADR 1021 P1 | every item; 0 differences | ADR 1021 P1 | 0 | 1 | code verification |
| P2 | `p2_translational_pair_on_a_mesh_file`, as ADR 1021 P2 | every item; 0 differences | ADR 1021 P2 | 0 | 1 | code verification |
| P3 | `p3_rotational_pair_on_a_recipe`, as ADR 1021 P3 | 0 differences | ADR 1021 P3 | 0 | 1 | code verification |
| R1 | `r1_wrong_angle_is_refused_with_the_worst_mismatch_and_its_place` | every item; 1e-12 | ADR 1021 R1 | 0 | 1 | code verification |
| R2 | `r2_wrong_offset_is_refused_with_the_worst_mismatch_and_its_place` | as R1 | ADR 1021 R2 | 0 | 1 | code verification |
| R3 | `r3_refusals_are_located` | 11 of 11 | ADR 1021 R3 | 11 of 11 | 1 | code verification |
| G1 | `g1_sector_geometry_to_1e_12` | each of the four at most 1e-12 | ADR 1021 G1; the acceptance | 0 | 1 | code verification |
| S1 | `s1_steady_laminar_run_on_the_paired_sector_file` | each at most 1e-12; counts equal | ADR 1021 S1 | 0 | 1 | solution verification |
| S2 | `s2_steady_laminar_run_on_the_paired_channel_file` | as S1 | ADR 1021 S2 | 0 | 1 | solution verification |
| F1 | `f1_implicit_rotational_mode_on_key_pairs` | each at most 1e-12; the control differs | ADR 1021 F1 | 0 | 1 | solution verification |
| K1 | `k1_the_json_schema_lists_the_optional_table` | every item | ADR 1021 K1 | as stated | 1 | unchanged default output |
| K2 | the schema golden measured on a scratch copy, as ADR 1021 K2, from `git archive` of the head | 8 rows; counts 959 and 1394; coverage lines 26, 28, 49 and `mesh` 105 to 113, nothing else | ADR 1021 K2; rule 3 | as stated | 1 | unchanged default output |
| D1 | `cargo test -p rcfd-api --release --test case_hashes_w48u` | pass | ADR 1021 D1; rule 3 | pass | 1 | unchanged default output |
| D2 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| D3 | ADR 1021 D3's list, with `--no-fail-fast` | 0 failed | ADR 1021 D3; rule 7 | 0 failed | 1 | unchanged default output |
| NC1 | `nc1_the_comparison_sees_a_different_mesh` | non-empty; above 1e-12 | ADR 1021 NC1; rule 16 | non-empty | 1 | code verification |
| N1 | `git diff --name-only 788cf66ef <head of the addendum>` lists only this ADR and `docs/roadmap/proposals/1025-F-1029.json`; `git diff 788cf66ef <head> -- crates` is empty; the committed patch passes `git apply --check` without its first line | as stated | the lead's message (no code or test change); rule 16 | as stated | 1 | unchanged default output |
| F0 | `python scripts/fmt_check.py rcfd-core rcfd-api` | exit 0 | rule 7 (ADR 1021 Amendment 1's form) | exit 0 | 1 | code verification |
| C0 | `cargo clippy -p rcfd-core -p rcfd-api --all-targets -- -D warnings` | exit 0 | rule 7 | exit 0 | 1 | code verification |

## Registered run

Each command once, from the worktree, a command of more than two minutes in the background and waited for:
0. F0 and C0;
1. `cargo test -p rcfd-api --release --test periodic_pairs_f1029 -- --test-threads=1 --nocapture`;
2. ADR 1021 step 2's commands (D3), each with `--no-fail-fast` where ADR 1021 names it;
3. `cargo test -p rcfd-api --release --test case_hashes_w48u`; `cargo test -p rcfd-api --release --test baseline_hashes`;
4. `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, then K2 as in ADR 1021;
5. mutations MU1 to MU7 of ADR 1021, each alone on the compiled scratch copy, its catcher run once: MU1 against P1, MU2
   against R1, MU3 against P2, MU4 against R1, MU5 against K1, MU6 against R3, MU7 against R1;
6. after the addendum's commit: N1; `cargo test -p rcfd-cli --release --test docs_site`; `python
   scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1025-F-1029.json`; `python
   scripts/process_report.py --check`.

The committed patch `crates/rcfd-api/tests/periodic_pairs_f1029.mutation.patch` (MU1) is unchanged.

## Decision rule

**Done** for F-1029 if every check above is met in its run with no amendment, the defaults are bit-identical (K1, D1,
D2, D3) and each of MU1 to MU7 is caught by its registered check; **partial** otherwise. The golden edit of K2 is not made
on the branch; ADR 1021's question 1 waits for the maintainer at the merge and does not decide the outcome.

## Not covered

As ADR 1021. The key stays refused on generator meshes (the lead's answer to ADR 1021's question 2).

## Addendum 1: results (2026-12-05)

Registration at 2b2e5fb6d. Steps 0 to 5 ran once each, in release, on that head, with no amendment; the code is that of
12f31d2bb (`git diff 12f31d2bb 2b2e5fb6d -- crates` is empty).

| Id | Limit | Measured | Met |
|---|---|---|---|
| P1 | every item; 0 differences | 5 of 5 rows; 0 differences | met |
| P2 | every item; 0 differences | 3 of 3 rows; 0 differences | met |
| P3 | 0 differences | 0 | met |
| R1 | every item; 1e-12 | 4 of 4; worst 1.6132225500962643e-2 m, relative 0 against the test's; place relative 0 | met |
| R2 | as R1 | 4 of 4; worst 9.999999999999998e-2 m, relative 0; place relative 0 | met |
| R3 | 11 of 11 | 11 of 11 | met |
| G1 | each at most 1e-12 | 0, 0, 0, 0 | met |
| S1 | each at most 1e-12; counts equal | 60 and 60; all 0; hashes 24e1b2144a5b7a1a both | met |
| S2 | as S1 | 60 and 60; all 0; hashes f8be85d3fe38abd3 both | met |
| F1 | each at most 1e-12; the control differs | all 0 (716c4ffa53cd8eb9 both); control differs (c31d8bd2bf96651d) | met |
| K1 | every item | 7 of 7; `mesh.required` 37 names | met |
| K2 | 8 rows; 959 and 1394; lines 26, 28, 49 and `mesh` 105 to 113 | exactly that: 10 lines added and 2 removed in `inventory.json`, the four lines of `studio-coverage.md` | met |
| D1 | pass | 1 passed | met |
| D2 | pass | 3 passed, 1 ignored (as on main) | met |
| D3 | 0 failed | `--lib` 160 (4 ignored) and 52 (1 ignored); rcfd-api files 2, 6, 13, 8, 11, 8, 5, 7; rcfd-mcp 9 and 7; rcfd-cli 6; 0 failed | met |
| NC1 | non-empty; above 1e-12 | 2 of 2 rows | met |
| N1 | as stated | measured on the tree of this addendum's commit (staged, before the commit): `git diff --name-only 788cf66ef` lists only this ADR and `docs/roadmap/proposals/1025-F-1029.json`; the diff under `crates` is empty; the patch passes `git apply --check` | met |
| F0 | exit 0 | exit 0 (rcfd-core 3 files, rcfd-api 332 files) | met |
| C0 | exit 0 | exit 0 | met |

Mutations, each alone on the compiled copy of 788cf66ef, its catcher run once: MU1 caught by P1, MU2 by R1, MU3 by P2,
MU4 by R1, MU5 by K1, MU6 by R3, MU7 by R1. 7 of 7 caught.

Deviations: none. Not run: none.

Decision by the registered rule: **done**. Every check was met in its run with no
amendment, the defaults are bit-identical (K1, D1, D2, D3) and 7 of 7 mutations were caught. The golden edit of K2 waits
for the maintainer at the merge (ADR 1021's question 1).

Size (actual): done; 0; 0; 1; about 30000.

## Open questions for the maintainer

1. **ADR 1021's question 1, the additive golden edit of K2.** It still waits for the maintainer. Options as in ADR 1021.
   Recommended: (a), approve it; the diff only adds.

## For the lead: roadmap entries

> Status of F-1029: done.

> Note: ADR 1025, 2026-12-05, done: ADR 1021's checks run again unamended (rule 13), with step 0 by scripts/fmt_check.py from the start; every check met (paired annulus sector geometry and steady and implicit-mode runs bit-equal to the generator's, refusals with the worst mismatch and its place, defaults unchanged), 7 of 7 mutations caught; the additive schema golden edit of the eight mesh.periodic_pairs keys waits for the maintainer.

The same entries are in `docs/roadmap/proposals/1025-F-1029.json`.
