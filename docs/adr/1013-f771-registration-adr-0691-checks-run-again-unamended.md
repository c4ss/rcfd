# ADR 1013: F-771 registration: ADR 0691's checks of the body force in the fractional step run again on main, S2a in amendment 1's set-up, with no amendment

Status: **REGISTERED 2026-12-05, written before any code of F-771 under this registration and before any run of its
checks.** Before this text nothing of this registration was run: the files under "What was read" were read, and the
test binaries named below were compiled (not run) in the scratch target while this was written. The estimates below are
the measured numbers of ADR 0691's addendum, not measured again. Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f771-body-force-fractional-step-unamended.md` ([the brief](briefs/f771-body-force-fractional-step-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f771-body-force-fractional-step-unamended`, at the brief's commit de129725 (the fixed base of every comparison below;
never origin/main). Scratch folder `E:/projects/cfd/w49i-work/f771-body-force-fractional-step-unamended-scratch`. This is
a further registration of roadmap item F-771 under rule 13; its parent is
[ADR 0691](0691-f771-registration-body-force-in-the-fractional-step.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-771 (read from `docs/roadmap.json` by a script), unchanged:

> the fractional step reads PimpleSolver::body_force behind an opt-in (the predictor's cell term, the balanced-force face term of the intermediate flux and the walls' pressure gradient as in the PISO step), defaults bit-identical; on ADR 0672's channel with its body force the fractional run with coupled_ddt_correction is within a registered limit of its twin on every step where the run without the opt-in is not, and a hydrostatic rest state stays at rest within a registered limit. Every limit not stated here is registered in the ADR before the run.

Its gap: "Check S2a was met only after amendment 1 (the plain start-up run first missed its model, kept as a known
miss), so the item waits for the maintainer to call it done."

The lead's decision of 2026-11-30 (in the brief): ADR 0691's checks are run again on main, in their corrected form (S2a
as amendment 1 defined it, S2a' and S1a') registered from the start, limits unchanged, each check run once and the
mutations as registered; no code or existing-test change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683,
F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope
ADR 0691 names as not covered is not this work's.

ADR 0691's clauses are kept: **a1** behind an opt-in the fractional step reads `PimpleSolver::body_force` (the
predictor's cell term, the balanced-force face term of the intermediate flux, the walls' pressure gradient); **a2**
defaults bit-identical; **a3** on ADR 0672's channel with its body force, the fractional run with
`coupled_ddt_correction` is within a registered limit of its twin on every step where the run without it is not (read
as ADR 0691 registered it: `G_on(n) <= eps` on every step, non-vacuous when the control `G_off(n) > eps` on at least one
step); **a4** a hydrostatic rest state stays at rest within a registered limit.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0691 in full (the acceptance and clauses a1 to a4,
the reads of the code, the design, the runs, the estimates, the check table, the mutations MB1 to MB6 and MF1, the
decision rule, amendment 1, Addendum 1, the remaining questions and the maintainer's answers of 2026-11-18); the form of
[ADR 0981](0981-f779-registration-adr-0697-checks-run-unamended.md); the test file on main
`crates/rcfd-fv/tests/fractional_body_force_f771.rs` (780 lines, in full); the body-force lines of
`crates/rcfd-fv/src/pimple/fractional.rs` (lines 125 to 350); ADR 0691's scratch script
`w49i-work/f771-scratch/mutate.py` (the mutation strings); the committed patch
`crates/rcfd-fv/tests/coupled_ddt_fractional_bdf2_f757.mutation.patch` (its form); the roadmap entry of F-771 (by a
script); the tolerance table's row "Bit-identity of default output" ([the tolerance table](../process/tolerances.md)).

No arithmetic was done for this registration beyond the margins of the check table (limit over the earlier measured
number, or for a lower bound the measured number over the limit).

## The code on main against what ADR 0691 measured (recorded before the run)

ADR 0691 measured its registered runs at b2ac49e3, the amendment-1 test at 0a7d2693, and the mutations on a copy of
0a7d2693. At de129725 (`git diff --stat 0a7d2693 de129725`):

- `crates/rcfd-fv/tests/fractional_body_force_f771.rs` and `crates/rcfd-fv/src/pimple/fractional.rs` are unchanged.
- ADR 0691's mutation strings (`mutate.py`) each occur exactly once in `fractional.rs` at de129725 (counted by a
  script): MB1 at line 136, MB2 at 249, MB3 at 305, MB4 at 339, MB5 at 146, MB6 at 324 and 338, MF1 at 289.
- Library files on the check paths changed by later items: `pressure.rs` (8 lines: the AMG settings of the pressure
  solves taken from `LinearOptions`, ADR 0743; `apply_body_force_wall_gradient` unchanged), `pimple.rs` (+391 lines net:
  the opt-ins of F-885, ADRs 0767 to 0824, F-757's extrapolated partner, each off by default), `convection.rs`,
  `diffusion.rs`, `fvmatrix.rs`, `simple.rs`, `field.rs` and `rcfd-linalg`'s `matrix.rs`, `amg.rs`, `precond.rs`,
  `vecops.rs`, `backend.rs`. This registration measures main's code; where a number differs from ADR 0691's, the
  difference is recorded, not diagnosed away.

## Design

No design of its own. The design is ADR 0691's with amendment 1's set-up S-a' for the plain start-up run; the code is
the library on main and the test file on main, neither changed. No new test is written: every clause a1 to a4 has a test
on main in the form registered here (the brief: a new test only for a clause with none).

### The tests of the run (all in `crates/rcfd-fv/tests/fractional_body_force_f771.rs` at de129725)

- T-TW `fractional_channel_with_body_force_against_the_twin` (line 264): P1, NC1, P2, D1L, C1, G0.
- T-RS `fractional_hydrostatic_rest_state_stays_at_rest` (line 418): R1, R1p, R2, R2p, NR1.
- T-SU `fractional_start_up_channel_with_the_implicit_partner` (line 650): S1a', S2a' (amendment 1's set-up S-a').
- T-NO `fractional_body_force_no_ops` (line 741): DB1, DB2.
- T-CH `fractional_body_force_refuses_the_chorin_form` (line 772, `should_panic` with the message): DB3.

Each of T-TW, T-RS, T-SU and T-NO prints every row with its number and `met` or `MISSED` (`check`, line 62) before its
one assertion, so a miss of one row does not hide the others.

The ignored record `fractional_start_up_channel_against_the_model_and_the_closed_form_known_miss` (line 556) is not run
(rule 2). The rows it alone carries (S1a and S2a in the first set-up, S1b, S2b, NS) are therefore not run here; S2a and
S1a are replaced by S2a' and S1a' as the brief asks, and S1b, S2b and NS (supporting checks and a control, outside
clauses a1 to a4) are listed under "What is not covered" and question 1.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fv --release --test fractional_body_force_f771 -- --nocapture --test-threads=1` (T-TW, T-RS, T-SU,
T-NO, T-CH; the ignored record stays ignored), then `cargo test -p rcfd-fv --release --lib` and the named files of
ADR 0691's B1 in one command (`--test` each of `coupled_ddt_fractional_bdf2_f757`, `coupled_ddt_correction_f754`,
`skewed_periodic_channel_f752`, `fractional_step`, `fractional_step_consistent_f454`, `w33b_default_bits`,
`w33b_transient_order`, `periodic`, `transient_buoyancy`, `rotational_sector_pressure_part_f753`,
`consistent_periodic_f367`, `step_consistent_paths_f443`, `piso_thin_gap_f299`), and `cargo test -p rcfd-api --release
--test baseline_hashes` (G1).

Every limit is ADR 0691's, unchanged; S1a' and S2a' are amendment 1's, which kept the limits of S1a and S2a. Estimates
are the measured numbers of ADR 0691 Addendum 1; margins are limit over estimate, or estimate over limit for a lower
bound. `abs` is the absolute value; `G_V(n) = max_c abs(u_V(n)_c - u_T(n)_m(c)) / U_ref` with ADR 0672's map `m`.

| Id | Clause | Check (test, lines) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a3 | `G_on(n)` of P with `coupled_ddt_correction` against `T_on`, every one of 200 steps (T-TW, lines 315 to 321) | `<= 1e-8` each step | ADR 0691 check table, row P1 | `1.84e-14` | 5.4e5 | code verification |
| NC1 | a3 (non-vacuous) | `G_off(n)` of P without it against `T_on` (T-TW, lines 322 to 328) | `> 1e-8` on at least one step | ADR 0691 check table, row NC1 | `1.50e-3` | 1.5e5 | code verification |
| P2 | a3 (supporting) | `max abs(p_Pon - p_Ton) / (abs(g_y) H)` each step (T-TW, lines 329 to 335) | `<= 1e-8` each step | ADR 0691 check table, row P2 | `3.8e-14` | 2.6e5 | code verification |
| D1L | a3 (supporting) | `max abs(div_Pon - div_Ton) / (U_ref h dz)` each step (T-TW, lines 336 to 342) | `<= 1e-9` each step | ADR 0691 check table, row D1L | `5.3e-15` | 1.9e5 | code verification |
| C1 | a3 (supporting) | `max abs(phi_f + phi_g) / (U_ref h dz)` on `P_on`'s pairs each step (T-TW, lines 343 to 352) | `<= 1e-12` each step | ADR 0691 check table, row C1 | `4.4e-16` | 2.3e3 | code verification |
| G0 | set-up | ADR 0672's cell map: largest distance, one-to-one (T-TW, lines 353 to 361) | `<= 1e-12`, one-to-one | ADR 0691 check table, row G0 | `8.9e-16`, yes | 1.1e3 | code verification |
| R1 | a4, a1 | rest state, twin settings: `max_c abs(u)` each step (T-RS, lines 480 to 493) | `<= 1e-10` each step | ADR 0691 check table, row R1 | `0` | n/a (estimate 0) | code verification |
| R1p | a4 | same run: `max_c abs(p - Phi) / (abs(g_y) H)` (T-RS, lines 480 to 493) | `<= 1e-10` each step | ADR 0691 check table, row R1p | `0` | n/a (estimate 0) | code verification |
| R2 | a4, a1 | rest state, plain fractional: `max_c abs(u)` (T-RS, lines 480 to 493) | `<= 1e-10` each step | ADR 0691 check table, row R2 | `0` | n/a (estimate 0) | code verification |
| R2p | a4 | same run: as R1p (T-RS, lines 480 to 493) | `<= 1e-10` each step | ADR 0691 check table, row R2p | `0` | n/a (estimate 0) | code verification |
| NR1 | a4 (non-vacuous) | R1 without the opt-in: `max_c abs(u)` (T-RS, lines 494 to 500) | `> 1e-6` on at least one step | ADR 0691 check table, row NR1 | `2.21e-3` | 2.2e3 | code verification |
| S1a' | a1 (supporting) | S-a' (plain coefficients, implicit partner): `abs(U_b - U_b,exact) / U_b,exact` at `t = 2` (T-SU, lines 692 to 698) | `<= 2e-2` | ADR 0691 amendment 1 (the limit of S1a, check table) | `5.46e-3` | 3.7 | solution verification |
| S2a' | a1 (supporting) | S-a' against the 1-D discrete model: `max_c (abs(u_x - u_1D), abs(u_y)) / U_b,1D` each step (T-SU, lines 699 to 705) | `<= 1e-9` each step | ADR 0691 amendment 1 (the limit of S2a, check table) | `5.43e-14` | 1.8e4 | code verification |
| DB1 | a2 | body force set and the opt-in off against no body force, 20 steps bit for bit (T-NO, lines 754 to 759) | equal bits every step | ADR 0691 check table, row DB1; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| DB2 | a2 | the opt-in on without a body force against off, 20 steps bit for bit (T-NO, lines 760 to 765) | equal bits every step | ADR 0691 check table, row DB2; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| DB3 | a1 | the opt-in with the Chorin form panics with "fractional_body_force: incremental form only" (T-CH, lines 770 to 780) | panics with the message | ADR 0691 check table, row DB3 | panics | 1 | code verification |
| B | a2 | `git diff --stat de129725 <head> -- crates/*/src` at the head of the run | empty | rule 3; the brief (no library change) | empty | 1 | unchanged default output |
| G1 | a2 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output"; ADR 0691 B1 | pass (3 passed, 1 ignored) | 1 | unchanged default output |
| S7 | a2 | `cargo test -p rcfd-fv --release --lib` and the thirteen named files of ADR 0691's B1 (listed above) | pass | ADR 0691 B1; rule 7 | pass | 1 | code verification |
| S6 | | `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --release --all-targets -- -D warnings`, before the registered run | clean | rule 7; ADR 0691 Addendum 1 | clean | 1 | code verification |
| S8 | | `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case. The commits of this work change no
compiled file (this ADR, a mutation patch, the proposal file), so the head's build is every commit's build.

Printed, no limit (read from the run's output, as ADR 0691 printed them): `G_on`, `G_off` at steps 1 and 2 and their
largest; `T_on` against `T_off`; the largest old-level defect on `T_on`'s faces at the images of `P`'s cut; C1 of
`P_off`; R1 and R2 largest `abs(phi)`; NR1 at step 1 and the last step; the start-up `U_b` of S-a', the 1-D model and
the closed form; elapsed times.

Beside these, by rule 7: `python scripts/roadmap_proposals.py check --start 1145
docs/roadmap/proposals/1013-F-771.json` and `python scripts/process_report.py --check`. Each command is made once; an
output already shown is not made again.

## Negative controls and planned mutations (rule 16)

Negative controls (each must hold, else its check is not sensitive): **NC1** (the twin run without
`coupled_ddt_correction` is not within `1e-8` of `T_on`), **NR1** (the rest state with the force set but not read moves
by more than `1e-6`). DB3 is the refusal's positive control.

The mutations are ADR 0691's seven, applied by exact text replacement in `crates/rcfd-fv/src/pimple/fractional.rs` with
the strings of ADR 0691's `mutate.py`, copied to the scratch folder as `mutate_adr0691.py` with the strings unchanged
(changed: the path of the copy, the cargo command given `--target-dir target/mutation` in place of an environment
variable, and a `git diff --no-index --stat` printed before each run). Set-up edits, counted: one replaced line each for MB1, MB2, MB3, MB4,
MB5 and MF1, two for MB6; eight replaced lines in all, none in a test file. Each is run once against the whole test file
(T-TW, T-RS, T-SU, T-NO, T-CH; the ignored record stays ignored), as ADR 0691 ran them. A mutation is caught when at
least one of its catchers prints `MISSED` or its test fails. Why the data of each catcher reaches the mutated line:

| Id | Mutation (line at de129725) | Must be caught by (at least one) | Why its data reaches the line |
|---|---|---|---|
| MB1 | the opt-in not read: `if false && s.fractional_body_force` (line 136) | R1, R2 (T-RS); S1a', S2a' (T-SU) | T-RS's R1 and R2 and T-SU's S-a' set `fractional_body_force = true` and a body force, so `body` is built at line 136 on every step; with it `None` the rest state loses its balance (NR1's case) and S-a' has no drive |
| MB2 (committed) | the predictor's cell term times 0 (line 249) | R1, R2 (T-RS); S1a', S2a' (T-SU) | the runs have `body = Some` and the incremental form, so line 249 adds `V b_cell` to every cell's momentum right-hand side; the rest state's `b_cell` is the Green-Gauss gradient of `Phi`, non-zero, and S-a''s drive is the cell term alone |
| MB3 | the balanced-force face term times 0 on every face (line 305, in `body_face`) | R1, R2 (T-RS) | the rest state's force is a non-uniform discrete potential, so `bf.face - B_f . S` is non-zero on internal and coupled faces; `body_face` is called for every internal face (line 324) and coupled face (line 339) of T-RS's runs |
| MB4 | the face term times 0 on the coupled faces only (line 339) | R1, R2 (T-RS) | P has the periodic cut, and the rest state's coupled faces carry `cos(2 pi x / L)`'s difference, so line 339 runs with a non-zero `body_face` on every coupled face |
| MB5 | the walls' pressure gradient dropped (line 146) | R1, R2 (T-RS); S2a' (T-SU) | the walls `ymin`, `ymax` are fixed-velocity faces and the force has `g_y != 0`, so line 146 sets a non-zero gradient on every wall face that the step's `grad p` reads |
| MB6 | `dte` in place of the face's pressure coefficient (lines 324 and 338) | R1 (T-RS); R2 stays met (there `c_f = dte`) | R1 runs with `fractional_step_consistent` and `coupled_ddt_correction`, so `gamma_sc` and the pair-harmonic `Gamma` differ from `dte` on the faces where the rest state's face term is non-zero |
| MF1 | the coupled ddt term not read: `sc && false && s.coupled_ddt_correction` (line 289) | P1 (T-TW) | `P_on` runs with `fractional_step_consistent` and `coupled_ddt_correction`, so line 289 builds the coupled faces' `Gamma` and `D`; without them `P_on` is `P_off`, which NC1 measured `1.5e-3` from `T_on` |

**The committed mutation.** No mutation patch of `fractional_body_force_f771.rs` is on main. MB2 is committed, after
this registration, as `crates/rcfd-fv/tests/fractional_body_force_f771.mutation.patch` (made with `git diff` from the
one-line change of line 249 of `fractional.rs`), whose first line is

`# expect-fail: cargo test --release -p rcfd-fv --target-dir target/mutation --test fractional_body_force_f771 fractional_hydrostatic_rest_state_stays_at_rest`

`fractional_hydrostatic_rest_state_stays_at_rest` exists and runs (not ignored); R1 fails under MB2 (ADR 0691:
`1.2e-2` against `1e-10`).

The mutations are applied one at a time to a single `git archive` copy of the branch head (the patch commit) in the
scratch folder, `fractional.rs` restored from an unmutated copy before the next and compared byte for byte at the end,
all built in the copy's `target/mutation`. Before each run `git diff --no-index --stat` of the unmutated and the mutated
file shows the change, and the log shows `rcfd-fv` recompiled and the tests' printed rows (the mutated code is reached).
For each, `cargo test --release -p rcfd-fv --target-dir target/mutation --test fractional_body_force_f771 --
--test-threads=1 --nocapture` is run once and the rows that print `MISSED` (and DB3's outcome) are recorded. The
committed patch is then applied in the same copy by `git apply` (after the restore) and its first line's command run
there once; the copy is deleted afterwards.

## Size

Size (agent): done; 0; 0; 1; 135000

(Expected done: every clause met at ADR 0691's code, which is unchanged on the paths of F-771, with S-a' registered from
the start, and every mutation caught as ADR 0691 found. No further registration expected. No heavy run: the test file
took 3.3 s in ADR 0691, the two slowest named files about 55 s each. One question for the maintainer (scope). Bytes to
read: the brief, AGENTS.md and the rules (about 22000), ADR 0691 (34190), the test file (31100), ADR 0981 (30606), the
body-force part of `fractional.rs` and the scratch script (about 15000).)

## Decision rule

- **done** for F-771: every clause holds in its registered run with no amendment of this registration, that is P1,
  NC1, R1, R1p, R2, R2p, NR1, DB1, DB2, DB3 met, with P2, D1L, C1, G0, S1a', S2a', S7, S6 and S8 met; the defaults are
  bit-identical (DB1, DB2, B, G1); and each of MB1 to MB6 and MF1 is caught by at least one registered check it must be
  caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment), a row not run, or a mutation not caught.
- **todo**: DB1, DB2, B or G1 fails (a default bit changed), or the tests cannot be run.

## What is not covered

- What ADR 0691 lists under "Limits (not covered)" and "Not covered": the Chorin form (refused), BDF2,
  `non_orth_correctors > 0`, rotational pairs, fixed-pressure boundary faces, moving meshes, the hook's `source_force`, a
  physical non-uniform force, no case key, the defaults unchanged (the maintainer held the default change on 2026-11-18).
- The ignored record `fractional_start_up_channel_against_the_model_and_the_closed_form_known_miss` is not run (rule 2),
  so S1b, S2b and NS (supporting rows and a control of ADR 0691, outside the clauses) are not run here; S1a and S2a of
  the first set-up are replaced by S1a' and S2a'.
- The whole `rcfd-fv` integration suite is not run: no file under `crates/*/src` changes, and rule 7 leaves whole suites
  to the lead's full run.

## Open questions for the maintainer

1. **S1b, S2b and NS.** They are carried only by ADR 0691's ignored record, whose S2a misses by design, so this run does
   not measure them. Options: (a) leave them as ADR 0691 measured them (S1b `5.46e-3`, S2b `5.43e-14`, NS `1.0`), since
   they are supporting rows outside the clauses and the paths they run (the twin settings' cell term, the force not read)
   are measured here by P1, R1 and NR1; (b) a short registration under F-771 (rule 13) with a new test that carries them
   without S2a's first set-up. Recommendation (a). Not taken (rule 6: a question of scope); open.

## Addendum 1: results (2026-12-05)

Commits: the registration eb128caf (alone, first); the committed mutation b72769c9
(`crates/rcfd-fv/tests/fractional_body_force_f771.mutation.patch`, MB2); this addendum with the proposal file. No library
or test file changed and nothing was amended. Before the run, once each: `cargo fmt -p rcfd-fv --check` (exit 0) and
`cargo clippy -p rcfd-fv --release --all-targets -- -D warnings` (exit 0, clean). S8 (`docs_site`, 2 passed) was run on
the registration before its commit, as registered. The registered runs, each made once at b72769c9 (logs in the scratch
folder): the test file `run1-f771.log` (5 passed, 1 ignored, 1.8 s), then `s7.log`, `g1.log`, `b-src-diff.log`. Every
number below is the one those runs printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| P1 | `<= 1e-8` each step | `1.8430e-14` (step 32; step 1 `1.4741e-15`) | yes |
| NC1 | `> 1e-8` on one step | largest `1.4986e-3` (step 1); smallest from step 2 `4.4306e-4` | yes |
| P2 | `<= 1e-8` each step | `3.7803e-14` (step 193) | yes |
| D1L | `<= 1e-9` each step | `5.3013e-15` (step 4) | yes |
| C1 | `<= 1e-12` each step | `4.441e-16` (step 117) | yes |
| G0 | `<= 1e-12`, one-to-one | `8.88e-16`, yes | yes |
| R1 | `<= 1e-10` each step | `0` | yes |
| R1p | `<= 1e-10` each step | `0` | yes |
| R2 | `<= 1e-10` each step | `0` | yes |
| R2p | `<= 1e-10` each step | `0` | yes |
| NR1 | `> 1e-6` on one step | `2.2107e-3` (step 1) | yes |
| S1a' | `<= 2e-2` | `5.4624e-3` | yes |
| S2a' | `<= 1e-9` each step | `5.4266e-14` (step 1) | yes |
| DB1 | equal bits, 20 steps | equal | yes |
| DB2 | equal bits, 20 steps | equal | yes |
| DB3 | panics with the message | panics with "fractional_body_force: incremental form only" | yes |
| B | empty | `git diff --stat de129725 b72769c9 -- crates/*/src` empty | yes |
| G1 | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| S7 | pass | `--lib` 116 passed, 6 ignored; `consistent_periodic_f367` 13 (2 ignored); `coupled_ddt_correction_f754` 2; `coupled_ddt_fractional_bdf2_f757` 5 (1 ignored); `fractional_step` 13 (3 ignored); `fractional_step_consistent_f454` 3; `periodic` 3; `piso_thin_gap_f299` 18 (2 ignored; 92 s); `rotational_sector_pressure_part_f753` 3; `skewed_periodic_channel_f752` 3; `step_consistent_paths_f443` 5 (2 ignored); `transient_buoyancy` 3; `w33b_default_bits` 1; `w33b_transient_order` 6 (9 ignored); none failed | yes |
| S6 | clean | fmt exit 0; clippy clean | yes |
| S8 | pass | `docs_site` 2 passed | yes |

Printed, no limit: `G_on` step 2 `2.9404e-15`; `G_off` step 2 `1.1273e-3`, last `5.8167e-4`; `T_on` against `T_off`
`1.2979e-7 U_ref`; the largest old-level defect at the images of the cut `5.5533e-3 U_ref h dz` (32 faces); C1 of `P_off`
`3.331e-16`; `T_on`'s mean `u_x` at `t = 2` `0.57951`; R1 and R2 largest `abs(phi)` `0`; NR1 last step `6.1918e-9`; the
start-up `U_b` of S-a' `0.578542`, the 1-D model `0.578542`, the closed form `0.575399`. Against ADR 0691: every number
equals its Addendum 1 to the printed digits; the later library changes recorded before the run changed no registered
number. `--lib` has 116 tests against ADR 0691's 115 (a later item's test).

**Mutations** (one `git archive` copy of b72769c9, `mutate_adr0691.py` with ADR 0691's strings unchanged, `--target-dir
target/mutation` in the copy; each log shows `git diff --no-index --stat` of `fractional.rs` with 1 line changed, 2 for
MB6, one `Compiling rcfd-fv` line and the printed rows; each run once; `fractional.rs` restored and compared byte for
byte with the head's at the end):

| Id | Must be caught by | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- | --- |
| MB1 | R1, R2; S1a', S2a' | R1 `2.2107e-3`, R1p, R2 `3.0443e-3`, R2p; S1a' `1.0`, S2a' `1.4767` | yes |
| MB2 (committed) | R1, R2; S1a', S2a' | R1 `1.1630e-2`, R1p, R2 `1.2096e-2`, R2p; S1a' `1.0`, S2a' `1.4767` | yes |
| MB3 | R1, R2 | R1 `5.4092e-3`, R1p, R2 `5.7048e-3`, R2p (twin and start-up met: uniform force) | yes |
| MB4 | R1, R2 | R1 `3.3414e-3`, R1p, R2 `3.4893e-3`, R2p | yes |
| MB5 | R1, R2; S2a' | R1 `1.1707e-2`, R1p, R2 `1.1389e-2`, R2p; S2a' `0.86372` | yes |
| MB6 | R1 (R2 met) | R1 `5.7249e-3`, R1p; R2 and R2p `0`, met as predicted | yes |
| MF1 | P1 | P1 `1.4986e-3` (the control's value), P2 `9.8094e-3` | yes |

DB1, DB2 and DB3 held under every mutation. The committed patch, applied with `git apply` to the restored copy (one
line; `git init` was run in the copy first, which has no `.git` of its own) and its first line's command run once
there: `Compiling rcfd-fv`, R1 `1.1630e-2` MISSED, 1 failed, exit 101, as the patch expects (`patch.log`). The copy was
deleted after the runs.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `python
scripts/roadmap_proposals.py check --start 1145` and `python scripts/process_report.py --check` are run after this
addendum is committed; their results are in the report to the lead.

What was not run: the ignored record `fractional_start_up_channel_against_the_model_and_the_closed_form_known_miss`
(rule 2), so S1b, S2b and NS (question 1); the whole `rcfd-fv` suite (the lead's full run).

Size (actual): done; 0; 0; 1; 140000

**Decision by the registered rule: done.** Every clause holds in its single registered run with no amendment: P1, NC1,
R1, R1p, R2, R2p, NR1, DB1, DB2 and DB3 met, with P2, D1L, C1, G0, S1a', S2a', S7, S6 and S8 met; the defaults are
bit-identical (DB1, DB2, B, G1); MB1 to MB6 and MF1 are each caught by a check they had to be caught by.

### Open questions for the maintainer

Question 1 above (S1b, S2b and NS, carried only by the ignored record: (a) leave them as ADR 0691 measured them; (b) a
short registration under F-771 with a new test carrying them) stays open; recommendation (a). It does not enter the
registered decision rule.

### For the lead: roadmap entries

> Proposed status: done.

> ADR 1013, 2026-12-05, done: ADR 0691's checks run again on main with S2a in amendment 1's set-up (S2a', S1a') from the start, no amendment and no change of library or test; every row met: on ADR 0672's channel with its body force the fractional run with coupled_ddt_correction is within 1.8e-14 U_ref of its twin on each of 200 steps (limit 1e-8) against 4.4e-4 to 1.5e-3 without it; the discrete hydrostatic rest state stays exactly at rest (0, limit 1e-10) with the twin settings and the plain step, against 2.2e-3 with the force not read; the plain start-up run with the implicit partner matches its 1-D model to 5.4e-14 and the closed form to 5.5e-3; default bits unchanged (no-ops bit for bit, baseline_hashes); seven of seven mutations caught (MB2 committed as a patch).
