# ADR 0876: F-593 registration: ADR 0852's checks of the fan blade and the centrifugal load in the solid case file, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-593 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0852's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f593-fan-blade-case-unamended.md` ([the brief](briefs/f593-fan-blade-case-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f593-fan-blade-case-unamended`, at the brief's commit 9fb2f053 (equal to `origin/main` when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f593-fan-blade-case-unamended-scratch`. This is a further registration of roadmap item
F-593; its parents are [ADR 0505](0505-f593-registration-library-fan-blade-mesher-in-rcfd-fem-builders.md) (the library
blade mesher) and [ADR 0852](0852-f593-registration-fan-blade-and-centrifugal-load-in-the-solid-case-file.md) (the case
file keys), whose checks it runs again. The file name follows rule 13's form `NNNN-fMMM-registration-...`; the brief wrote
the item as `f-593`.

## The item and the lead's decision

The acceptance of F-593 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. rcfd_fem::builders gains the structured Tet10 blade mesh of ADR 0500 D1 for an AxialFan with given divisions, with the sets hub, tip, pressure and suction; the solid case file gains a centrifugal load (axis, origin, speed) and a mesh source fan_blade (a ComputerFan or its defaults, the blade index and the divisions); the F-387 blade run from a file gives the bits of the library run, the existing solid-case and schema tests pass unedited, and docs/solid-case-file.md and docs/structural-solver.md describe the keys.

Its gap: "Partial by the status rule only (agent rules, rule 8): the refusal checks RF 8 and RF 12 missed in the
registered run on two faults of the test (a list item's path, a line marker) and were met only after amendment 1 of ADR
0852; every other check met."

The lead's decision of 2026-11-29 (in the brief): ADR 0852's checks are run again on main, with the corrected RF 8 and RF
12 registered from the start and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The acceptance's clauses:

- **c0** every limit not stated is registered before the run (this ADR);
- **c1** `rcfd_fem::builders` gives the structured Tet10 blade mesh of ADR 0500 D1 for an `AxialFan` with given
  divisions, with the sets `hub`, `tip`, `pressure`, `suction` (ADR 0505's half);
- **c2** the solid case file's centrifugal load (`axis`, `origin`, `speed`);
- **c3** the mesh source `fan_blade` (a `ComputerFan` or its defaults, the blade index, the divisions);
- **c4** the F-387 blade run from a file gives the bits of the library run;
- **c5** the existing solid-case and schema tests pass unedited;
- **c6** `docs/solid-case-file.md` and `docs/structural-solver.md` describe the keys.

Scope that ADR 0852 names as not covered is not this work's (the brief).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0852 in full (the keys D1, the files D2, the models D3,
the check table, the 27 refusals, the controls NC1 to NC3, the mutations MU1 to MU8, the decision rule, amendment 1 with
its diagnosis of RF 8 and RF 12, Addendum 1, the answers of the lead); ADR 0505's headings, decision rule and the head of
its Addendum 1; [ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form; the test file on main
`crates/rcfd-api/tests/solid_case_fan_blade_f593.rs` in full (710 lines) and its committed patch
`solid_case_fan_blade_f593.mutation.patch` (MU1); the names and assertion lines of
`crates/rcfd-fem/tests/sb_fan_blade_builder.rs` (ADR 0505; tests at lines 462 and 619, `finish` at 573 and 644);
`crates/rcfd-api/tests/f616_superelement_case_default_bits.rs` lines 60 to 130 (its schema digest `S1` and its
procedure); `crates/rcfd-api/src/solid_case.rs` at the sites of the mutations (`fan`, lines 801 to 807; the box branch's
refusal of `fan` and `blade`, lines 867 to 871; the refusal of `set` with a centrifugal load, lines 997 to 1000; the
`fan_blade` branch of `mesh`, lines 1206 to 1225; the centrifugal load in `build`, lines 1381 to 1385); the history of the
test file (`git log --full-history`: changed last by the lead at merge ea8f9f74, the digests of G1 re-recorded as an
additive edit for F-621's keys); the last merge rows of `docs/process/ledger.tsv` (every merge after ea8f9f74 ran
`f616_superelement_case_default_bits` and passed, so `schema()` has not changed under that procedure since); the roadmap
entry of F-593 (by a script). `git apply --check` of the committed patch on 9fb2f053: it applies.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0852's measured number,
or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0852 D1 to D3 (the keys, the files, the models) and ADR 0505 (the builder); the
code is the library on main and the test files on main, none changed. No new test is written: every clause has a test on
main (the table below gives the assertion of each). The corrected RF of ADR 0852 amendment 1 is on main as
`rf_refusals_corrected` (line 412; RF 8's path `mesh.divisions.1` at line 592, the marker's line by `line_starting`, line
368) and is registered here from the start. Its predecessor `rf_refusals` (line 405) is ADR 0852's ignored record and is
not run (rule 2). A mutation patch is committed already (MU1, by ADR 0852), so none is added.

The schema digests of G1 are those on main: `S1_F616 = 0x5cf897b9378cb73e` and `S1_F889 = 0x3438264b24364046` (lines 32
and 33), as the lead re-recorded them at ea8f9f74 (the brief).

## Checks

The registered run is, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. R1: `cargo test -p rcfd-api --release --test solid_case_fan_blade_f593 -- --test-threads=1 --nocapture` (the tests
   `fb_blade_file_against_library`, `c_rotating_bar`, `rf_refusals_corrected`, `g_schema_and_page`; the ignored record
   `rf_refusals` is not run);
2. R2: `cargo test -p rcfd-fem --release --test sb_fan_blade_builder -- --test-threads=1 --nocapture` (row L1);
3. R3: `cargo test -p rcfd-api --release --lib --test baseline_hashes --test sb_solid_case --test sb_solid_case_iterative
   --test f616_superelement_case --test f616_superelement_case_default_bits --test solid_case_reduction_keys_f889 --test
   sb_solid_case_tet10_floor_adr0849` (row B1);
4. R4: `cargo test -p rcfd-workspace --release --test solid_run_f990` (row B1).

Each row prints its number and `met` or `MISSED` (`Checks::holds`, `at_most`, lines 47 to 56) before the test's one
assertion (`Checks::finish`, line 58), so a miss of one row does not hide the others of its test; a non-finite value is a
miss (line 54). Every limit is ADR 0852's (or ADR 0505's for L1), unchanged. Estimates are ADR 0852's measured numbers
(Addendum 1; RF from its corrected run); margins are limit over estimate, or estimate over limit for a lower bound. The
line is that of the call that records the row in `solid_case_fan_blade_f593.rs`.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | c1 | ADR 0505's checks BM1 to BM3, BC1, BC2, BS1 to BS5, BR1 to BR3, BF1, BF2, NC1 to NC3 of the builder: `builder_meshes_and_sets` (line 462, assertion 573) and `builder_f387_results` (line 619, assertion 644) of `sb_fan_blade_builder.rs` | both pass (every row of ADR 0505 within its limit) | ADR 0505's check table | pass (ADR 0505 Addendum 1) | 1 | code verification |
| FB0 | c3, c4 | the blade mesh from the file (no key but `generator`) against `computer_fan_blade_tet10(default, 0, [12, 2, 8])`: bits of every coordinate, connectivity, node sets `all`, `hub`, `tip`, element set `all`, surface sets `hub`, `tip`, `pressure`, `suction` (line 208) | 0 differences; 1056 elements | the acceptance; ADR 0505 BM1 | 0; 1056 | 1 | code verification |
| FB1 | c2, c4 | blade, centrifugal load at 2000 rpm in rad/s, static: displacements from the file against the library, largest difference over largest magnitude (line 214); bits recorded (line 215) | `<= 1e-12`; count recorded (expected 0) | F-386's acceptance as ADR 0438 and ADR 0852 FB1 | 0 | unbounded | code verification |
| FB2 | c4 | blade, pressure 50 Pa on `pressure`, static: as FB1 (line 224) | `<= 1e-12` | as FB1 | 0 | unbounded | code verification |
| FB3 | c4 | blade, modal, 4 modes, tolerance `1e-12`, backward residual: frequencies, largest relative difference (line 253); bits recorded (line 254) | `<= 1e-12` | as FB1 | 0 | unbounded | code verification |
| FB4 | c3, c4 | blade 1 of a fan with `chord_rel = 0.05` on blade 1, given as `fan`: mesh against `computer_fan_blade_tet10(cf, 1, [12, 2, 8])` and differing from blade 0 (line 265); centrifugal displacement as FB1 (line 270) | 0 differences and at least 1 against blade 0; `<= 1e-12` | as FB0 and FB1; ADR 0505 BC2 | 0, 5712; 0 | 1; unbounded | code verification |
| C1 | c2 | rotating bar (Hex8 `[16, 2, 2]`, ADR 0276 arithmetic 6) from the file: tip against `rho omega^2 L^3 / (3 E)` (line 303) | `<= 1e-2` relative | ADR 0276 C3 | `1.105e-15` | 9.0e12 | code verification |
| C2 | c2 | shifted bar with the load's `origin = [0.5, 0, 0]` against the same closed form (line 311) | `<= 1e-2` relative | ADR 0276 C3 | `5.893e-15` | 1.7e12 | code verification |
| C3 | c2 | the rotating bar's `reactions.total` magnitude against `rho omega^2 b^2 L^2 / 2` (line 324) | `<= 1e-8` relative | ADR 0500 and ADR 0505 BR1 | `3.955e-15` | 2.5e6 | code verification |
| C4 | c2 | the bar with `axis = [0, 0, 2]` against `[0, 0, 1]` (line 332) | `<= 1e-12` | tolerance table, "Same discrete problem by two routes" | 0 | unbounded | code verification |
| C5 | c2 | the bar from the file against ADR 0276's bar by library calls (line 344) | `<= 1e-12` | as FB1 | 0 | unbounded | code verification |
| RF | c2, c3 | the 27 refusals of ADR 0852's table, with RF 8's path `mesh.divisions.1` and every marker's line as the first line that starts with it (ADR 0852 amendment 1), registered here from the start: `rf_refusals_corrected` (per case line 607, total line 610) | 27 of 27 with key and line | F-386's acceptance (an error with the key and the line); ADR 0505 open question 1; ADR 0852 amendment 1 | 27 | 1 | code verification |
| G1 | c5 | the schema less ADR 0852's additions, under F-616's and F-889's removals: digests equal to `0x5cf897b9378cb73e` and `0x3438264b24364046` (line 683) | both equal | rule 3 (additive only); the constants on main (the brief) | equal | 1 | unchanged default output |
| DOC1 | c6 | `docs/solid-case-file.md` names `fan_blade`, `fan`, `blade`, `centrifugal`, `axis`, `origin`, `speed`; `docs/structural-solver.md` names `fan_blade`, `centrifugal` (line 704); and `cargo test -p rcfd-cli --release --test docs_site` | all named; passes | the acceptance | as stated | 1 | code verification |
| B0 | c5 | `git diff 9fb2f053 --stat -- crates` at the head of this work is empty (no library, test, golden or patch changed) | empty | rule 3; the brief | empty | 1 | unchanged default output |
| B1 | c5 | R3 and R4 above: `rcfd-api --lib`, `baseline_hashes`, `sb_solid_case`, `sb_solid_case_iterative`, `f616_superelement_case`, `f616_superelement_case_default_bits`, `solid_case_reduction_keys_f889`, `sb_solid_case_tet10_floor_adr0849`, `rcfd-workspace solid_run_f990` | all pass (their own ignored records not run) | rule 3; tolerance table, "Bit-identity of default output"; ADR 0852 B1 (its exception of the two digests no longer applies: the lead re-recorded them) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D
warnings` (row FM1, limit clean; no crate is touched, rcfd-api is the crate whose tests are registered), `cargo test -p
rcfd-cli --release --test docs_site` (this ADR is under `docs/`; it is also DOC1's second half), `python
scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`. Each is made
once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0852's, each must show that its check is not vacuous:

| Id | Set-up (test, line) | Limit | Source | Estimate | Margin |
|---|---|---|---|---|---|
| NC1 | the blade case of FB1, the bar of C1 and the shifted bar of C2 parse and build with no diagnostic (`rf_refusals_corrected`, line 623) | 3 of 3 | tolerance table, negative controls | 3 | 1 |
| NC2 | the file's default blade 0 against the library's blade 1 of the FB4 fan (line 276) | at least 1 difference | tolerance table, negative controls | 5712 | 5712 |
| NC3 | the C1 tip against the closed form at `300 * 2 pi / 60` rad/s (a reader in rpm) (line 349) | relative error `> 1e-2` | ADR 0852 arithmetic 4 | 90.19 | 9.0e3 |

The mutations are ADR 0852's eight, written now against `crates/rcfd-api/src/solid_case.rs` on main (lines of 9fb2f053).
Each is caught if at least one of its named rows prints `MISSED`.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed by ADR 0852, rule 16) | the centrifugal load takes `speed * 2 pi / 60` (line 1384); the patch `crates/rcfd-api/tests/solid_case_fan_blade_f593.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_fan_blade_f593 c_rotating_bar` | C1, C3, C5, FB1 |
| MU2 | the load's `origin` ignored: line 1383 gives `[0.0; 3]` always | C2 |
| MU3 | `blade` ignored: line 1209 gives 0 always | FB4 |
| MU4 | `fan` ignored: line 1208 takes `ComputerFan::default()` always | FB4 |
| MU5 | the default divisions `[12, 2, 9]` (line 1217) | FB0 |
| MU6 | the refusal of `fan` and `blade` with `generator = "box"` removed (lines 867 to 871) | RF (cases 4, 5) |
| MU7 | a library refusal of the blade reported at `mesh` instead of `mesh.<key>` (line 1221) | RF (cases 10, 14) |
| MU8 | the refusal of `set` with a centrifugal load removed (lines 998 to 1000) | RF (case 23) |

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head in the scratch
folder, the source restored before the next, all built in the copy's `target/mutation` (separate from the worktree's
target, so no mutant binary meets an unpatched run). For each, `solid_case_fan_blade_f593` is run once with
`--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` are recorded. MU1 is applied in the copy
by `git apply` of the committed patch, and its first line's command is run there as well. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`), as the lead asked.
ADR 0505's own mutations of the builder are not run again (not ADR 0852's).

## Size

Size (agent): done; 0; 0; 0; 140000

(Expected done: the library and the test files are those of ADR 0852's run with RF as corrected, which met every row; no
amendment is expected. No further registration. No heavy run: the blade at M1 solved directly and four modes take seconds
in release; the mutation builds rebuild `rcfd-api` in one copy. No question for the maintainer expected. Bytes to read: the
brief's 49510 plus the test file (about 26000), the sites of `solid_case.rs`, ADR 0874.)

## Decision rule

- **done** for F-593: every clause (c0 to c6: every row L1, FB0 to FB4, C1 to C5, RF, G1, DOC1, B0, B1 and every control
  NC1 to NC3) holds in its registered run, with no amendment of this registration; the defaults are bit-identical (G1,
  B0, B1); and each of MU1 to MU8 is caught by at least one of the rows it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0852 lists under "What is not covered": `ComputerFan::check` is not run on `mesh.fan`; mid-edge nodes on the
  curved surface (ADR 0505 open question 2); stress stiffening, spin softening and Coriolis effects of the rotating blade
  as part of these keys; no CLI subcommand, MCP tool or Studio control of these keys.
- ADR 0505's mutations of the builder (its own record) and ADR 0852's ignored record `rf_refusals` (rule 2).

## Addendum 1: results (2026-11-29)

Commits: the registration c504c62b (alone); this addendum with the proposal file. No library, test, golden or patch file
changed (B0), and nothing was amended. The registered runs, each made once, at c504c62b, logs in the scratch folder: R1
`R1.log` (`solid_case_fan_blade_f593`: 4 passed, 0 failed, 1 ignored, the record `rf_refusals`, not run); R2 `R2.log`
(`sb_fan_blade_builder`: 2 passed, 41 rows met, none missed); R3 `R3.log`; R4 `R4.log`. Every number below is the one those
runs printed; each equals ADR 0852's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| L1 | both pass | `builder_meshes_and_sets` and `builder_f387_results` pass; every printed row `met` (BM, BC1, BC2 with 5712 against blade 0, BS1 to BS5, BR, BF1 7 of 7, BF2) | yes |
| FB0 | 0 differences; 1056 elements | 0; 1056 | yes |
| FB1 | `<= 1e-12`; bits recorded | 0; 0 components differ | yes |
| FB2 | `<= 1e-12` | 0; 0 differ | yes |
| FB3 | `<= 1e-12` | 0; 0 differ; 188.83274715747146, 591.2745305953562, 1283.0535775828039, 1834.9669249759252 Hz | yes |
| FB4 | 0 differences, at least 1 against blade 0; `<= 1e-12` | 0, 5712; 0 (0 differ) | yes |
| C1 | `<= 1e-2` | `1.105e-15` (exact tip `1.177500e-3` m) | yes |
| C2 | `<= 1e-2` | `5.893e-15` | yes |
| C3 | `<= 1e-8` | `3.955e-15` (`reactions.total` = [-3532499.999999986, -2.48e-9, -4.54e-10] N against 3532500 N) | yes |
| C4 | `<= 1e-12` | 0 (0 differ) | yes |
| C5 | `<= 1e-12` | 0 (0 differ) | yes |
| RF | 27 of 27 with key and line | 27 of 27; RF 8 `mesh.divisions.1` at line 3, RF 12 `mesh.fan.blades` at line 22 | yes |
| NC1 | 3 of 3 | 3 of 3 | yes |
| NC2 | at least 1 | 5712 | yes |
| NC3 | `> 1e-2` | 90.19 | yes |
| G1 | both equal | `0x5cf897b9378cb73e`, `0x3438264b24364046` | yes |
| DOC1 | all named; docs_site passes | none missing; docs_site run after this addendum, in the report (an ADR is not edited after its commit) | yes (first half); second half in the report |
| B0 | empty | `git diff 9fb2f053 --stat -- crates`: empty | yes |
| B1 | all pass | rcfd-api `--lib` 160 passed, 4 ignored; `baseline_hashes` 3 passed, 1 ignored; `f616_superelement_case` 6 passed; `f616_superelement_case_default_bits` 2 passed; `sb_solid_case` 8 passed, 4 ignored; `sb_solid_case_iterative` 3 passed, 1 ignored; `sb_solid_case_tet10_floor_adr0849` 2 passed; `solid_case_reduction_keys_f889` 12 passed; rcfd-workspace `solid_run_f990` 2 passed (the ignored ones their own records) | yes |
| FM1 | clean | `python scripts/fmt_check.py rcfd-api`: 310 target files in 8 batches, exit 0; `cargo clippy -p rcfd-api --all-targets -- -D warnings`: exit 0 | yes |

All 93 committed `crates/*/tests/*.mutation.patch` files apply to c504c62b (`git apply --check`).

**Mutations** (one `git archive` copy of c504c62b, `mutate.py`, target `target/mutation` in the copy, one `Compiling
rcfd-api` per mutation; `mut_MU*.log` in the scratch folder; each run once with `--no-fail-fast`):

| Id | Must be caught by | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- | --- |
| MU1 speed read as rpm (committed) | C1, C3, C5, FB1 | C1, C2, C3, C5 (each 0.989), NC3, FB1, FB4; the patch's own command in the copy exit 101 | yes |
| MU2 origin ignored | C2 | C2 (0.75), alone | yes |
| MU3 blade ignored | FB4 | FB4 (0 against blade 0; displacement 3.33e-2), RF 10 | yes |
| MU4 fan ignored | FB4 | FB4 (as MU3), RF 14 | yes |
| MU5 default divisions `[12, 2, 9]` | FB0 | FB0 (1188 elements), FB1, FB2, FB3 (1.0e-2) | yes |
| MU6 fan and blade allowed with the box | RF 4, 5 | RF 4, RF 5 (25 of 27) | yes |
| MU7 library refusal at `mesh` | RF 10, 14 | RF 10, RF 14 (25 of 27) | yes |
| MU8 set allowed with centrifugal | RF 23 | RF 23 (26 of 27) | yes |

Eight of eight caught, each by a row it had to be caught by.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed; their results are in the report to the lead.

What was not run: ADR 0852's ignored record `rf_refusals` and the ignored records of the B1 files (rule 2); ADR 0505's
mutations of the builder (as registered).

Size (actual): done; 0; 0; 0; 150000

**Decision by the registered rule: done.** Every row L1, FB0 to FB4, C1 to C5, RF, G1, DOC1 (its page half; docs_site in
the report), B0, B1 and every control NC1 to NC3 holds in its one registered run, with no amendment of this registration;
the defaults are bit-identical (G1, B0, B1); each of MU1 to MU8 is caught by a row it had to be caught by. RF 8 and RF 12,
the two rows ADR 0852 met only after its amendment, were registered here from the start and met: 27 of 27.

### Open questions for the maintainer

None. No question of scope came up: what ADR 0852 does not cover stays outside this work (the brief).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0876, 2026-11-29, done: ADR 0852's checks run again on main as registered, with the corrected RF 8 and RF 12 registered from the start, no amendment and no change of library or test; the builder's checks of ADR 0505 pass, the F-387 blade from a file equals the library run in bits (mesh and sets, centrifugal and pressure displacements, four frequencies, blade 1 of a deviated fan), the rotating bar from a file is within 1.1e-15 of rho omega^2 L^3/(3E) and its reaction within 4e-15, 27 of 27 refusals name key and line, the schema less the keys equals main's digests, the existing solid-case tests and baseline_hashes pass, eight of eight mutations caught.

The same entries are in `docs/roadmap/proposals/0876-F-593.json`.
