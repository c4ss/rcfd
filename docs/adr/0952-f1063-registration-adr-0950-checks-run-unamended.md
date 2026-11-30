# ADR 0952: F-1063 registration: ADR 0950's checks of the table, limit and brake connectors run again on main, with B2 in amendment 1's form and no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-1063 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the numbers below are taken from ADR 0950's Addendum 1, not measured again. Results go in the addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1063-connectors-unamended.md` ([the brief](briefs/f1063-connectors-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1063-connectors-unamended`,
at the brief's commit 0a3a3f4e, which holds F-1063's code with ADR 0950's amendment 1 (code commits eb9c7554 and
e5492283, merged at be650ae6). Scratch folder `E:/projects/cfd/w49i-work/f1063-connectors-unamended-scratch`. This is a
further registration of roadmap item F-1063 under rule 13; its parent is
[ADR 0950](0950-f1063-registration-table-limit-and-brake-connectors-and-massless-dofs.md), whose checks it runs again.

Size (agent): done; 0; 0; 0; 120000

(Expected done: every row held in ADR 0950's final run on the same code, B2 in amendment 1's form. No further
registration, no heavy run, no question for the maintainer expected. Bytes read: about 120000.)

## The item and the lead's decision

The acceptance of F-1063 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Connector types table (a torque or force given by points against speed, position or time, piecewise linear, with extrapolation refuse or hold), limit (an end stop at a position or a speed with action stop or end_run, the event recorded) and brake (a friction torque with stick and slip, engaged at a speed or a time). Checks: a table torque a - b Omega on an inertia I spins up as Omega = a/b (1 - exp(-b t/I)) (the linear model of a cup rotor, Pedersen and Dahlberg 2024 Eq. 52 form, ADR 0941 D10) within a registered limit; a position stop holds the DOF at the stop with the registered restitution and records the time; a brake holds a DOF whose load is below its torque (speed zero to round-off) and lets it slip with the friction torque above it, against the closed form of a constant load and a Coulomb friction; a table whose argument leaves its range stops the step with refuse naming the connector and holds the end value with hold; a non-monotone argument column or fewer than two points is refused naming the connector; the connectors of region-dof-model-and-linear-connectors keep their results. (Lead, 2026-11-30, ADR 0948 Q1 (a): also a DOF with zero inertia that a connector names, solved by static condensation, checked against its closed form; MO001's floating check then lets it pass.)

Its status is partial and its gap: "The registered run missed B2 of ADR 0950 (a brake engaged at speed that slips to
rest and sticks): the slip direction was taken per stage and chattered at zero speed. Amendment 1 held it over the step
and B2-A1 then held with every other row, but by the registered rule the item is partial; it can close on B2-A1 under
rule 13. A damper on a massless DOF stays refused (ADR 0950 Q1)."

The clauses are ADR 0950's, kept as it states them: a1 (table), a2 (limit), a3 (brake), k1 (table spin-up), k2 (position
stop with restitution, time recorded), k3 (brake stick and slip against the closed form), k4 (table out of range: refuse
and hold), k5 (non-monotone column or fewer than two points refused, naming the connector), k6 (F-1062's connectors keep
their results), k7 (a massless DOF by static condensation, and MO001's floating check).

The lead's decision of 2026-11-30 (in the brief): ADR 0950's checks are run again on main, registered from the start with
B2 in amendment 1's form (B2-A1), the others and the mutations M1 to M7 as ADR 0950 registered them, limits unchanged; no
code change and no amendment, as ADRs [0855](0855-f683-registration-adr-0611-checks-run-unamended.md),
[0856](0856-f633-registration-adr-0567-checks-run-unamended.md) and
[0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). Scope that ADR 0950 names as not covered is
not this work's.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0950 in full (the acceptance and its clauses, D1 to D6, the
closed forms, the arithmetic, the checks T1 to DE, M1 to M7, the decision rule, amendment 1, Addendum 1 and the lead's
answers). The test file on main `crates/rcfd-fv/tests/region_dof_f1063.rs` (968 lines): its header and helpers (lines 1
to 120), the known-miss record of B2 and the test of B2-A1 (lines 500 to 610) in full, and the line of every test and of
its final assertion (by `grep`). The committed patch `crates/rcfd-fv/tests/region_dof_f1063.mutation.patch` (M1, first
line `# expect-fail: cargo test --release -p rcfd-fv --test region_dof_f1063 t1_`; `git apply --check` on 0a3a3f4e:
applies) and `git apply --check` of F-1062's patch `crates/rcfd-fv/tests/region_dof_f1062.mutation.patch` on 0a3a3f4e:
applies. ADR 0950's mutation script `mutate.py` and its log `mutations.log` in its scratch folder
(`E:/projects/cfd/w49i-work/f1063-table-limit-brake-connectors-scratch`): the seven text replacements of
`crates/rcfd-fv/src/region_dof.rs` are taken below unchanged, and each old text occurs once on 0a3a3f4e (checked by a
script: lines 803, 1171, 1594, 1157, 1129, 1222 and 921 for M1 to M7). `git log` of `region_dof.rs` and the test file
(last change e5492283, ADR 0950's amendment 1). `git diff --stat 1bfbc820 0a3a3f4e` of F-1062's test file and patch:
empty. The sibling registration [ADR 0945](0945-f1023-registration-adr-0938-checks-run-unamended.md) for the form; the
rows "Bit-identity of default output", "Same discrete problem by two routes" and "Agreement with a closed form" of
[the tolerance table](../process/tolerances.md); `scripts/process_report.py` (its sections c and r); the roadmap entry of
F-1063 (by a script) and the proposal `docs/roadmap/proposals/0950-F-1063.json`.

No arithmetic was done for this registration beyond the margins of the table of checks (limit over ADR 0950's measured
number). No published source is used: every closed form is ADR 0950's, derived there from first principles.

## Design

No design of its own. The design is ADR 0950 D1 to D6 with amendment 1's correction of D2 (the slip direction of a
slipping brake held over each trial step); the library code and the tests are those on main, none changed. Every clause
has a test on main, so no test is added. The known-miss record `b2_brake_engaged_at_speed_slips_to_rest_and_sticks_known_miss`
(line 508, ignored) is held by rule 2 and not run: its law is the one amendment 1 replaced.

### The tests of the run

All in `crates/rcfd-fv/tests/region_dof_f1063.rs`; each prints its rows with `met` or `MISSED` and asserts once at the
end (the line of that assertion in brackets):

- `t1_table_torque_spin_up` (line 99 [116]): T1.
- `t2_table_out_of_range_refuse_and_hold` (line 139 [199]): T2.
- `l1_position_stop_with_restitution` (line 203 [259]): L1.
- `l2_position_stop_holds_under_load` (line 263 [325]): L2.
- `s1_speed_limit_stop_and_end_run` (line 358 [415]): S1.
- `b1_brake_sticks_below_and_slips_above_its_torque` (line 443 [499]): B1.
- `b2a1_brake_engaged_at_speed_slips_to_rest_and_sticks` (line 558 [608]): B2-A1.
- `ms1_massless_dof_by_static_condensation` (line 641 [678]): MS1.
- `r2_f1062_connectors_keep_their_results` (line 736 [778]): R2.
- `n2_set_up_errors_are_refused_with_names` (line 782 [967]): N2.

Every model runs with each integrator (RK4, Newmark), as ADR 0950 registered.

## Checks

The registered runs, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R0: `python scripts/fmt_check.py rcfd-fv`; `cargo clippy -p rcfd-fv --release --all-targets -- -D warnings`.
- R1: `cargo test -p rcfd-fv --release --test region_dof_f1063 -- --test-threads=1 --nocapture` (T1, T2, L1, L2, S1, B1,
  B2-A1, MS1, R2, N2; the known-miss record is not run).
- R2: `cargo test -p rcfd-fv --release --test region_dof_f1062`; `git diff --stat 1bfbc820 HEAD --
  crates/rcfd-fv/tests/region_dof_f1062.rs crates/rcfd-fv/tests/region_dof_f1062.mutation.patch`; `git apply --check` of
  F-1062's patch (row R1).
- R3: `cargo test -p rcfd-api --release --test baseline_hashes` (B0); `cargo test -p rcfd-fv --release --lib` and
  `cargo test -p rcfd-cli --release --test docs_site` (DE).

Every limit is ADR 0950's, unchanged (B2 in amendment 1's form, B2-A1, whose limits are B2's). Estimates are ADR 0950's
measured numbers of its final run (Addendum 1); margins are limit over estimate where both are numbers and the estimate
is not zero, else n/a or 1.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | k1, a1 | table spin-up against `(a/b)(1 - exp(-b t/I))`, the largest error over `a/b` (`t1_table_torque_spin_up`) | RK4 `<= 1e-12`; Newmark `<= 3e-7` | ADR 0950 T1: the acceptance (k1, a registered limit); the tolerance table, row "Agreement with a closed form", tightened | RK4 4.47e-14; Newmark 1.226e-7 | 22; 2.4 | code verification |
| T2 | k4, a1 | (a) time table with hold, relative error of `Omega`; (b) refused at the 9th step naming `drive`, state unchanged bit for bit; (c) speed table refused naming `generator` in the step holding `t_c = 5 ln 2`, state unchanged (`t2_table_out_of_range_refuse_and_hold`) | (a) `<= 1e-12`; (b), (c) as stated | ADR 0950 T2: the tolerance table, row "Same discrete problem by two routes"; the acceptance (k4) | (a) 0; (b), (c) as stated | n/a; 1 | code verification |
| L1 | k2, a2 | uniform motion into a stop with restitution 0.5: one `Stop` of `end`, its time against 0.375, rate after against -0.4, final position against 0.05 (`l1_position_stop_with_restitution`) | each `<= 1e-12` relative; one event | ADR 0950 L1: the acceptance (k2); the tolerance table, row "Agreement with a closed form", tightened | 1.2e-15 | 830 | code verification |
| L2 | k2, a2 | constant load into a stop with restitution 0: event time against `sqrt(10/3)`; position and rate held; the stop's load against -0.6 (`l2_position_stop_holds_under_load`) | time and load `<= 1e-12` relative; `abs(theta - 0.5)` and `abs(Omega)` `<= 1e-12` | ADR 0950 L2, as L1 | 1.6e-15 | 625 | code verification |
| S1 | a2 | speed limit: (a) `Stop` holds 0.9 from `t = 3`; (b) `EndRun` ends the run at 3 and refuses the next step naming `governor` (`s1_speed_limit_stop_and_end_run`) | (a) `<= 1e-12`, event time `<= 1e-12` relative; (b) as stated | ADR 0950 S1: as L1; the acceptance (a2) | 4.6e-15 | 217 | code verification |
| B1 | k3, a3 | (a) stick under `Q < T`: `abs(Omega)`, the brake's load against -0.6; (b) slip under `Q > T` from the engagement at 0.5: `Omega`, the load against -1.0 (`b1_brake_sticks_below_and_slips_above_its_torque`) | (a) `abs(Omega) <= 1e-14`, load `<= 1e-12` relative; (b) `<= 1e-12` relative | ADR 0950 B1: the acceptance (k3, speed zero to round-off); the tolerance table, row "Same discrete problem by two routes" | (a) 0; (b) 7.3e-15 | n/a; 137 | code verification |
| B2-A1 | k3, a3 | engaged at speed 0.9, slip to rest, stick: events `BrakeEngaged` at 3 and `BrakeStick` at 7.5 and no other, their times, `Omega` against the closed form over 0.9, `abs(Omega)` after `t_s` (`b2a1_brake_engaged_at_speed_slips_to_rest_and_sticks`) | times and `Omega` `<= 1e-12`; after `t_s` `abs(Omega) <= 1e-14` | ADR 0950 B2 and its amendment 1 (B2-A1), as B1 | 1.94e-14; 0 | 52; n/a | code verification |
| MS1 | k7 | massless node between two springs: period of `theta - theta*` against `2 pi/sqrt(6)`; the condensation identity `abs(phi - (30 theta + 0.5)/50)` (`ms1_massless_dof_by_static_condensation`) | period: RK4 `<= 1e-8`, Newmark `<= 1e-4` relative; identity `<= 1e-14` | ADR 0950 MS1: the acceptance (k7); the tolerance table, row "Agreement with a closed form", tightened as ADR 0948's C4 | RK4 3.32e-9, Newmark 5.26e-5; identity 0 | 3.0, 1.9; n/a | code verification |
| R1 | k6 | R2 of the runs: the `git diff --stat` from 1bfbc820 of F-1062's test file and patch is empty; `region_dof_f1062` passes; its patch applies (`git apply --check`) | empty; pass; applies | ADR 0950 R1: the acceptance (k6) | as stated | 1 | unchanged default output |
| R2 | k6 | F-1062's C5 model by `new`, by `with_connectors` with nothing extra, and by the path of D6 with a zero table (`r2_f1062_connectors_keep_their_results`) | the first two equal bit for bit; the third `<= 1e-13` relative | ADR 0950 R2: the tolerance table, rows "Bit-identity of default output" and "Same discrete problem by two routes", tightened | 0; 0 | n/a | unchanged default output |
| N2 | k5, k7 | 16 refusals at build, each naming its connector (MO001: the motion `node` and the DOF `spin`); MS1's system builds (`n2_set_up_errors_are_refused_with_names`) | 16 of 16; the control builds | ADR 0950 N2: the acceptance (k5, k7); rule 16 | 16 of 16 | 1 | code verification |
| B0 | rule 3 | `cargo test -p rcfd-api --release --test baseline_hashes`, unedited | pass | rule 3; the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |
| DE | rule 7 | R0 and R3: `fmt_check.py rcfd-fv`, `clippy -p rcfd-fv`, `rcfd-fv --lib`, `docs_site` | pass | rule 7 | pass | 1 | unchanged default output |
| BF | rule 3 | `git diff 0a3a3f4e --stat` lists only this ADR and `docs/roadmap/proposals/0952-F-1063.json`: no library file, test, golden or hash table | as stated | the brief (owned files); rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7 and the brief: `python scripts/roadmap_proposals.py check --start 1127` on the proposal file and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Negative controls: N2's sixteen refusals and its control; the state unchanged bit for bit after a refused step in T2
(b), (c); B1 (a), whose estimate is exactly zero. M0, the mutation copy without a mutation, runs the test file first and
must pass (10 passed, 1 ignored).

The mutations are ADR 0950's, of `crates/rcfd-fv/src/region_dof.rs`, with the text replacements of ADR 0950's script
unchanged:

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 (committed, ADR 0950) | the table's interpolation replaced by the value of the left point of the segment | T1 |
| M2 | the slipping brake's load `+T s` instead of `-T s` | B1 (b), B2-A1 |
| M3 | the restitution ignored (`d'_+ = -d'_-`) | L1 |
| M4 | `Refuse` treated as `Hold` in a step | T2 (b), (c) |
| M5 | the condensation of D5 without the constant loads on massless DOFs | MS1 |
| M6 | the stuck brake's constraint load set to zero | B1 (a), B2-A1 |
| M7 | the check that the argument column increases removed | N2 |

They are applied by ADR 0950's script (copied to this scratch folder unchanged), one at a time, to a single `git archive`
copy of this registration's commit (whose code equals 0a3a3f4e), made a git repository, by exact text replacement (each
old text checked to occur once), the source restored before the next, all built in the copy's `target/mutation`. Before
each run `git diff --stat` in the copy shows the changed source; the mutated code is reached when a test that runs it
fails. Each mutant runs once `cargo test -p rcfd-fv --release --target-dir target/mutation --test region_dof_f1063 --
--test-threads=1 --nocapture`. M1 is in addition applied by `git apply` of the committed patch, and the command of its
`# expect-fail:` line (with `--target-dir target/mutation`) must fail; the patch is reused and no new one is committed. A
mutant is caught by a check when a test that carries that check fails. The copy is deleted when the runs are done.

## Decision rule

- **done** for F-1063: every clause holds in its registered run with no amendment of this registration (T1, T2, L1, L2,
  S1, B1, B2-A1, MS1, R1, R2, N2, B0, DE and BF met), the defaults are bit-identical (R1, R2, B0, BF) and each of M1 to M7
  is caught by a registered check.
- **partial**: otherwise, with the code building and the defaults bit-identical: a check missed (recorded as a miss with
  its number and cause, held by rule 2), a check not run or not decided, or a mutation not caught.
- **todo**: the code does not build, or a default (R1, R2, B0) changes.

## What is not covered

What ADR 0950 names as not covered: a damper or an extra connector on a massless DOF (refused; ADR 0950 Q1, answered
(a)); the release of a contact or stuck brake seen at the next step's start; kinks of a table inside a step; one
coefficient for static and kinetic friction; a brake that disengages; a work balance of limits and brakes; controllers
(F-1064), case keys (F-1069), the MO diagnostics (F-1077) and the fluid coupling (F-1065 on).

## Addendum 1: results (2026-11-30)

Commits: 0f09ebc5 (this registration, alone) and the commit of this addendum with the proposal file. No library file,
test or patch was changed. Runs once each, in the worktree at 0f09ebc5, with `CARGO_TARGET_DIR` in the scratch folder and
`CARGO_BUILD_JOBS=8`; logs `runs.out`, `r0_fmt.log`, `r0_clippy.log`, `r1.log`, `r2_f1062.log`, `r2_diff.log`,
`r2_apply.log`, `r3_b0.log`, `r3_lib.log`, `r3_docs.log`, `mutations.log` and `m1_expect.log` in
`f1063-connectors-unamended-scratch`. R0: `fmt_check.py rcfd-fv` exit 0 (212 files); `clippy -p rcfd-fv --release
--all-targets -- -D warnings` exit 0. R1: 10 passed, 1 ignored (the known-miss record, not run).

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | RK4 `1e-12`; Newmark `3e-7` | RK4 4.474e-14; Newmark 1.226e-7 | yes |
| T2 | (a) `1e-12`; (b), (c) as stated | (a) 0 for each integrator; (b) 8 steps, the 9th refused naming `drive`, state equal bit for bit; (c) refused naming `generator` in the step holding `t_c`, state equal; each integrator | yes |
| L1 | `1e-12`; one event | one `Stop` of `end` at 0.37499999999999994: time 1.48e-16, rate after (-0.40000000000000013) 2.78e-16, final position 1.16e-15; each integrator | yes |
| L2 | `1e-12` | one `Stop`; time RK4 3.65e-16, Newmark 1.58e-15; position and rate after 0; the stop's load 0 | yes |
| S1 | `1e-12`; as stated | (a) one `SpeedHeld` at 3.0000000000000138 (4.59e-15), `Omega` 4.56e-15; (b) one `EndRun` at the same time, `time()` equal to it after 429 steps, the next step refused naming `governor`; each integrator | yes |
| B1 | (a) `1e-14`, `1e-12`; (b) `1e-12` | (a) `abs(Omega)` 0, load 0; (b) one `BrakeEngaged` at 0.5 (0), `Omega` 7.28e-15, load 0; each integrator | yes |
| B2-A1 | `1e-12`; `1e-14` | events `BrakeEngaged` at 3.0000000000000133 (4.44e-15) and `BrakeStick` at 7.499999999999913 (1.16e-14), no other; `Omega` 1.94e-14; `abs(Omega)` after `t_s` 0; each integrator | yes |
| MS1 | RK4 `1e-8`, Newmark `1e-4`; `1e-14` | period RK4 3.324e-9, Newmark 5.263e-5 (20 sign changes); identity 0 | yes |
| R1 | empty; pass; applies | `git diff --stat 1bfbc820 HEAD` of F-1062's test file and patch empty; `region_dof_f1062` 9 passed; its patch applies | yes |
| R2 | bits; `1e-13` | `new` and `with_connectors` without extras equal bit for bit; the path of D6 with a zero table 0; each integrator | yes |
| N2 | 16 of 16; the control builds | 16 of 16 refused with names; the control builds | yes |
| B0 | pass | `baseline_hashes` 3 passed, 1 ignored (existing) | yes |
| DE | pass | R0 above; `rcfd-fv --lib` 116 passed, 6 ignored (existing); `docs_site` 2 passed (on the registration) | yes |
| BF | as stated | `git diff 0a3a3f4e --stat` before this addendum: this ADR only; with this commit the proposal file | yes |

Mutations, on one `git archive` copy of 0f09ebc5 made a git repository, built in `target/mutation`, each text found once
and `git diff --stat` showing one line of `crates/rcfd-fv/src/region_dof.rs` changed before its run. M0 passed (10
passed, 1 ignored). M1's committed patch applied by `git apply`: its `expect-fail` command exit 101
(`t1_table_torque_spin_up` panicked at line 105, the step refused when the speed leaves the table).

| Id | Must be caught by | Failing tests and rows | Result |
|---|---|---|---|
| M1 | T1 | `t1_...` (step refused at line 105), `t2_...` (a) 3.19e-1 RK4, 3.04e-1 Newmark, and (c) | caught by T1 |
| M2 | B1 (b), B2-A1 | `b1_...` (b) `Omega` 3.455, load 2.0; `b2a1_...` no stick, `Omega` 7.667 | caught by both |
| M3 | L1 | `l1_...` rate after 1.0, position 8.33e-1; `l2_...` | caught by L1 |
| M4 | T2 (b), (c) | `t2_...` (b) and (c), each integrator | caught by T2 |
| M5 | MS1 | `ms1_...` period 8.47e-3 RK4, 4.86e-3 Newmark; identity 1.0e-2 | caught by MS1 |
| M6 | B1 (a), B2-A1 | `b1_...` (a) `abs(Omega)` 3.0, load 1.0; `b2a1_...` `Omega` 1.0, after `t_s` 0.9 | caught by both |
| M7 | N2 | `n2_...` 14 of 16 | caught by N2 |

7 of 7 caught, each by the check it must be caught by. The copy was deleted after the runs. `python scripts/roadmap_proposals.py
check --start 1127` and `python scripts/process_report.py --check` are run after this commit; their
output is in the report.

Deviations: none from the registered checks, limits or runs. Not run: the known-miss record of ADR 0950's B2 (held by
rule 2, as registered). Actual size: done; 0 further registrations; 0 heavy runs; 0 questions; about 125000 bytes read.

Decision by the registered rule: **done**. Every clause held in its registered run with no amendment of this
registration (T1, T2, L1, L2, S1, B1, B2-A1, MS1, R1, R2, N2, B0, DE and BF met), the defaults are bit-identical (R1, R2,
B0, BF) and each of M1 to M7 was caught by a registered check.

## Open questions for the maintainer

None; no question of scope arose.

## For the lead: roadmap entries

> Status: done.

> Note: ADR 0952, 2026-11-30, done: ADR 0950's checks run again on main with B2 in amendment 1's form and no amendment all held (table spin-up within 4.5e-14 RK4 and 1.2e-7 Newmark of a/b, stops, limits, brake stick and slip and events within 2e-14, series-spring period within 3.3e-9 and 5.3e-5, 16 of 16 refusals, F-1062's results bit for bit) and 7 of 7 mutations were caught.

> Follow-ups: none.

The same entries are in `docs/roadmap/proposals/0952-F-1063.json`.

## Answers of the maintainer (2026-11-30), written by the lead

No open questions. Merged at 78b563e1; F-1063 recorded done.
