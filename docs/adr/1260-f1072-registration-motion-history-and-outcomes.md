# ADR 1260: F-1072 registration: the motion history as a result, and its outcomes classified by fixed rules

Status: **REGISTERED 2026-12-21, written before any code of F-1072 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1072-motion-history.md` ([the brief](briefs/f1072-motion-history.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1072-motion-history`, base
9a7278cef (the brief commit), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1072-motion-history`, scratch folder
`E:/projects/cfd/w49i-work/f1072-motion-history-scratch`. The part is the whole item.

Size (agent): done; 0; 0; 0; 700000

(Expected done; no further registration; no test over two minutes; no question that rule 6 must leave open is foreseen;
about 700 000 bytes read.)

## What was read

AGENTS.md, the rules (version 7) and the brief, whole. The entries of F-1066, F-1069, F-1070, F-1071, F-1072 and F-1224 in
`docs/roadmap.json`. ADR 0941 whole, ADR 1241 whole, ADR 1233's arithmetic and check table. The code:
`crates/rcfd-fv/src/motion_mesh.rs` (the sources, `step_explicit`, `SlidingJoin`), `crates/rcfd-fv/src/region_dof.rs`,
`crates/rcfd-api/src/motions.rs` (the builder and the drive), `crates/rcfd-api/src/sim/sliding.rs`,
`runctl::write_results`, `report_values` and the end of a run in `crates/rcfd-runner/src/runner.rs`, `read_metrics` in
`crates/rcfd-workspace/src/queries.rs`. The tests `solved_rotation_f1066.rs` and `motions_connectors_f1069.rs` (their
cases), `docs/process/tolerances.md`.

No published source is needed beyond ADR 0941's: the item records numbers the run has and reads them by definitions fixed
here. The first-order spin-up `Omega = Omega_b (1 - exp(-t/tau))` is ADR 0941 D10 (Pedersen and Dahlberg 2024, Eq. 50 to
52, read there). No vendor document was read. No probe was run.

## Design

### The history (`rcfd_api::motion_history`)

A run whose mesh technique is driven by a motion of `[motions]` records one row per step, and one for the start, of every
motion the run advances: the prescribed motion that drives the technique, or every solved motion of the system (the lumped
ones with it). A motion that nothing names is not advanced (ADR 1241) and has no history; a run that advances none has no
recorder. The columns of `<output directory>/motions/<name>.csv` (`results/motions/<name>.csv` with the default directory):

| Column | Meaning |
| --- | --- |
| `time_s` | the end of the step; the first row is the start |
| `angle_rad`, `speed_rad_s`, `acceleration_rad_s2` | the DOF's state (`DofSystem`); of a prescribed motion its turn (the speed the secant over the step, ADR 1232) |
| `fluid_torque_nm` | the torque of the fluid on the whole rotor about the axis that the row's step was advanced under (explicit: that of the start of the step), a sector's times the number of sectors; 0 for a lumped motion |
| `connector.<c>_nm`, one per connector on the motion | its torque on this motion at the row's state: `+L` on the end `a`, `-L` on `b` |
| `power_w` | `fluid_torque_nm * speed_rad_s`, the power of the fluid on the motion |
| `coupling_iterations` | the trials of the step (explicit: 1; the first row 0) |
| `coupling_residual_nm` | `abs(T_end - T_held)`: the fluid torque at the end of the step less the one the step was advanced under (the first row 0) |

So `I * acceleration = fluid_torque + sum of the connectors` on every row. The first row is the initial state with the
fluid torque of the start of the first step, evaluated under that torque. Numbers are written in the shortest form that
reads back to the same double.

How it is taken: `step_explicit` is called with a wrapper of the motion source that passes every call on, keeps the load
and the turn and counts the trials; after the step the technique's load is read once more. Both are reads, so the run's
numbers do not change. Library additions, none changing a signature: `MotionSource::system` (a default method, `None`),
and on `DofSystem` the reads `at_loads`, `loads_on`, `speed_bounds` and `speed_table_range`. The wrapper takes any source
and any `MeshTechnique`, so F-1070 and F-1071 can use it; it is wired here into `[mesh.sliding]`, the one technique a
motion drives on this base.

### The summary

`<output directory>/motions/summary.json`: per motion its kind, file, rows, time span, start, end, least and largest
speed, the list `fired` and the values of each outcome. The runner puts that object under the key `motions` of the run's
`metrics.json`, which `read_metrics` returns as it is; without the file the key is absent and `metrics.json` keeps its
bytes. Overspeed events beyond the first 20 of a motion are counted, not listed. A motion name is a file name; two names
that differ in case only are refused when the files are written, naming both.

### The rules (`rcfd_api::motion_outcomes`)

`classify(&MotionHistory) -> Outcomes`, a pure function. `Omega` is the speed, `N` the net torque (fluid plus
connectors), `D` the duration; means are trapezoidal in time. The parameters are definitions, which the acceptance hands
to this registration: `delta = 0.01`; the end window `W`, the rows of the last `0.2 D`; the fractions 0.5,
`1 - 1/e`, 0.9, 0.95; the reach 10. Each rule stands on its own and more than one may fire on a run (a spin-up that ends in
a balance fires both). Only a solved motion is classified: the speed of a prescribed one is an input. A history of fewer
than 10 rows, of fewer than 5 rows in `W`, or with a value that is not finite is not classified, and the summary says so.

- **Balance.** Over `W`: `max(Omega) - min(Omega) <= delta abs(mean Omega)`, the mean not 0, and
  `abs(mean N) <= delta G` with `G = (abs(mean T_fluid) + sum abs(mean T_c)) / 2`. The balance speed is the mean over `W`.
  The torque clause separates a balance from a heavy rotor whose speed merely changes slowly (a free decay has
  `abs(N) = 2 G`). When it does not fire the summary has `steady = false` and the predicted balance speed, if there is one.
- **Predicted balance.** The least-squares line `N = alpha + beta Omega` over `W`; with `beta < 0` its zero
  `-alpha/beta`. It counts as inside the range when it lies in the range of every table connector against speed between
  this motion and ground, and within 10 times the end speed. The reach stands for the range where there is no table and
  keeps the round-off slope of a constant torque from passing for a balance: a first-order spin-up is past a tenth of its
  balance speed after `0.105 tau`.
- **Runaway.** In the direction of the end speed: `N > 0` at the last row and in the mean over `W`; the end speed is the
  largest of the history, is above the speed at the start of `W` by more than `delta` of itself, and inside `W` the speed
  never falls by more than `delta` of the end speed below an earlier one; and no predicted balance inside the range.
- **Oscillation.** Over the last half of the run: upward crossings of the mean, counted with a band of `delta/2` of the
  history's largest `abs(Omega)` on either side; at least three (two whole periods). Period: the time from the first to the
  last over their number less one; amplitude: half the range between them, at least `delta` of the largest `abs(Omega)`;
  mean: over those whole periods. The spread of the periods is reported.
- **Spin-up.** Not a runaway. The final speed is the balance speed if that fires, else the oscillation's mean if that
  fires, else the end speed, and the summary says which. In its direction: the start speed is at most 0.5 of it, and after
  the speed first reaches 0.5 of it, it never falls below that again. The times, from the start, are the first crossings of
  the fractions, linear between rows.
- **Overspeed.** For each limit connector on the speed attached to the motion: every run of consecutive rows whose
  relative speed is at or beyond a bound, to `1e-9` of the bound. Its start (the crossing, linear between rows), last row
  and extreme speed. A visit to the bound shorter than a step is not seen.

For a negative direction the rules act on the mirrored history.

## The cases

- **Synthetic histories**, from closed forms, `Omega_b = 1`, `tau = 1`, uniform rows `dt = 0.002` unless stated; torques
  as a fluid torque and one connector `drive` with `I = 1`:
  - HS spin-up: from rest, `Omega = 1 - exp(-t)`, drive 1, fluid `-Omega`, to `t = 3`; table range `[0, 4]`.
  - HB balance: `Omega = 1 + 0.5 exp(-t)`, drive 1, fluid `-Omega`, to `t = 10`; the same range.
  - HO overspeed: 1 rising linearly to 1.2 at `t = 2`, held to `t = 3`, falling linearly to 0.9 at `t = 10`; limit
    `governor`, `max = 1.2`; fluid `-1`, the drive the rest.
  - HR runaway: 1 to `t = 2` in balance, then the resistance is gone and `Omega = 1 + 0.5 (t - 2)` to `t = 10`; limit
    `governor`, `max = 10`.
  - HR2 runaway by range: HS to `t = 1` with the table range `[0, 0.8]`.
  - HP oscillation: `1 + 0.1 sin(2 pi t)` to `t = 10.3`, the torque `I dOmega/dt`; limit `max = 2`.
- **Runs** (ADR 1233's and ADR 1241's cases, annulus and 60 degree sector): RD the free decay S1 of ADR 1233 (`I = 20`,
  `Omega_0 = 1`), 200 steps; RT the table torque S3 on the sector, 600 steps; RG ADR 1241's E4 (table against time, speed
  limit, brake; sector, 200 steps); R5 ADR 1241's E5 (two motions, shaft, controllers; sector, 100 steps); RP a prescribed
  constant speed 1 on the sector from the Couette field, 200 steps; R0 the sector with `angular_velocity = 1` and no
  motion, 5 steps.

## Checks

Kinds by rule 14. "Acceptance" is F-1072's. "Row n" is the row of the [tolerance table](../process/tolerances.md).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| M1 each rule fires on its own history and on no other: `fired` of HS, HB, HO, HR, HR2, HP, and of the six mirrored | exactly `spin_up`; `balance`; `overspeed`; `runaway`; `runaway`; `oscillation` | acceptance ("each rule fires on a synthetic history built for it and on none of the others") | as stated | exact | code verification |
| V1 HS's four times against `-ln(1 - f Omega_end)` | relative `<= 1e-3` | tolerances row 3 (a closed form exact only for the continuum) | `1e-6` | 1000 | code verification |
| V2 HB's balance speed against 1; HP's period, amplitude and mean against 1, 0.1 and 1 | relative `<= 1e-3` | tolerances row 3 | `1e-4` | 10 | code verification |
| V3 HO's one event: start 2, last row 3, extreme 1.2; HR2's predicted balance speed against 1 | relative `<= 1e-6` | tolerances row 3 (exact for the discrete problem) | `1e-12` | `1e6` | code verification |
| N1 near misses, each a history one clause away: a speed whose range over `W` is 1.1 %; HB's speeds with the drive removed; a heavy free decay (0.1 % in all); HO with the bound `1e-6` higher; HR2 with the range `[0, 4]`; HR ending with a fall of 2 % ; HP with the amplitude 0.009; HP to `t = 3` (fewer than three crossings in its half); HS started at 0.6; HS with a drop below half its end speed after reaching it | the clause's rule does not fire | acceptance ("on none of the others"); negative controls of M1 | does not fire | exact | code verification |
| N2 HP cut at 64 phases of its last period, and the same about a mean of 0 | `fired` is exactly `oscillation` | acceptance, as M1 | as stated | exact | code verification |
| N3 HS followed to `t = 10`: a spin-up that reaches its balance | exactly `spin_up` and `balance`, the final speed the balance's | the design (rules stand on their own) | as stated | exact | code verification |
| D1 the D10 decay (RD, annulus and sector): angle, speed, acceleration and fluid torque of every row of the tree run's history against the library run's own record (`SolvedRotation`), the largest difference over the largest value of the column | `<= 1e-12` | acceptance ("equals the run's own record to round-off"); tolerances row 2 | 0 | exact | code verification |
| D1c D1 with the library's inertia `20 (1 + 1e-6)` | the speed's measure `> 1e-12` | negative control of D1 | `1e-8` | `1e4` | code verification |
| D2 RD: the CSV read back equals the history; `coupling_iterations` 1; the residual of row n equals `abs(T_(n+1) - T_n)` of the fluid torque; the power equals torque times speed; `fired` empty | equal, bit for bit | acceptance (the columns); the design | equal | exact | code verification |
| T1 the equation of motion on every row of R5 (rotor and motor) and RG, the start included: `abs(I alpha - N)` over the largest `abs` torque of the motion | `<= 1e-12` | tolerances row 2 (acceptance: "each connector's torque") | `1e-15` | 1000 | code verification |
| T2 RP: the mean fluid torque of the last 100 rows against `-c` | relative `<= 2.35e-2` | ADR 1233 T0 | `1.6e-2` | 1.5 | code verification |
| O1 RT: `fired` is exactly `spin_up` and `balance`; the balance speed against `a/(b + c) = 1` | relative `<= 1.28e-2` | ADR 1233 S3; acceptance ("the balance speed and whether it is steady") | `8e-3` | 1.6 | code verification |
| O2 RG: `fired` is exactly `overspeed`, on `governor`; its start against the time of the library run's `SpeedHeld` event | `<= dt = 5e-3` s | acceptance ("overspeed events against limit connectors"); the resolution of a row | `1e-3` | 5 | code verification |
| W1 the files: RG's results directory holds `motions/rotor.csv` and `motions/summary.json` beside today's files; R5's also `motions/motor.csv`; a case with a motion that nothing names holds no `motions` | as stated | acceptance ("writes results/motions/<name>.csv") | as stated | exact | code verification |
| W0 R0 and a steady cavity (no motions): the names of the files `write_results` writes and the hash of each, against those recorded on the base's code before any code of this item (a file whose bytes differ between two runs of the base is compared by name only and named) | equal | acceptance ("a run without motions writes exactly the files it wrote before"); tolerances row 1 | equal | exact | unchanged default output |
| Q1 RG as a project run through `rcfd-runner`: `read_metrics` returns under `motions` exactly the run's `summary.json`, with `fired = ["overspeed"]` for the rotor; a run without motions has the keys of today and no `motions` | as stated | acceptance ("a summary in the run's metrics read by read_metrics") | as stated | exact | code verification |
| BH `cargo test -p rcfd-api --release --test baseline_hashes` | unchanged, passing | rule 3 | passing | exact | unchanged default output |
| X the existing files, unedited: `motions_connectors_f1069` (its P rows hold the bits of a prescribed motion, its E rows those of a solved one), `solved_rotation_f1066`, `motion_mesh_f1065`, `motion_mesh_bits_f1065`, `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_named_interface_f1031`, `sliding_planar_case_f729`, `case_schema_page`, `feature_registry_f1108`, `postprocessing` (rcfd-api); `region_dof_f1062`, `region_dof_f1063`, `region_dof_f1064` or the files of those items (rcfd-fv); `project_runs_w48f`, `project_w48f`, `tool_list_f275` (rcfd-mcp); `runner_w47b` (rcfd-runner); `--lib` of rcfd-fv, rcfd-api and rcfd-runner | pass (heavy ignored records not run) | rules 3 and 7 | pass | exact | unchanged default output |

### Mutations (rule 16)

On the worktree, the file restored after each. New test files: `crates/rcfd-api/tests/motion_outcomes_f1072.rs` (M, V,
N), `crates/rcfd-api/tests/motion_history_f1072.rs` (D, T, O, W), `crates/rcfd-mcp/tests/motion_metrics_f1072.rs` (Q).

- MU1 the recorder drops the number of sectors: D1 on the sector expected. Committed as
  `crates/rcfd-api/tests/motion_history_f1072.mutation.patch`.
- MU2 the runaway rule ignores the table's range: M1 (HR2) expected.
- MU3 the balance rule drops the torque clause: N1 expected.
- MU4 a connector's torque on its end `b` keeps the sign of `a`: T1 expected.
- MU5 the first row is not evaluated under the first load: T1 expected.
- MU6 the runner does not add `motions`: Q1 expected.
- MU7 the oscillation's amplitude clause is dropped: N1 expected.
- MU8 the spin-up's clause of falling back is dropped: N1 expected.

## Decision rule

Done when every row is met and every negative control fails its check as it must. Partial when any row misses or is not
run: the miss is kept as a `*_known_miss` test with its limit and diagnosed. Todo if the history cannot be taken without
changing the run's numbers.

No golden, inventory row, tools-list entry or existing test needs an edit: the item adds no case key and no tool.

## What is not covered

Motions on a dynamic mesh (F-1070) and in a rotating frame (F-1071), which call the recorder when they are built; the
sub-iterated coupling (F-1067), whose trials the recorder counts. The history of the F-229 body of `six_dof`. A drift
under an oscillation, and an oscillation of fewer than two periods in the last half. A table between two motions gives no
range to the runaway rule (its argument is a difference of speeds). The history is written with the other results at the
end of a run; a run that is killed leaves none. The Studio shows nothing new.

## Amendment 1 (2026-12-21): a check of the first row under a load

Written after the registered run and after the mutations, before any code or run of the row below. Mutation MU5 (the first
row is not evaluated under the first load) was **not caught**: T1 passed with it. The cause is the set-up of T1. R5 and RG
start from a fluid at rest with the rotor at rest, so the fluid torque of their first row is 0 and evaluating the state
under it changes nothing. D1 compares the rows from the first step on, and so leaves the first row out. The first row's
acceleration under a load therefore had no check. No registered row or limit is changed; one row is added:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T1b the equation of motion as T1 on RD (sector, `I = 20`, 5 steps), the start included, where the fluid torque of the first row is not 0 (asserted) | `<= 1e-12` | tolerances row 2, as T1 | `1e-15` | 1000 | code verification |

MU5 is run again after T1b has passed on the unmutated code: T1b is expected to fail. If it does not, the decision is
partial. T1b is a new test in `crates/rcfd-api/tests/motion_history_f1072.rs`; the tests there are not changed.

## Addendum 1: results (2026-12-21)

Release profile, Windows. Each registered run was made once; later repeats are named as such.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| M1 | exact | the six histories and the six mirrored fire exactly their own rule | yes |
| V1 | 1e-3 | at most 6.3e-7 | yes |
| V2 | 1e-3 | balance 7.25e-5; period 0; amplitude 2.2e-16; mean 4.4e-16 | yes |
| V3 | 1e-6 | 0 | yes |
| N1 | does not fire | none of the ten fires its rule | yes |
| N2 | exact | 128 of 128 | yes |
| N3 | exact | `spin_up` and `balance` | yes |
| D1 | 1e-12 | 0, 0, 0, 0 on the annulus and on the sector | yes |
| D1c | above 1e-12 | 7.466e-8 annulus, 7.448e-8 sector | yes |
| D2 | bit for bit | 201 rows equal, `fired` empty | yes |
| T1 | 1e-12 | R5 rotor 1.886e-16, motor 0; RG 0 | yes |
| T1b (amendment 1) | 1e-12 | 0, the first fluid torque -1.6117 | yes |
| T2 | 2.35e-2 | -1.607e-2 | yes |
| O1 | exact; 1.28e-2 | `spin_up` and `balance`; 7.06e-3 | yes |
| O2 | exact; 5e-3 s | `overspeed` on `governor`; 1.3e-3 s | yes |
| W1 | as stated | as stated | yes |
| W0 | equal | equal | yes |
| Q1 | as stated | as stated | yes |
| BH | passing | 3 passed, 1 ignored | yes |
| X | pass | every file passes but `runner_w47b`: 12 passed, **1 failed**, 1 ignored | **no** |

### The miss of X

`s4a_killed_runner_is_recovered_without_loss_or_duplicates` failed at its assertion "the solver died with the runner". It
is intermittent. Repeats of that test, made as a diagnosis and not as a replacement of the registered run:

| Repeats | base's `runner.rs` | this item's |
| --- | --- | --- |
| single runs, before the comparison | not run | 1 of 10 failed |
| the whole file | not run | 0 of 3 failed |
| one set after the other | 5 of 60 failed | 11 of 60 failed |
| interleaved, later the same day | 0 of 100 failed | 0 of 100 failed |

So the failure occurs without this item's runner code. The 5 against 11 is not a significant difference (Fisher,
`p` about 0.18) and does not show the two equal either; the interleaved set did not reproduce the failure at all. In all
sets the solver program was this item's build. The item's runner code runs only at the end of a run. The cause is **not
proven**. A guess that was not confirmed: the test's first run is short (`long_steps() / 2`) and may end by itself before
the test looks for its process.

### Mutations

MU1 failed D1 on the sector, and T1; MU2 M1 (HR2), and V3; MU3 N1; MU4 T1; MU6 Q1; MU7 N1; MU8 N1, and N2. MU5 was
**not caught** by the registered checks (T1 passed); after amendment 1 it fails T1b, at 0.98, and nothing else.

### Deviations

- T1b was added by amendment 1 after the registered run.
- After the registered run one expression of the runaway rule was rewritten for clippy (`map_or(true, ..)` to
  `is_none_or(..)`, the same meaning). The three rcfd-api test files of the item and Q1 were run again after it and pass;
  BH and X were not.
- The hashes of W0 were recorded with the base's rcfd-api and rcfd-fv while the edit of `runner.rs`, which W0 does not
  use, was already in the tree. They are compared on Windows only; the file names on every platform.
- No `*_known_miss` test was written for X: the failing test is an existing one and stays as it is.

Not run: the ignored heavy records of the existing files. Actual size: partial; 0; 0; 1; about 900000 (the last an
estimate).

### Decision

**Partial**, by the registered rule: "Partial when any row misses", and X missed. Every clause of the acceptance is met
by its own rows (M1, N1 to N3, D1, D2, T1, T1b, O1, O2, W0, W1, Q1); what is missing is a clean X.

## Open questions for the maintainer

1. `s4a` of `runner_w47b` is intermittent and is an existing test. (a) A diagnosis first, and an edit of the test only if it
   proves the set-up at fault, by the maintainer's word; (b) leave it. Recommended: (a).

## For the lead: roadmap entries

Status proposed: partial.

> ADR 1260, 2026-12-21, partial: a run with motions writes motions/<name>.csv and motions/summary.json, and read_metrics returns the summary under the key motions; spin-up, balance, overspeed, runaway and oscillation are classified by fixed rules in rcfd_api::motion_outcomes, each firing on its own synthetic history and on no other; the free decay equals the run's own record exactly (limit 1e-12), and runs without motions keep their files; every clause of the acceptance is met, but the registered run of the existing file runner_w47b had one failure of the intermittent test s4a, which also fails with the base's runner code.

> Gap: every clause of the acceptance is met; the registered row X is not: runner_w47b's s4a_killed_runner_is_recovered_without_loss_or_duplicates failed in its one registered run. It is intermittent and fails with the base's runner code too (5 of 60; 11 of 60 with the item's; 0 of 100 each interleaved); its cause is not proven.

Follow-up, for the lead to number or to register under this item (rule 13):

> Title: the intermittent failure of s4a in runner_w47b. Deps: none. Acceptance: the cause is shown by a check that fails on demand, and after the remedy 200 of 200 runs of s4a pass under a parallel build load.
