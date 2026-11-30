# ADR 0939: F-1022 registration: ADR 0935's checks of the region-role evaluation set run again in their corrected form, with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-1022 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0935's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1022-region-roles-unamended.md` ([the brief](briefs/f1022-region-roles-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1022-region-roles-unamended`,
at the brief's commit 8c3cb972 (an ancestor of `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1022-region-roles-unamended-scratch`. This is a further registration of roadmap item F-1022
under rule 13; its parent is
[ADR 0935](0935-f1022-registration-region-role-eval-set-and-scorer.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-1022 (read from `docs/roadmap.json` by a script), unchanged:

> At least four meshes in a test-data folder, each with a ground-truth file naming every region's role (kind, the feature that uses it, its pair partner): a rotor sector with a rotational periodic pair and a blade wall, a 360-degree rotor-stator pair with a rotor cell zone and two interface patches, a solid blade with root and wetted node sets, and a CAD-style export whose regions carry only entity_<dim>_<tag> names; every mesh comes from rcfd's generators, its OpenFOAM writer or a hand-written file, and no third-party geometry is used without its licence named in the ADR; a scorer reads a role assignment as JSON and prints per-region correct, wrong and missing counts and the share correct; the score of the name guess (rcfd_io::common::guess_kind) is recorded as a baseline with no pass limit, and a recorded session of a real client, if made, is evidence, not a check.

Its gap: "Every check holds, but C2a held only after amendment 3 (its first condition put on face centres, which lie
inside the cylinder) and the sector spec only after amendments 1 and 2; by the registered rule the item is partial."

The lead's decision of 2026-11-30 (in the brief): ADR 0935's checks are run again on main, registered from the start in
their corrected form (the sector spec S1 of ADR 0935 amendment 2; C2a as R1c of amendment 3, on the blade's face nodes),
the other checks and the mutations as ADR 0935 registered them, limits unchanged; no code or data change and no
amendment, as ADRs [0855](0855-f683-registration-adr-0611-checks-run-unamended.md),
[0856](0856-f633-registration-adr-0567-checks-run-unamended.md) and
[0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). ADR 0935's clauses are kept: **a1** at least
four meshes in a test-data folder, each with a ground-truth file naming every region with kind, feature and partner;
**a2** the four named meshes (i) rotor sector, (ii) 360-degree rotor-stator pair, (iii) solid blade with node sets, (iv)
CAD-style export with `entity_<dim>_<tag>` names; **a3** every mesh from rcfd's generators, its OpenFOAM writer or a
hand-written file (no third-party geometry, so no licence is named); **a4** the scorer; **a5** the `guess_kind` baseline,
recorded with no pass limit; **a6** a recorded client session, if made, is evidence: none is made here, so a6 has no row.
Scope that ADR 0935 names as not covered is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0935 in full (the acceptance and clauses a1 to a6, D1
to D6, the role table, the checks C1 to B3, the mutations MU1 to MU6, the decision rule, amendments 1 to 3, Addendum 1
and the lead's answers); the test file on main `crates/rcfd-io/tests/f1022_region_role_eval.rs` in full (577 lines); the
library module `crates/rcfd-io/src/region_roles.rs` in full (327 lines); in the support module
`crates/rcfd-io/tests/region_roles_support/mod.rs` the sector specs and `rotor_sector` (lines 57 to 117) and
`write_set`, `mesh_files`, `read_mesh`, `load_truth` (lines 355 to 400); the example
`crates/rcfd-io/examples/region_role_eval.rs` (59 lines); the committed patch
`crates/rcfd-io/tests/f1022_region_role_eval.mutation.patch` (MU1, its first line
`# expect-fail: cargo test --release -p rcfd-io --target-dir target/mutation --test f1022_region_role_eval scorer_counts_correct_wrong_missing_and_share`);
the list of files in the data directory `crates/rcfd-io/tests/data/region_roles/`; the history of these files (last
change 61ee9e84, ADR 0935's own); ADR 0874 for the form (lines 1 to 240); the rows "Bit-identity of default output" and
"Same discrete problem by two routes" of [the tolerance table](../process/tolerances.md); the mutation script of ADR 0935
in its scratch folder (`f1022-region-role-eval-set-scratch/mutants.py`), whose text replacements are taken below
unchanged; the roadmap entry of F-1022 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0935's measured
number). No published source is used: the set and its scorer are ADR 0935's, defined from first principles there.

## Design

No design of its own. The design is ADR 0935 D1 to D6 and its role table; the code and the data are those on main, none
changed. No new test is written: every clause of the acceptance has a test on main, and the corrected C2 test that ADR
0935 added by amendment 3 is on main as `eval_set_covers_the_four_required_meshes_corrected` (line 212) and is
registered here from the start. The sector mesh is spec S1 of ADR 0935 amendment 2 (`n_up 2, n_chord 3, n_down 2,
n_side 4, n_mid 1, n_span 3, n_gap 3, n_bl 1, growth 1.2, Height(2e-3), trunc_le 0.02, trunc_te 0.01`, blade B of ADR
0065), which `sector_specs()` on main (support module line 58) puts first; row C0 checks that S1 is the spec the generator
accepts and that it makes the committed files (with C3).

The ignored record `eval_set_covers_the_four_required_meshes_known_miss` (line 73, ADR 0935's R1 miss of C2a on face
centres) is held by rule 2 and not run.

### The tests of the run

All non-ignored tests of `f1022_region_role_eval.rs`; each row prints its value and `met` or `MISSED` (`row`, line 14)
before the test's one assertion, so a miss of one row does not hide the others of its test:

- T1 `eval_set_ground_truth_names_every_region` (line 29): C1 (rows at lines 31 and 39, assertion line 49).
- T2c `eval_set_covers_the_four_required_meshes_corrected` (line 212): C2a (row line 249), C2b (line 286), C2c (line
  310), C2d (line 342); assertion line 350.
- T3 `eval_set_files_regenerate_from_rcfd_code` (line 355): C3 (rows lines 367 and 392, assertion line 400).
- T4 `scorer_counts_correct_wrong_missing_and_share` (line 419): C4a (row line 450), N1 (line 459); assertion line 460.
- T5 `scorer_refuses_malformed_input` (line 465): N3 (row line 488, assertion line 490).
- T6 `coverage_reports_unnamed_and_absent_regions` (line 495): N2 (row line 507, assertion line 517).
- T7 `guess_kind_baseline_is_recorded` (line 522): C5a (row line 544), C5b (line 556); assertion line 576.

## Checks

The registered runs, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after `python scripts/fmt_check.py rcfd-io` and
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings` (the crate of the tests; no file of it changes):

- R0: `cargo run -p rcfd-io --release --example region_role_eval -- write <scratch>/set` (the set written into the
  scratch folder, not the repository; it prints the sector spec used and its cell count).
- R1: `cargo test -p rcfd-io --release --test f1022_region_role_eval -- --test-threads=1 --nocapture`.
- R1b: `cargo run -p rcfd-io --release --example region_role_eval -- score <dir>/rotor_stator_360.truth.json <dir>/rotor_stator_360.truth.json`
  and `... -- baseline <dir>/rotor_sector.truth.json <dir>/rotor_stator_360.truth.json <dir>/solid_blade.truth.json <dir>/cad_export.truth.json`
  (`<dir>` the data directory).
- R2: `cargo test -p rcfd-io --release --lib`; `cargo test -p rcfd-io --release --test gmsh_samples`;
  `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0935's, unchanged (C2a's radius condition in the form of its amendment 3). Estimates are ADR 0935's
measured numbers of its final runs (R1c for C2a); margins are limit over estimate where both are numbers, else 1.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C0 | a2 (i), a3 | R0: the first spec of `sector_specs()` (S1 of ADR 0935 amendment 2) is accepted by `build_sector_mesh` and used; with C3, the committed `rotor_sector` files are the ones S1 makes | `spec S1` printed | the brief (S1 from the start); ADR 0935 amendment 2 | S1, 369 cells | 1 | code verification |
| C1 | a1 | T1 (rows lines 31, 39): at least 4 truth files; each mesh read by `openfoam::read_dir` or `gmsh::read_file`; `coverage` lists no region of the mesh absent from the truth and no truth name absent from the mesh; every truth region has kind, feature and entity | 4 or more meshes, 0 differences | the acceptance of F-1022 (a1) | 4 meshes, 0 | 1 | code verification |
| C2a | a2 (i) | T2c (line 249): `rotor_sector` truth has `seam_lo`, `seam_hi` periodic, each the other's partner, and a `wall` patch `blade`; every node of every `blade` face has radius in `[0.10 (1 - 1e-12), 0.30 (1 + 1e-12)]`; seam face counts equal; rotation by `+2 pi / 5` or `-2 pi / 5` (smaller worst case) maps every `seam_lo` face centre within `1e-8 * 0.30` of a `seam_hi` face centre | as stated; radii to `1e-12` relative; distance `3e-9` | the acceptance (a2); ADR 0935 C2a and amendment 3; tolerance table, "Same discrete problem by two routes" | holds; `2.22e-16` | 1.35e7 (distance) | code verification |
| C2b | a2 (ii) | T2c (line 286): `rotor_stator_360` truth has one `rotor_zone` cell zone and two `interface` patches each the other's partner; zones `rotor` and `stator` partition the cells; rotor cell centres `r < 0.10`, stator's `r > 0.10`; point azimuths fill 12 bins of 30 degrees; both interface patches have faces | as stated | the acceptance (a2) | holds | 1 | code verification |
| C2c | a2 (iii) | T2c (line 310): `solid_blade` truth has a `solid_zone` cell zone, `node_set` `root` of kind `fixed_support`, `node_set` `wetted` of kind `load_surface`; zone `blade` holds every cell; every `root` face centre has `abs(z) <= 1e-12`; `root` and `wetted` hold every boundary face | as stated | the acceptance (a2) | holds | 1 | code verification |
| C2d | a2 (iv) | T2c (line 342): `cad_export.msh` has no `$PhysicalNames`; every region of the mesh read matches `entity_<2 or 3>_<integer>` | as stated | the acceptance (a2) | holds | 1 | code verification |
| C3 | a3 | T3 (lines 367, 392): the code of D2 and D3 makes every mesh file again into `CARGO_TARGET_TMPDIR`; each equals the committed file token by token (words exact, numbers within `1e-12 * max(1, abs(a))`); the data directory holds no file but these and the four truth files | 0 differing tokens, 0 other files | the acceptance (a3); tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | 0 | 1 | code verification |
| C4a | a4 | T4 (line 450): 5-region truth, assignment with 2 correct, 1 wrong kind, 1 wrong partner, 1 missing, 1 name not in the truth: correct 2, wrong 2, missing 1, unknown 1, share 0.4 exactly; one report line per truth region, the wrong ones naming the field; the summary line | exact counts, as stated | the acceptance (a4); ADR 0935 D4 | exact | 1 | code verification |
| C4b | a4 | R1b: the example scores `rotor_stator_360.truth.json` against itself: 8 lines, `correct 8 wrong 0 missing 0 unknown 0 share 1` | as stated | the acceptance (a4) | as stated | 1 | code verification |
| C5a | a5 | T7 (line 544): `guess_kind_assignment` on `inlet_main`, `outlet`, `side_wall`, `hub`, `symmetry_plane`, `frontAndBack` gives exactly `inlet`, `outlet`, `wall`, no entry, `symmetry`, `empty`, each with feature `boundaries` and no partner | as stated | the acceptance (a5); ADR 0935 D5 | as stated | 1 | code verification |
| C5b | a5 | T7 (line 556) and R1b: the baseline's correct, wrong, missing and share per mesh and over the four, printed and recorded; T7 asserts only that each mesh's counts sum to its truth regions | none (recorded); counts sum | the acceptance (a5: no pass limit) | 4 of 29 | none | code verification |
| N1 | a4 | T4 (line 459), negative control: the name not in the truth counted as unknown, neither correct nor wrong | as stated | ADR 0935 D4 | as stated | 1 | code verification |
| N2 | a1 | T6 (line 507), negative control: truth without `rotor` gives `rotor` unnamed; with an added `ghost` gives `ghost` absent; unchanged gives nothing | as stated | the acceptance (a1, "every region") | as stated | 1 | code verification |
| N3 | a4 | T5 (line 488), negative control: malformed JSON, kind `blade`, feature `boundary`, a name given twice, each refused with an error that names it | each refused | ADR 0935 D4 | each refused | 1 | code verification |
| B1 | defaults | `git diff 8c3cb972 --stat` lists only this ADR and `docs/roadmap/proposals/0939-F-1022.json` | as stated | the brief (owned files; no code or data change); rule 3 | as stated | 1 | unchanged default output |
| B2 | defaults | R2: `rcfd-io --lib` and `gmsh_samples` pass, none edited | pass | rule 3; rule 7 | pass | 1 | unchanged default output |
| B3 | defaults | R2: `baseline_hashes` passes | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`),
`python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is
made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are N1 to N3 above. The mutations are ADR 0935's six, of `crates/rcfd-io/src/region_roles.rs`
(lines of 8c3cb972), each by the exact text replacement of ADR 0935's script:

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | `score`: correct when the kind alone matches; lines 221 and 224 `if a.feature != ...` and `if a.partner != ...` become `if false && ...` | C4a |
| MU2 | `score`: line 215 `None => Outcome::Missing` becomes `None => Outcome::Wrong(vec!["absent".into()])` | C4a |
| MU3 | `score`: line 254 the share `correct / truth regions` becomes `correct / max(1, correct + wrong)` | C4a |
| MU4 | `guess_kind_assignment`: line 315 `_ => continue` becomes `_ => "wall"` | C5a |
| MU5 | `coverage`: line 297, the cell zones added to the mesh's names, removed | N2 |
| MU6 | `check_role`: line 114 the kind test becomes `if false && ...` (any kind accepted) | N3 |

MU1 is already committed as `crates/rcfd-io/tests/f1022_region_role_eval.mutation.patch` by ADR 0935 (its first line
above names the test `scorer_counts_correct_wrong_missing_and_share`, which exists and runs); no further patch is
committed. The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (the
registration commit) in the scratch folder, made a git repository; each old text is checked to occur once, `git diff
--stat` in the copy shows the changed source before each run, and the source is restored before the next. All are built
in the copy's `target/mutation`. MU0, the copy without a mutation, runs first and must pass. Each mutant runs once
`cargo test --release -p rcfd-io --target-dir target/mutation --test f1022_region_role_eval --no-fail-fast -- --test-threads=1`,
and the rows that print `MISSED` are recorded; a mutant that does not compile is not a run and is reported. MU1 is also
applied by `git apply` of the committed patch and its first line's command run in the copy. Every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 170000

(Expected done: the code and data are those of ADR 0935's final runs, which met every row; no amendment is expected. No
further registration, no heavy run, no question for the maintainer expected. Bytes to read: the brief's 52527 plus the
test file, the module, parts of the support module, ADR 0874 and the mutation script.)

## Decision rule

- **done** for F-1022: every clause holds in its registered run (every row C0 to C5b and every control N1 to N3 met) with
  no amendment of this registration; the defaults are bit-identical (B1 to B3); and each of MU1 to MU6 is caught by the
  check it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run or not decided, or a mutation not caught by the row it must be caught by.
- **todo**: the test file or the example could not be built, or a default (B1 to B3) changes.

## What is not covered

- What ADR 0935 lists under "What is not covered": a recorded session of a real client (a6); the score of
  `inspect_mesh`'s suggestions (F-1023); meshes from the Fluent reader, polyhedral or tetrahedral cells and face zones; a
  solid case run on `solid_blade.msh` (F-1028).
- The ignored record `eval_set_covers_the_four_required_meshes_known_miss`, held by rule 2, is not run.

## Addendum 1: results (2026-11-30)

Commits: 76e3403e (this registration, alone); this addendum with the proposal file `docs/roadmap/proposals/0939-F-1022.json`.
No code, data or test file changed, nothing was amended, and no further mutation patch was committed (MU1's is ADR
0935's). Each registered run was made once at 76e3403e, with `CARGO_TARGET_DIR` in the scratch folder and
`CARGO_BUILD_JOBS=8`; logs `clippy.log`, `r0.log`, `r1.log`, `r1b.log`, `r2.log`, `mutants.out` and `mutants.log` in
`f1022-region-roles-unamended-scratch`. Before the runs `python scripts/fmt_check.py rcfd-io` (21 files, exit 0) and
`cargo clippy -p rcfd-io --release --all-targets -- -D warnings` (exit 0, no warning). R1: 7 passed, 0 failed, 1 ignored
(the known-miss record of ADR 0935, not run). Every number below is the one the runs printed; each equals ADR 0935's
Addendum 1.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C0 | `spec S1` printed | R0: `rotor_sector: spec S1 of ADR 0935 amendment 2, 369 cells` (and the same line in T3) | yes |
| C1 | 4 or more meshes, 0 differences | 4 truth files; 8, 8, 3 and 10 regions, none unnamed or absent, roles filled | yes |
| C2a | as stated | pair and blade wall in the truth; 108 blade face nodes with radii in `[0.10, 0.30]` to `1e-12`; seams 42 and 42; worst rotated distance `2.2247955386312803e-16` (limit `3e-9`) | yes |
| C2b | as stated | one rotor zone, interface pair partnered, zones partition 112 cells, rotor inside and stator outside `r = 0.10`, 12 of 12 azimuth bins, both interface patches with faces | yes |
| C2c | as stated | solid zone, root and wetted node sets in the truth; zone holds 12 of 12 cells; 3 root faces at `z = 0`; root + wetted = 38 of 38 boundary faces | yes |
| C2d | as stated | no `$PhysicalNames`, 10 regions, all `entity_<dim>_<tag>` | yes |
| C3 | 0 differing tokens, 0 other files | 14 mesh files regenerated, 0 differing tokens; 18 files, none other, none lacking | yes |
| C4a | exact counts | correct 2, wrong 2, missing 1, unknown `zz`, share 0.4; per-region outcomes and report lines as stated | yes |
| C4b | as stated | R1b: 8 region lines, all correct, and `correct 8 wrong 0 missing 0 unknown 0 share 1` | yes |
| C5a | as stated | 5 entries as stated (`hub` none) | yes |
| C5b | none (recorded) | `rotor_sector` 2 of 8 (0.25), `rotor_stator_360` 2 of 8 (0.25), `solid_blade` 0 of 3, `cad_export` 0 of 10; 4 of 29 (0.13793103448275862) in all; no wrong label; T7's sums hold; R1b's baseline prints the same | recorded |
| N1 | as stated | `zz` only as unknown | yes |
| N2 | as stated | unchanged: none; without `rotor`: `rotor` unnamed; with `ghost`: `ghost` absent | yes |
| N3 | each refused | malformed JSON, kind `blade`, feature `boundary`, `a` twice: each refused, naming it | yes |
| B1 | as stated | `git diff 8c3cb972 --stat`: this ADR and the proposal file only | yes |
| B2 | pass | `rcfd-io --lib` 32 passed; `gmsh_samples` 1 passed; none edited | yes |
| B3 | pass | `baseline_hashes` 3 passed, 1 ignored (existing) | yes |

Mutations, on one `git archive` copy of 76e3403e in `target/mutation`. MU0 passed (7 passed, 1 ignored); every mutant
compiled, and `git diff --stat` showed `region_roles.rs` changed before each run:

| Id | Must be caught by | Result |
|---|---|---|
| MU1 | C4a | caught (correct 3, wrong 1, share 0.6) |
| MU2 | C4a | caught (wrong 3, missing 0) |
| MU3 | C4a | caught (share 0.5) |
| MU4 | C5a | caught (6 entries) |
| MU5 | N2 | caught (N2 missed: `rotor`, `stator` absent; C1 missed on all four meshes) |
| MU6 | N3 | caught (kind `blade` accepted) |

Under MU6, T3 also failed, with `set written: Io("There is not enough space on the disk. (os error 112)")`: drive E: of
the shared machine had filled (0 bytes free when looked at). It is not a result of the mutant and not a catcher of it.
After the six mutants, the committed patch MU1 applied by `git apply` (exit 0, `region_roles.rs` 2 lines changed), but its
first line's command did not compile (`rustc-LLVM ERROR: IO failure on output stream: no space on device`): by the
registration that is not a run, and it was not made again; MU1 was caught by C4a in the script's run above. The copy was
then deleted to free space. All 147 committed `crates/*/tests/*.mutation.patch` files apply to the branch head
(`git apply --check`).

By rule 7: `cargo test -p rcfd-cli --release --test docs_site` 2 passed (on this addendum before its commit);
`python scripts/roadmap_proposals.py check --start 1127` on the proposal file: `F-1022: partial -> done; gap removed`,
exit 0; `python scripts/process_report.py --check` is run after this commit and its output is in the report.

Deviations: none from the registered checks or limits; the one extra command of the committed patch was not a run (disk
full, above). Not run: a session of a real client (a6); the ignored record of ADR 0935. Actual size: done; 0 further
registrations; 0 heavy runs; 0 questions; about 175000 bytes read.

Decision by the registered rule: **done**. Every row C0 to C5b and every control N1 to N3 held in its registered run
with no amendment, the defaults are bit-identical (B1 to B3) and each of MU1 to MU6 was caught by the check it must be
caught by.

Open questions for the maintainer: none; no question of scope arose.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0939, 2026-11-30, done: ADR 0935's checks run again on main in their corrected form from the start (sector spec S1, C2a on the blade's face nodes), with no amendment and no change of code, data or test; the four meshes and truth files hold every row (S1 accepted, 369 cells; 29 regions all named; 108 blade nodes in [0.10, 0.30], seam rotation 2.22e-16 against 3e-9; files regenerate with 0 differing tokens; scorer counts exact), the guess_kind baseline scores 4 of 29 (no limit), defaults bit-identical, six of six mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

No open questions. Merged at 8adf1dba; F-1022 recorded done.
