# ADR 0885: F-512 registration: ADR 0423's checks of the beam results in the solid output, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-512 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the estimates below are ADR 0423's measured numbers (its Addendum 1), not measured again. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f512-beam-results-output-unamended.md`
([the brief](briefs/f512-beam-results-output-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f512-beam-results-output-unamended`, at the brief's commit
0c7b2152 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f512-beam-results-output-unamended-scratch`. This is a further registration of roadmap item
F-512; its parent is [ADR 0423](0423-f512-registration-beam-results-in-solid-output.md), whose checks it runs again. The
file name follows the form of [ADR 0880](0880-f557-registration-adr-0486-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-512 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. rcfd_post::solid_output writes a model with Beam2 elements: displacement and rotation point arrays, reaction forces and moments, Beam2 as VTK line cells and the section forces as cell data; a model without beams writes the bytes it wrote before; the arrays read back equal the result within 1e-15.

Its gap: "No measured clause is missing. Mutation MU7 (the DofMap equality check removed) was not caught by the registered
checks, since the registered wrong-numbering result had another length; it was caught only by check N2b added after the
run."

The lead's decision of 2026-11-29 (in the brief): ADR 0423's checks are run again on main, with N2b registered from the
start as MU7's catcher and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). Scope that ADR 0423 names as not covered is
not this work's.

ADR 0423's clauses are kept: **a0** every limit registered (here: ADR 0423's limits, unchanged); **a1** displacement and
rotation point arrays; **a2** reaction forces and moments; **a3** Beam2 as VTK line cells; **a4** the section forces as
cell data; **a5** a model without beams writes the bytes it wrote before; **a6** the arrays read back equal the result
within `1e-15`.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0423 in full (the clauses, D1 to D3, fixture F and F',
the checks A1 to A6, B1, B2, the controls N1 to N3, the mutations MU1 to MU7, the decision rule, Addendum 0 with the six
B0 hashes, amendment 1 (N3's set-up), amendment 2 (N2b), Addendum 1 with its numbers and its remaining questions); ADR 0880
in full for the form; the test files on main `crates/rcfd-post/tests/si_beam_output.rs` (423 lines) and
`si_beam_output_bytes.rs` (114 lines), the test names of `sb_solid_output.rs` and `si_scaffold_output.rs`, the head of
`si_beam_layout.rs` (F-516, [ADR 0430](0430-f516-registration-beam-output-layout-refusal.md)), and rows C6, C7 and the
decision of ADR 0430; the library on main `crates/rcfd-post/src/solid_output.rs` (581 lines): `solid_fields` (line 90,
its length test at line 94 and its component test at lines 101 to 111), `has_beam` (line 181), `check_layout` (lines 187
to 220: the length test at line 189, and the layout tests ADR 0430 added at line 198, node count, and line 208, the first
node whose count differs), `beam_fields` (lines 224 to 293), `vtk_connectivity` (lines 433 to 446), `beam_vtu_string`
(line 450), `solid_vtu_string` (line 522, the beam branch at line 526); `verify_patch` of `scripts/push_main.py`; the check
of registrations in `scripts/process_report.py` (`sec_r`); the classes of [the tolerance table](../process/tolerances.md);
the list of committed `*.mutation.patch` files under `crates/rcfd-post/tests/` (one, `monitors_store_increment_adr0750`,
none for the beam output); the roadmap entry of F-512 (by a script).

Since ADR 0423 the code of its D2 refusal moved: F-516 (ADR 0430) put the length test and two layout tests into
`check_layout`, shared by the beam and the shell output, so "the `DofMap` equality check" of MU7 is, on main, the two
layout tests of `check_layout` (lines 196 to 219), the length test kept. No arithmetic was done for this registration
beyond the margins of the check table.

## Design

No design of its own. The design is ADR 0423 D1 to D3 (with ADR 0430 D1 for the layout refusal); the code is the library
on main and the test files on main, none changed. No new test is written: every clause has a test on main (the table
gives the assertion of each).

### The tests of the run

- T-A `a1_to_a6_beam_frame_written_and_read_back` (`si_beam_output.rs` line 234): A1 to A6 for F and F'.
- T-N `n1_n2_n3_refusals` (line 355): N1, N2, N3 (N3 with the set-up of ADR 0423 amendment 1, registered here from the
  start).
- T-N2b `n2b_same_count_other_layout_refused` (line 412): N2b, registered here from the start as MU7's catcher.
- T-B0 `b0_no_beam_hashes_at_the_base` and T-B1 `b1_no_beam_bytes_unchanged` (`si_beam_output_bytes.rs` lines 80, 91).
- T-B2: every test of `sb_solid_output.rs` (four tests) and `si_scaffold_output.rs` (two tests), unedited.

T-A and T-N print each row with `met` or `MISSED` (`Checks::at_most`, `holds`, lines 109 to 124) before the test's one
assertion (`Checks::finish`, line 125), so a miss of one row does not hide the others.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-post --release --test si_beam_output --test si_beam_output_bytes --test sb_solid_output --test si_scaffold_output -- --nocapture`

then once each `cargo test -p rcfd-post --release --lib` (B3) and `cargo test -p rcfd-api --release --test
baseline_hashes` (B4).

Every limit is ADR 0423's, unchanged. Estimates are ADR 0423's measured numbers (Addendum 1); a read-back error measured
there as 0 has no finite margin. The line is that of the assertion or of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1, a6 | F, F': `displacement` read back against `result.displacement(node)[0..3]` (T-A, line 250); `rotation` against `[3..6]`, NaN exactly at node 4 (lines 253 to 259) | `<= 1e-15` relative; NaN exact | the acceptance of F-512 ("within 1e-15"); ADR 0423 A1 | 0; NaN at node 4 | unbounded (estimate 0) | code verification |
| A2 | a2, a6 | F: `reaction`, `reaction_moment` read back, moment NaN at node 4, root moment nonzero (lines 263 to 277); F': both absent (line 279) | `<= 1e-15`; NaN and absence exact | the acceptance of F-512; ADR 0423 A2 | 0; as stated | unbounded (estimate 0) | code verification |
| A3 | a3 | F, F': 3 cells of type 3, offsets `2, 4, 6`, connectivity the element nodes (lines 286 to 298); 5 points, bits of the mesh nodes (line 300) | exact | ADR 0423 A3 (D3) | as stated | 1 | code verification |
| A4 | a4, a6 | F, F': `section_force_start`, `section_force_end` read back against `beam::section_forces` (lines 306 to 309) | `<= 1e-15` each | the acceptance of F-512; ADR 0423 A4 | 0 | unbounded (estimate 0) | code verification |
| A5 | a1 to a4 | F, F': point and cell array names and components exactly as ADR 0423 D3 (line 322) | exact | ADR 0423 A5 (D3) | as registered | 1 | code verification |
| A6 | a6 | F, F': `beam_fields` bit-equal to the result's quantities (line 334); the file of `write_solid_vtu` equal to `solid_vtu_string` (line 349) | exact | ADR 0423 A6 (D2) | equal | 1 | code verification |
| B1 | a5 | the six no-beam fixtures: FNV-1a 64 hash and length of `solid_vtu_string` equal to the values of ADR 0423 Addendum 0, recorded at `3cf27f63` (T-B1, lines 92 to 113) | exact | rule 3; ADR 0423 B1; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B2 | a5 | `sb_solid_output.rs` and `si_scaffold_output.rs` pass unedited | pass | rule 3; ADR 0423 B2 | pass | 1 | unchanged default output |
| B3 | a5 | `cargo test -p rcfd-post --release --lib`, unedited and passing | pass | rule 3 | pass | 1 | unchanged default output |
| B4 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` passes | pass | rule 3; the brief ("the defaults' bits") | pass | 1 | unchanged default output |
| B5 | a5 | `git diff 0c7b2152 --stat -- crates` lists only the committed mutation patch `crates/rcfd-post/tests/si_beam_output.mutation.patch` | as stated | rule 3 (no library or test line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-post` and `cargo clippy -p rcfd-post --release --all-targets
-- -D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli
--release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file,
and `python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0423's, with its limits (kind code verification), all in the registered run:

| Id | Check (test, line) | Expected | Estimate |
|---|---|---|---|
| N1 | a Tet4 block and a separate Beam2 block: `solid_vtu_string` and `beam_fields` refused (T-N, line 378) | both messages contain `Beam2` and `ADR 0423` | refused, as expected |
| N2 | F with `DofMap::uniform(5, 3)` (15 unknowns against 27): refused (line 388) | the message contains `displacement`; `beam_fields` refuses | refused |
| N3 | the Hex8 box with `DofMap::from_counts([6, 0, 3, ...])` (ADR 0423 amendment 1's set-up) (line 402) | the message contains `node 0 has 6 components; the solid output writes 3` | as expected |
| N2b | F with `DofMap::from_counts([6, 6, 6, 3, 6])` (27 unknowns, another layout) (T-N2b, line 418) | the message contains `displacement`; `beam_fields` refuses | refused |

The mutations are ADR 0423's MU1 to MU7, written now against main (lines of `solid_output.rs` at 0c7b2152). The catching
rows are fixed here from ADR 0423's measured table of mutations; MU7's is N2b, registered here from the start:

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 | `beam_fields` line 256: `rotation` copied from `u[0..3]` | A1, A6 |
| MU2 | `beam_fields` line 270: `reaction_moment` copied from `r[start..start + 3]` | A2, A6 |
| MU3 | `beam_fields` line 283: `section_force_end` written from `s.start` | A4, A6 |
| MU4 | `beam_fields` line 258: the rotation at a three-unknown node written as `0.0` instead of NaN | A1, A6 |
| MU5 | `solid_vtu_string` line 526: the beam branch taken for every model (its condition made always true) | B1, N3, B2 |
| MU6 | `vtk_connectivity` line 442: the nodes of a Beam2 element written in reverse order | A3 |
| MU7 (committed, rule 16) | `check_layout` lines 196 to 219: the two layout tests removed, the length test kept | N2b |

MU7 is committed as `crates/rcfd-post/tests/si_beam_output.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-post --target-dir target/mutation --test si_beam_output
n2b_same_count_other_layout_refused` (the test of N2b, which exists on main and runs: under MU7 the result in another
layout is written and `unwrap_err` meets an `Ok`).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation`, apart from
the worktree's target, so no mutant binary meets an unpatched run. For each, `cargo test -p rcfd-post --release
--target-dir target/mutation --no-fail-fast --test si_beam_output --test si_beam_output_bytes --test sb_solid_output
--test si_scaffold_output -- --nocapture` is run once, and the rows that print `MISSED` and the tests that fail are
recorded. MU7 is applied in the copy by `git apply` of the committed patch, and its first line's command is run there as
well. A mutation is caught if a row it must be caught by misses or its test fails. A mutant that does not compile is not a
run and is reported as such. Separately, every committed `crates/*/tests/*.mutation.patch` (and any other committed
`*.mutation.patch`) is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 90000

(Expected done: the library and the test files are those that met every row in ADR 0423's and ADR 0430's runs, and N2b,
which caught MU7 there, is registered from the start. No further registration. No heavy run: four ordinary release test
targets, the crate's unit tests and `baseline_hashes`; the mutation builds rebuild `rcfd-post` in one copy. No question for
the maintainer expected. Bytes to read: the brief's reading list 37835, the test files and the library about 45000, ADR
0880 for the form.)

## Decision rule

- **done** for F-512: A1 to A6, B1 to B5 hold in their single registered run, with no amendment of this registration;
  every control N1, N2, N3, N2b as expected; and each of MU1 to MU7 is caught by at least one of the rows it must be caught
  by.
- **partial**: otherwise, with the beam path written (A3 holds): a row missed (recorded as a miss with its number and
  cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item
  stays partial), a row met only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the beam path does not write (A3 does not hold) or the test files could not be run.

## What is not covered

- What ADR 0423 lists under "Limits (not covered)": L1 models mixing Beam2 with solid or shell blocks (refused); L2 section
  forces at the two end sections only, in local axes; L3 the output of modal and transient results of beam models; L4
  Shell4 output (since written by F-521, ADR 0437, not this item's).
- The refusal text of a layout mismatch (ADR 0423 remaining question 2) was F-516's (ADR 0430) and is not checked here
  beyond N2b's `displacement`.

## Addendum 1: results (2026-11-30)

Commits: the registration da654932 (alone); the committed mutation MU7, c5fb18c6 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at
c5fb18c6 (log `f512-beam-results-output-unamended-scratch/run1.log`): `si_beam_output` 3 passed, `si_beam_output_bytes`
2 passed, `sb_solid_output` 4 passed, `si_scaffold_output` 2 passed, 0 failed, 0 ignored, no row printed `MISSED`.
B3 and B4 made once each (logs `run2_lib.log`, `run3_bh.log`). Every number below is the one those runs printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | `<= 1e-15`; NaN exact | F and F': displacement `0`, rotation `0`; rotation NaN exactly at node 4, finite at 0 to 3 | yes |
| A2 | `<= 1e-15`; NaN and absence exact | F: reaction `0`, reaction_moment `0`, NaN at node 4, root moment nonzero; F': both absent | yes |
| A3 | exact | F and F': 3 cells, types `3, 3, 3`, offsets `2, 4, 6`, connectivity `0 1 1 2 2 3`; 5 points, node bits | yes |
| A4 | `<= 1e-15` each | F and F': section_force_start `0`, section_force_end `0` | yes |
| A5 | exact | F: points displacement 3, rotation 3, reaction 3, reaction_moment 3; F': displacement 3, rotation 3; cells section_force_start 6, section_force_end 6 | yes |
| A6 | exact | F and F': `beam_fields` bit-equal; file equal to string | yes |
| B1 | exact | all six fixtures: hash and length equal to Addendum 0 of ADR 0423 (for example Hex8 reactions `0x63fed7daa56f1a63`, 15571) | yes |
| B2 | pass | `sb_solid_output` 4 passed, `si_scaffold_output` 2 passed, files unedited | yes |
| B3 | pass | `rcfd-post --lib`: 31 passed, 0 failed | yes |
| B4 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own record, unchanged) | yes |
| B5 | as stated | `git diff 0c7b2152 --stat -- crates`: the patch file only (35 lines) | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| N1 | names `Beam2` and `ADR 0423` | `block 0 is Tet4 in a model with Beam2 blocks; ... a follow-up of ADR 0423` (both calls) | yes |
| N2 | names `displacement` | `key 'displacement': length 15, expected 27` | yes |
| N3 | `node 0 has 6 components; the solid output writes 3` | that text | yes |
| N2b | names `displacement` | `node 3 has 3 unknowns in the result and 6 in the model; ... (27) in another layout` | yes |

`python scripts/fmt_check.py rcfd-post`: 67 target files in 2 batches, exit 0. `cargo clippy -p rcfd-post --release
--all-targets -- -D warnings`: clean (exit 0). All 132 committed `*.mutation.patch` files apply to the branch head
(`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of c5fb18c6, `mutate.py`, `run_mut.sh` and `run_mut_b.sh` in the scratch
folder, target `target/mutation` in the copy, one `Compiling rcfd-post` per mutant in each log; each mutant run once
with `--no-fail-fast`; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by (rows that printed `MISSED`, or tests that failed) | As registered |
| --- | --- | --- | --- |
| MU1 rotation from `u[0..3]` | A1, A6 | A1 rotation (`1.1207`, F and F'), A6 | yes |
| MU2 reaction_moment from components 0 to 2 | A2, A6 | A2 reaction_moment (`1.0827`), A6 | yes |
| MU3 section_force_end from `.start` | A4, A6 | A4 section_force_end (`0.62143`, F and F'), A6 | yes |
| MU4 rotation 0 instead of NaN | A1, A6 | A1 NaN positions (F and F'), A6 | yes |
| MU5 beam branch for every model | B1, N3, B2 | B0 and B1 (refused), N3 (`the model has no Beam2 block`), all four `sb_solid_output` tests | yes |
| MU6 Beam2 nodes reversed | A3 | A3 (connectivity `1 0 2 1 3 2`, F and F') | yes |
| MU7 layout tests removed (committed) | N2b | N2b (`unwrap_err` on an `Ok`, line 416); the patch's own first-line command failed in the copy (exit 101) | yes |

**Deviations.** Two, both in the mutation step; no registered test, limit or row changed and no registered run repeated.
(1) The first `mutate.py` failed before writing any file (`write_text` of this Python has no `newline` argument), so
the first pass over MU1 to MU6 (`mut_MU1.log` to `mut_MU6.log`) built no mutant: those runs tested the unchanged
source and are not mutant runs. The script's file writes were corrected (the substitutions, sites and catching rows
unchanged), the runner made to stop at a mutation that does not apply, and MU1 to MU6 were then built and run once each
(`mut_MU1b.log` to `mut_MU6b.log`); the copy's source was checked equal to the worktree's after the last restore. MU7
(applied by `git apply`) ran in the first pass. (2) The registered span of MU7, "lines 196 to 219", includes the
`Ok(())` at line 219; the patch removes lines 196 to 218 and keeps `Ok(())`, which is the registered mutation (the two
layout tests removed, the length test kept); removing line 219 too would not compile. `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run
after this addendum is committed, and their results are in the report to the lead.

What was not run: the whole `rcfd-post` suite and the workspace (the lead's gate); `si_beam_layout.rs` (F-516's,
not registered here).

Size (actual): done; 0; 0; 0; 95000

**Decision by the registered rule: done.** A1 to A6 and B1 to B5 hold in their single registered run, with no amendment
of this registration; N1, N2, N3 and N2b as expected; the defaults are bit-identical (B1, B4); each of MU1 to MU7 is caught
by a row it had to be caught by. MU7, uncaught by ADR 0423's registered checks, is caught by N2b, registered here before
its run. The failed first pass of the mutation script is disclosed above for the lead to weigh.

### Open questions for the maintainer

None. No question of scope came up: mixed beam and solid output, interpolated or global-axis section forces and the
modal and transient output of beam models are outside F-512 (ADR 0423, "Limits (not covered)").

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0885, 2026-11-30, done: ADR 0423's checks run again on main as registered, with N2b registered from the start as the catcher of MU7 and no amendment and no change of library or test; a model of Beam2 elements is written with displacement, rotation, reaction and reaction_moment point arrays, VTK_LINE cells and section_force_start and section_force_end cell data, every array read back with error 0 (limit 1e-15); the six no-beam fixtures keep the FNV-1a hashes and lengths of 3cf27f63 and baseline_hashes passes; all seven mutations caught, MU7 by N2b (committed as a patch).
