# ADR 1142: F-1191 registration: why three flow results differ on Linux

Status: **REGISTERED 2026-12-16, written before any code of F-1191 and before any run of its checks.** What was done
before this text: reading (below) and the arithmetic of "Estimates". No test, patch, script or workflow of this work
exists yet, and nothing was built or run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1191-linux-flow-results.md` ([the brief](briefs/f1191-linux-flow-results.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1191-linux-flow-results`, at
the brief's commit aa02d0922 (`aa02d0922693083955082d17e06948f0acf346e3`), the base B of this work. Scratch folder
`E:/projects/cfd/w49i-work/f1191-linux-flow-results-scratch` (S below).

Size (agent): partial; 0; 2; 3; 420000

## The item and this part of it

The acceptance of F-1191 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. From one dispatched Linux gate, every failed test is listed with its class (a recorded hash differs, a result differs beyond its tolerance, output bytes differ, a regenerated file differs, other) and the classes add up to the failed set. For each test whose result differs physically (six in ADR 1141) the registration's table states what makes it depend on the platform, shown by a run and not read from the source, and whether the same record moves on Windows under a registered perturbation. Then, by the option the maintainer has named in ADR 1141 and with no existing test edited beyond what that word allows, a dispatched Linux gate fails no test outside a list the maintainer has approved row by row, and the Windows gate's failed set, every Windows record and baseline_hashes are unchanged.

This registration covers three of the six tests of the second sentence, as the brief assigns them:
`naca0012_17_degrees_steady_f884::f884_ft_g_fast_run_keeps_its_lift` (FT-G below),
`naca0012_17_degrees_steady_f884::f884_ft_t_fast_run_keeps_its_lift` (FT-T) and
`f885_kept_gradient_lag::f885_kg_short_run_on_the_check_h_path` (SR). The clauses of this part, from the brief:

- **c1** per test, the iteration at which the Linux and the Windows histories first differ, by how much, and how the
  difference grows, from histories printed on both platforms at the same commit;
- **c2** per test, which operation first differs (the scout of [ADR 1141](1141-the-linux-gates-failures-against-windows-records-scoping-record.md)
  names the C library's `powf` in the Spalart-Allmaras source term: shown, or shown otherwise);
- **c3** per test, whether the record moves on Windows under a registered perturbation of the last bit;
- **c4** for FT-G, whether the Linux run diverges, converges to another state, or is in transit at 600 iterations, and
  what a longer run does on both platforms;
- **c5** per test, the options for the maintainer with a recommendation; nothing existing is edited.

The classification of all failures, the other three tests and the list of tests the Linux gate does not run are not
this registration's.

## A difference between the brief's goal line and its decision, and which is followed

The brief's goal line and its task 4 name one full gate on GitHub as the registered run, and its task 3 says to register
no check that needs an ignored test. The brief's section "What the lead decided" says a Linux measurement is a run of a
temporary job on `gate/f1191-linux-flow-results` and that "a full gate run is registered as not needed: nothing an
existing test runs is changed"; the lead's start line of this agent says the same (the Linux runs of the temporary job,
the local Windows runs the registration names, and a full gate registered as not needed). The section and the start
line are followed. **A full gate run is not needed and is not made**: this work adds one test file and changes no
library code, no existing test, no golden and no workflow on the branch, so no existing test runs anything different.
The measuring runs are `#[ignore]`d records (rule 7), since they would add about ten minutes to every gate for a
diagnosis that is read once; two fast tests on the same code are not ignored. Taken on the maintainer's standing
instruction of 2026-11-11 (take the recommendation).

## What was read

- `AGENTS.md`, the rules (version 6) and the brief, in full, before anything else.
- The entry of F-1191 in `docs/roadmap.json` (by a script), ADR 1141 in full.
- `crates/rcfd-api/tests/naca0012_17_degrees_steady_f884.rs` and `crates/rcfd-api/tests/f885_kept_gradient_lag.rs` in
  full; the cases `docs/investigations/f884-naca0012-17-steady/cases/KG-a17.toml` and `KT-a17.toml`.
- [ADR 0770](0770-f884-registration-naca0012-17-degrees-steady-iteration-diagnosis.md): the row FT-x, amendment 1 and the addendum's
  lines on the fast tests; [ADR 0824](0824-f885-registration-the-lag-of-the-kept-convection-gradient-its-arms-a-corrected-variant-and-check-h.md): the rows SR
  (limit 1e-6, measured 4.603e-10 on Windows); [ADR 0137](0137-linux-gate-platform-values.md): the rule for a Linux
  value; [ADR 0167](0167-job49d-naca0012-aoa-sweep-with-the-sa-drag-fixes-at-500-chords.md): D5;
  [ADR 0653](0653-f723-registration-daily-full-gate-with-failures-attributed-to-adrs.md): the lines on the Windows job.
- `.github/workflows/gate.yml` in full and the `on:` blocks of the four other workflows: none runs on a push to a branch
  other than main, and only the job `issues` of `gate.yml` may write issues.
- The code on the path of the f884 tests: `crates/rcfd-turb/src/sa.rs` (`fw`, line 245, calls `powf(1.0 / 6.0)` once
  per cell and iteration in the serial loop of `update`, line 857; `r_function`; the wall loop of `update`, which calls
  the wall law's `u_tau`), `crates/rcfd-turb/src/wall.rs` (`u_tau`, a bisection on the law, and
  `u_tau_from_velocity`, which calls `ln`), `crates/rcfd-mesh/src/transform.rs` (`cos_sin_deg` calls `sin_cos` once
  for the rotation by -17 degrees), `crates/rcfd-fv/src/simple.rs` line 803 (`powf(1.0 / dim)` of the total volume,
  in the pseudo-time mode `Auto` only), `crates/rcfd-linalg/src/vecops.rs` lines 1 to 40 (sums in fixed chunks of
  4096, "thread-count independent", ADR 0943 D2a), and `crates/rcfd-api/src/sim.rs` (`step`, `run`, `field`,
  `step_report_values`, `seed_fields`, which refuses a case with a turbulence model).
- The scout's notes `E:/projects/cfd/w49i-work/gatefix-linux/linux-failures-scoping.md` (the passages on the three tests
  and section 4) and the lines of the three tests in the logs and times files of run 49811006578: FT-G
  `cl_eff -7.2348112719 after 600 iterations, converged false` (22.6 s), FT-T `0.6428643171` (22.3 s), SR
  `largest relative difference 2.509e-4` (34.3 s; 1.65 s per step).
- A source for the maths functions (rule 4), fetched and read here: the Rust standard library's documentation of `f64`
  for 1.99.0, <https://doc.rust-lang.org/1.99.0/std/primitive.f64.html>. Under `powf`, `powi`, `sin_cos`, `exp` and `ln`
  it has the section "Unspecified precision": "The precision of this function is non-deterministic. This means it
  varies by platform, Rust version, and can even differ within the same execution from one invocation to the next."
  Under `sqrt`, the section "Precision": "The result of this operation is guaranteed to be the rounded
  infinite-precision result. It is specified by IEEE 754 as squareRoot and guaranteed not to change." Which library
  each platform's build calls, and whether its results differ at the arguments of these runs, is not taken from memory:
  it is measured (P and I below). No vendor documentation is a source.

## Estimates (arithmetic done beforehand)

- A difference of one unit in the last place of a value of order 1 is 2.2e-16. To reach the tolerance 0.018 of FT-x
  within 600 iterations it must grow by 8e13, a factor 1.055 per iteration on average. Linux gave FT-G -7.23 against
  0.057 and FT-T 0.643 against 0.685, so the growth on that path is at least that if the cause is of the size of a
  last bit. Estimate: both records move by more than 0.018 on Windows under a last-bit perturbation.
- SR: 2.5e-4 after 20 steps against 4.6e-10 on Windows. From 2.2e-16 that is a factor 4 per step. Estimate: a last-bit
  perturbation on Windows gives more than 1e-6.
- Times, from the Linux run: 38 ms per iteration of the f884 fast case, 1.7 s per step of SR. The records below are
  5400 iterations per f884 case (about 3.5 minutes each), 60 steps of SR (about 2 minutes), two 600-iteration records
  (25 s each).

## Design

One new test file, `crates/rcfd-api/tests/f1191_linux_flow_results.rs`, with copies of the helpers of the two existing
files that build the cases (`fast_case` of the f884 file; `sections`, `list`, `h_text`, `sim_of` and the per-step
values of `run_h` of the f885 file). No library code, existing test or golden is changed. New files under
`docs/investigations/f1191-linux-flow-results/`: the patch I, the comparing script `compare.py` and the logs of the
registered runs. The workflow of the temporary job exists only in one commit on `gate/f1191-linux-flow-results`, on top
of the head of this branch; it is never on this branch.

**Digest.** FNV-1a, 64 bits, over the little-endian bytes of `to_bits()` of each value in order (Fowler, Noll and Vo;
the constants 0xcbf29ce484222325 and 0x100000001b3; recalled from memory, no source could be read here, and nothing
depends on them but that the two platforms use the same function, which the control F2 checks by a fixed vector).

**Histories (c1).** Each run steps with `Simulation::step` and prints after every iteration k: `cl_eff` and `cd_eff`
as bits and decimal, the three residuals of the step summary, and three digests: of `ux` and `uy`, of `p`, of `nut`
and `nuTilda`. Before the first iteration it prints digests of the mesh points (after the transform), the cell
volumes, the wall distance and the fields, and writes the points as bits to a file. After iteration 600 the f884 runs
print `cl_eff` and `cd_eff` only. SR prints after every step the 21 values the existing test compares, as bits, and
digests of `ux`, `uy`, `uz`, `p`, `k`, `omega`. `compare.py` reads the Windows and the Linux log of the same commit and
gives, per test: the first line at which a digest differs (k1); the difference of `cl_eff` (for SR: the largest
relative difference of the 21 values) at k1 and at every later iteration; and the growth factor per iteration as the
slope of a least-squares line through the logarithm of the difference from k1 to the first iteration at which it exceeds a
tenth of its largest value.

**Arms (c3).** Base: the case of the existing test. Plus and minus: the same with the x component of the initial
velocity (`[initial] velocity`, 1.0 in the f884 cases) one unit in the last place up (bits + 1, `1.0000000000000002`)
and down (bits - 1, `0.9999999999999999`); for SR the axial component `u_in` of `[initial] velocity`, bits + 1 and
bits - 1. Only the initial field changes: the boundary values keep the base's bits. This is the brief's "initial field
changed by one unit in the last place", in a new file. The parameters are these and no others; nothing is searched for.
**The rule of c3, fixed here:** a record is "of one trajectory" when the plus or the minus arm on Windows gives a
checked value that differs from the base arm's by more than the existing test's own tolerance (0.018 in `cl_eff` at
iteration 600 for FT-G and FT-T; 1e-6 as the largest relative difference of the 21 values over the 20 steps for SR);
it is "of the method to the test's tolerance" when both arms stay within it.

**Longer runs (c4).** The base and the plus arm of KG-a17 and KT-a17 run 2400 iterations (`max_iterations` and
`min_iterations` 2400 in place of 600); the minus arm runs 600. **The rule of c4, fixed here,** per platform and arm,
over the window of the last 600 iterations of the 2400: "diverged" when the simulation reports a failure or
`cl_eff` is not finite or `abs(cl_eff) > 100` (the criterion of the existing FT-U); else "steady" when the window
range of `cl_eff` is at most 0.005 and of `cd_eff` at most 0.0005 (ADR 0167 D5's thresholds); else "not steady".
FT-G's Linux value at 600 is then: "diverging" if the Linux base arm is diverged at 2400; "another state" if both
platforms are steady and their values differ by more than 0.018; "in transit at 600" if both are steady and agree
within 0.018; "not settled at 2400" otherwise, with the window's mean, minimum and maximum of both.

**Which operation (c2), by two means.**

- P, the function table: `f1191_maths_probe_record` prints the bits of `powf(x, 1/6)` at 4096 arguments
  `x = 2^(-40 + 41 i / 4096)`, of `ln` and `exp` at 4096 arguments each (`ln` at the same x; `exp` at
  `-20 + 40 i / 4096`), of `sin_cos` at `i * 90 / 4096` degrees through `to_radians`, of `tanh`, `cbrt`, `atan2`,
  `hypot`, `powi(6)` at the same x, and of `sqrt` as the control, with one digest per function, and the exact call of
  the rotation: `(-17.0f64).to_radians().sin_cos()`. `compare.py` counts, per function, the arguments at which the two
  platforms differ and the largest difference in units of the last place.
- I, the instrumented build: a patch `docs/investigations/f1191-linux-flow-results/instrument.patch`, applied to the
  working tree for the instrumented runs only and never committed as code. It adds prints and counters and changes no
  arithmetic: in `sa.rs`, once per call j of `update`, a line with the count and the digests of `r`, of the argument of
  `powf` in `fw` and of its result, in the order of the serial loop, and a line with the digests of the arguments
  `(uu, y)` and of the results of the wall law's `u_tau` in the wall loop; in `transform.rs`, the bits of the angle and
  of the cosine and sine; in `simple.rs`, the bits of the argument and the result of the `powf` of mode `Auto`.
  **The reading, fixed here:** the lines of the instrumented 600-iteration record of a case are compared between the
  platforms in the order printed. The first line that differs names the operation: a library line whose input digests
  agree and whose output digest differs names that function as the first operation that differs (for `fw`: `r` and
  the argument agree, the result differs: `powf`; `r` agrees, the argument differs: `powi`); a library line whose
  first input digest differs, or a line of the test, means the first difference is in an operation that is not
  instrumented, and c2 is then "shown otherwise, not located" for that case. The scout's statement holds for a case
  when the reading names `powf` in `fw`.
- SR is read by stage only: the first of the mesh points, the cell volumes, the wall distance, the initial fields and
  the fields after step k whose digest differs between the platforms; where it is the mesh points, the number of
  coordinates that differ and their largest difference in units of the last place, from the two files of points. Its
  path (the fan mesh generator, k-omega SST, the rotating frame) is not instrumented.

**Threads.** The hosted runner has 4 processors and this machine more. To tell a difference of the platform from a
difference of the thread count, the 600-iteration record of KG-a17 is run on Windows with the default pool, with
`RAYON_NUM_THREADS=1` and with `RAYON_NUM_THREADS=4`, and the Linux job prints `nproc`.

**The tests of the new file.**

| Test | Ignored | What it runs |
| --- | --- | --- |
| `f1191_fw_agrees_with_an_arithmetic_sixth_root` (F1) | no | `rcfd_turb::sa::fw(r, 0.3, 2.0)` at `r = 0.05 k`, k = 1 to 40, and r = 10, against `g * root6((1 + 64) / (g^6 + 64))` with g^6 by products and `root6(x)` the cube root of `sqrt(x)` by 200 Newton steps `y = (2 y + s / (y y)) / 3` from `max(s, 1)`: arithmetic and `sqrt` only |
| `f1191_controls_of_the_digest_and_the_perturbation` (F2) | no | the digest of a fixed vector equals a constant computed by hand from the definition for the one-value vector `[0.0]` (eight zero bytes), changes when one bit of one value changes and when two values are exchanged; each perturbed case text differs from its base in the one line, and the parsed value has the base's bits plus or minus one |
| `f1191_kg_histories_record`, `f1191_kt_histories_record` | yes | base 2400, plus 2400, minus 600 iterations of KG-a17 and of KT-a17 |
| `f1191_sr_histories_record` | yes | base, plus and minus, 20 steps each of the SR path |
| `f1191_i600_kg_record`, `f1191_i600_kt_record` | yes | base, 600 iterations, the lines of every iteration |
| `f1191_maths_probe_record` | yes | P |

## The registered runs

Each is made once. Windows is this machine (release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under S, the free commit
memory read before each); `T` stands for `cargo test -p rcfd-api --release --test f1191_linux_flow_results`.

- **W0** `T` (the two fast tests).
- **W1** `T -- --ignored --nocapture --test-threads=1` (every record; the log is committed).
- **W2** `RAYON_NUM_THREADS=1 T f1191_i600_kg_record -- --ignored --nocapture`; **W3** the same with 4.
- **W4** with the patch I applied to the working tree: `T f1191_i600 -- --ignored --nocapture --test-threads=1`; the
  patch is then reversed and `git status --short` shown empty.
- **WM** the mutations (below), each against the one test that should catch it.
- **L1** one run of the temporary job on `gate/f1191-linux-flow-results` (ubuntu-24.04, the gate's toolchain 1.99.0,
  `RUST_TEST_THREADS` unset, no cache), started by the push of that branch through a `push` trigger limited to that
  branch name; permissions `contents: read` only, no job that writes issues, none of the gate's steps. Its steps: print
  `ldd --version`, `lscpu`, `nproc`, `rustc -V`; W0's command; W1's command; `git apply` of the patch I; W4's command;
  upload of the logs and the files of points. Read from its log and its artifact; the branch is deleted from origin
  after it is read. A second Linux run is made only by an amendment committed before its dispatch.
- Then, as rule 7 and the brief ask: `cargo fmt -p rcfd-api --check`, `cargo clippy -p rcfd-api --all-targets -- -D
  warnings`, `cargo test -p rcfd-cli --release --test docs_site` (files under `docs/` are added),
  `python scripts/roadmap_proposals.py check --start 1196`, `python scripts/process_report.py --check`.
- Not run, with the reason: a full gate (above); `baseline_hashes` (no shared solver file is changed on the branch);
  the existing f884 and f885 tests (their path is run by the new file's copies, and V1 ties the copies to their
  records).

## Checks (rule 14)

A row of kind "measurement" has no pass limit: what is registered is that the number is produced by the named run and
read by the named rule; it is met when the run gives the number and missed when it does not (a run that fails, a log
that cannot be compared). Margins are limit over estimate.

| Check | Clause | The check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| F1 | c2 | W0 and L1: relative difference of `fw` to the arithmetic route at the 41 arguments | `<= 1e-12` | [tolerance table](../process/tolerances.md), "Same discrete problem by two routes", where only rounding separates the two | 1e-15 | 1000 | code verification |
| F2 | c1, c3 | W0 and L1: the controls of the digest and of the perturbed texts | exact | the definition of the digest; the perturbation as registered above | exact | n/a | code verification |
| V1 | c1 | W1: the copies run the path of the existing tests: base `cl_eff` at iteration 600 against R_G 0.0571143866 and R_T 0.6849084672; SR's base largest relative difference against the committed `H_dt.csv` | `<= 1e-9` absolute (f884); `<= 1e-6` (SR) | the ten printed digits of ADR 0770's record; ADR 0824, row SR | 5e-11; 4.6e-10 | 20; 2000 | code verification |
| V2 | c1 | W1: the three digests at iterations 1 to 600 of the 600-iteration record equal those of the base arm of the 2400-iteration run, for KG and KT | equal | the cap of the iterations must not act before it is reached (`run` is a loop of `step`, read above) | equal | n/a | code verification |
| V3 | c2 | W1, W2, W3: the three digests at iteration 600 of the KG record are equal with the default pool, 1 thread and 4 threads | equal | `vecops.rs`, ADR 0943 D2a, as read above | equal | n/a | code verification |
| V4 | c2 | W4 against W1: with the patch I the digests at iterations 1 to 600 of both cases are those without it | equal | the patch changes no arithmetic | equal | n/a | code verification |
| L0 | c1 | L1: the Linux base values are those of run 49811006578: FT-G -7.2348112719, FT-T 0.6428643171 (absolute), SR 2.509e-4 (relative, its four digits) | `<= 1e-9`; `<= 1e-3` | the digits printed in that run's logs | equal | n/a | code verification |
| H1 | c1 | W1 and L1 by `compare.py`: per test, k1, the difference at k1 and the growth factor | measurement | the brief, point 1 | k1 = 1 for the f884 cases, 0 (the mesh) for SR; growth above 1.055 per iteration, about 4 per step | n/a | solution verification |
| O1 | c2 | P: per function, the count of arguments that differ between the platforms | measurement | the brief, point 2 | `sqrt` 0; `powf` above 0 | n/a | code verification |
| O2 | c2 | W4 and L1 by the reading of I: the operation that first differs for KG and for KT | measurement, and "located" when the reading names a function | the brief, point 2 | `powf` in `fw`, at the first call | n/a | code verification |
| O3 | c2 | W1 and L1: the stage that first differs for SR, with the count for the mesh points | measurement | the brief, point 2 | the mesh points | n/a | code verification |
| P1 | c3 | W1: per test, the checked value of the plus and of the minus arm less the base arm's, read by the rule of c3 | measurement; the rule's thresholds 0.018 and 1e-6 | the tolerances of the existing tests (ADR 0770 FT-x, ADR 0824 SR) | above the thresholds for all three | n/a | solution verification |
| G1 | c4 | W1 and L1: the class of each 2400-iteration arm and of FT-G's Linux value, by the rule of c4 | measurement; the rule's thresholds 100, 0.005, 0.0005, 0.018 | the existing FT-U; ADR 0167 D5; ADR 0770 FT-x | not settled at 2400 | n/a | solution verification |
| D1 | all | `git diff --stat aa02d0922..HEAD` names only new files, and none under `crates/*/src`, no existing test, golden, hash table, roadmap or ledger file | exact | rule 3, rule 9, the brief | exact | n/a | unchanged default output |

No row is of kind validation: nothing here claims agreement with a measured case.

## Negative controls and mutations (rule 16)

- **M1, committed** as `crates/rcfd-api/tests/f1191_linux_flow_results.mutation.patch`: in `crates/rcfd-turb/src/sa.rs`
  the exponent `1.0 / 6.0` of `fw` becomes `1.0 / 5.0`. F1 must fail. Its first line:
  `# expect-fail: cargo test -p rcfd-api --release --test f1191_linux_flow_results f1191_fw_agrees_with_an_arithmetic_sixth_root`.
- **M2, scratch:** the digest of the test file made independent of the order (the bytes summed instead of hashed in
  turn). F2 must fail at the exchange of two values.
- **M3, scratch:** the perturbation of the plus arm removed (the base's bits written). F2 must fail.
- Controls inside the runs: V4 is the control of the patch I (a patch that changed arithmetic would move the digests);
  `sqrt` in P is the control of the table (a difference there would mean the comparison is wrong, not the library);
  V3 is the control of the thread count.

## Decision rule

**Done** for this part if, with no amendment: F1, F2, V1 to V4, L0 and D1 are met; H1, O1, O3, P1 and G1 give their
numbers for all three tests; O2 names a function for both f884 cases; M1 to M3 are caught. **Partial** otherwise, with
what missed. F-1191 itself stays open in either case: its first and third sentences are not this part's, and the
proposal file says what it still lacks.

## Not covered

- Which function of the fan mesh generator or of the k-omega SST model first differs for SR: O3 names the stage only.
- That `powf` is the only platform-dependent operation of the f884 path: O2 names the first; a build with the maths
  functions replaced by one implementation on both platforms would show the rest and is not made.
- Other processors: both libraries may choose a code path by the processor, so "Windows" and "Linux" here are this
  machine and the hosted runner of L1, each printed in the logs.
- Perturbations other than the initial velocity's last bit, and longer runs than 2400 iterations.
- The other three tests of ADR 1141's six, the classification of the 122 and the list for the Linux gate.

## Open questions for the maintainer

None before the runs. The addendum gives, per test, the options (kept with its Windows value and listed for Linux; a
registered tolerance; a converged or lower-angle case in its place) with a recommendation, as question 3 of ADR 1141
asks.

## Amendment 1 (2026-12-16): a second wall-law site in the patch I, and the form of the printed lines

Written before any code of this work and before any run. No limit, threshold, arm, run or rule above is changed.

1. **The patch I prints at three places of `update`, not two.** Reading on after the registration
   (`crates/rcfd-turb/src/sa.rs` lines 770 to 786 and `crates/rcfd-turb/src/wall.rs` lines 147 to 214): the wall law of
   the SA model is Spalding's, its `y_plus` and `dy_du` call `exp`, and `update` calls it at two places: for the wall
   cells before the source loop (`u_tau` and `dy_du`, wall mode `Auto`) and for the wall faces after the solve
   (`u_tau`). The patch prints, per call j of `update` and in the order of the operations: a line `ua` (the digests
   of the arguments `(uu, y)`, of the results of `u_tau` and of the results of `dy_du`), a line `fw` (as registered:
   `r`, the argument of `powf`, its result) and a line `ub` (the arguments and the results of `u_tau` in the wall loop).
   The reading is the registered one: on `ua` or `ub`, inputs that agree with results that differ name the wall law
   (its `exp`, through the bisection of `u_tau` or through `dy_du`).
2. **The lines.** Values are printed as the 16 hexadecimal digits of their bits; `compare.py` decodes them, and the
   summary lines of each arm give decimals. The three digests are printed for the base arm and the 600-iteration
   records at iterations 1 to 600; the plus and the minus arms print `cl_eff` and `cd_eff` at every iteration (H1
   reads k1 from the base arms of the two platforms and P1 reads `cl_eff`; neither needs the digests of the other
   arms). This keeps the committed logs near one megabyte per platform.
3. **The files of mesh points** are written to the folder `F1191_OUT`, compared by `compare.py` and not committed
   (0.8 MB each for SR); the addendum gives the counts.

## Addendum 1: results (2026-12-16)

Commits: 1b4eeaaee (this registration, alone), c6b959422 (amendment 1, before any code), 28f8c2e68 (the test file, its
mutation patch, the patch I, `compare.py`), 81adcdae1 (the self-check of `compare.py`), and the commit of this addendum
with the logs. Every run below was made once, at 28f8c2e68: on Windows in this worktree (16 processors, rustc 1.99.0);
on Linux as run **49856088988** of the temporary job, on the commit e7d368a0b (28f8c2e68 plus the workflow file alone),
pushed as `gate/f1191-linux-flow-results` and deleted from origin after the artifact was read (ubuntu-24.04, glibc 2.39,
AMD EPYC 9V74, 4 processors, rustc 1.99.0; job and all steps `success`). The logs, the comparison (`compare.txt`) and
the Linux platform are in `docs/investigations/f1191-linux-flow-results/`.

### Checks

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| F1 | `<= 1e-12` | W0 and L1: the test passed on both platforms (the number is not printed by a passing run; under M1 it is 0.908) | yes |
| F2 | exact | W0 and L1: passed on both | yes |
| V1 | `<= 1e-9`; `<= 1e-6` | KG 5.4e-12, KT 6.5e-12 from the records; SR 4.603e-10 (the value of ADR 0824's addendum) | yes |
| V2 | equal | equal at the 600 iterations, KG and KT, on both platforms | yes |
| V3 | equal | iteration 600 of KG with 1 thread, 4 threads and the default 16: the same three digests and the same bits of `cl_eff` | yes |
| V4 | equal | with the patch I, 600 of 600 iterations equal to those without it, KG and KT, on both platforms | yes |
| L0 | `<= 1e-9`; `<= 1e-3` | Linux again gives -7.2348112719, 0.6428643171 and 2.509e-4, the digits of run 49811006578 | yes |
| H1 | measurement | f884: below; SR: the first difference is before step 1, and no growth factor exists by the registered rule (the difference is at its level in step 1) | KG, KT yes; SR in part |
| O1 | measurement | below | yes |
| O2 | measurement, located | both cases: `dy_du` of the wall law (its `exp`) at the first call of `update`; not `powf` | yes (located; the scout's statement does not hold as the first operation) |
| O3 | measurement | the mesh points | yes |
| P1 | measurement | all three records are of one trajectory on Windows, below | yes |
| G1 | measurement | every 2400-iteration arm on both platforms is "not steady"; FT-G's Linux value is "not settled at 2400" | yes |
| D1 | exact | `git diff --stat aa02d0922..HEAD`: new files only, none under `crates/*/src`, no existing test, golden, hash table, roadmap or ledger file | yes |

### c1: where the histories first differ, and the growth

- **KG-a17 (FT-G).** Mesh points (all 37 632 coordinates), volumes, wall distance and initial fields are equal bit for
  bit on the two platforms. They first differ at iteration 1, in the digest of `nut` and `nuTilda` only; `cl_eff` is
  still equal to the last bit at iterations 1 to 5. Then: 8.4e-5 at iteration 10, 0.10 at 50, 2.0 at 100, 6.3 at 150,
  55 at 200, 7.29 at 600 (0.0571 against -7.2348), 5.8 at 2400. Growth factor 1.055 per iteration (198 points).
- **KT-a17 (FT-T).** The same equal start. First difference at iteration 1 in every digest; `cl_eff` differs by 3.3e-7
  there (1.2974261996 against 1.2974258737), 2.3e-4 at 10, 1.7e-3 at 20, 1.2e-2 at 150, 4.2e-2 at 600, 7.9e-2 at 2400.
  Growth factor 1.0075 per iteration by the registered line (378 points); the difference does not grow evenly: it is
  1e-7 times larger than a last bit after one iteration and then wanders between 3e-4 and 8e-2.
- **SR.** The meshes differ before any step: 26 458 of 46 575 point coordinates, the largest by 624 978 units in the last
  place, and with them volumes, wall distance and fields. The largest relative difference of the 19 values is 1.9e-4 in
  step 1, 2.5e-4 in step 2, and between 2.0e-6 and 2.3e-4 in steps 3 to 20, with no trend.

### c2: which operation first differs

- **The function table (O1)**, values that differ between this machine's C run time and glibc 2.39 at 4096 arguments
  (4095 where the argument itself comes from `powf`), each by one unit in the last place unless said: `powf(x, 1/6)` 2,
  `ln` 1, `exp` 19, `sin` 130, `cos` 139, `tanh` 92 (up to 2 units), `cbrt` 1247, `atan2` 4, `hypot` 529; `powi(6)` 0
  and `sqrt` 0. The rotation's own call, `(-17.0).to_radians().sin_cos()`, gives the same bits on both, so the rotated
  mesh of the f884 cases is equal.
- **The instrumented records (O2).** For KG and for KT the first line that differs in a digest is `ua` of the first
  call of `update`: the arguments `(uu, y)` of the 128 wall cells agree, the results of `u_tau` agree, and the results
  of `dy_du` differ. `dy_du` of Spalding's law (`crates/rcfd-turb/src/wall.rs` line 155) is arithmetic and one `exp`.
  **So the first operation that differs is `exp` in the wall law, not `powf` in `fw`.** `powf` differs too, later: at
  the second call of `update` of KG the digest of the arguments of `powf` agrees and the digest of its results does not.
  Both are platform-dependent operations of this path; the wall law's comes first.
- **SR (O3):** the stage is the mesh points; the generator's `sin`, `cos`, `cbrt` and `hypot` all differ in the table,
  and which call comes first is not covered.
- Threads are not the cause (V3), and the patch I changes nothing (V4).

### c3: the records under a last-bit perturbation on Windows (P1)

| Test | Tolerance of the test | Plus arm less base | Minus arm less base | Linux less Windows | Reading |
| --- | --- | --- | --- | --- | --- |
| FT-G, `cl_eff` at 600 | 0.018 | +5.177 (5.2339 against 0.0571) | -103.4 (-103.36) | -7.292 | of one trajectory |
| FT-T, `cl_eff` at 600 | 0.018 | +0.0722 (0.7571 against 0.6849) | -0.0557 (0.6292) | -0.0420 | of one trajectory |
| SR, largest relative difference, 20 steps | 1e-6 | 3.76e-4 | 3.35e-4 | 2.51e-4 | of one trajectory |

Each record moves further on Windows under one unit in the last place of the initial velocity than it moves between
Windows and Linux. On Windows the plus arm already differs after one iteration by 3.0e-5 in `cl_eff` for KG and 5.9e-8
for KT, and after one step by 1.2e-6 for SR (minus arm 7.1e-5): a last bit becomes 1e-8 to 1e-5 within one iteration.
That is not explained here; an inference, not shown: a decision inside the iteration (a linear solver's stop, a
limiter) changes with the last bit.

### c4: FT-G at 600 and beyond (G1)

No arm settles. Windows base, last 600 of 2400 iterations: `cl_eff` between -770 and +472 (mean -1.83), plus arm -513
to +1222; Linux base -255 to +347 (mean 2.34), plus arm -203 to +191. No arm is "diverged" by the rule (no failure,
every value finite, the last below 100), none is steady. **FT-G's -7.23 on Linux is "not settled at 2400":** neither
divergence nor another state, a different sample of a bounded iteration that does not converge and whose lift swings
by hundreds; Windows' 0.0571 is such a sample too. KT-a17 for comparison: every arm stays between 0.05 and 0.97 with a
window mean of 0.508, 0.506 (Windows base, plus) and 0.505, 0.507 (Linux base, plus).

### Mutations

| Mutation | Caught by |
| --- | --- |
| M1 (committed patch): the exponent of `fw` 1/5 | F1: relative difference 0.908 against 1e-12 |
| M2 (scratch): the digest a sum of the bytes | F2, at its first assertion (the digest of `[0.0]` by the definition), not at the exchange of two values as registered |
| M3 (scratch): the plus arm written with the base's bits | F2: no line differs |

### Other checks

- `cargo clippy -p rcfd-api --all-targets -- -D warnings`: clean (exit 0).
- `cargo fmt -p rcfd-api --check`: **could not run**: "The filename or extension is too long (os error 206)" in this
  worktree's path. In its place `rustfmt --check --edition 2021` of the one new file: clean.
- `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1196` and
  `python scripts/process_report.py --check`: run after this text is committed; their results are in the report.
- Not run: a full gate, `baseline_hashes`, the existing f884 and f885 tests (as registered).

### Deviations

1. The registration speaks of the 21 values SR compares; the existing test compares 19 (the file has 21 columns with
   the step and the time). The new file compares the 19.
2. `compare.py` first named the test's `STAGE` line as the first differing line of O2, because that line also prints
   the processors of the machine (16 against 4). The script now leaves that number out of the reading; the digests of
   the line agree. The reading itself is the registered one.
3. The committed `windows.log` and `linux.log` are without the 45 056 value lines of the function table (2.4 MB each;
   the digests per function and the counts in `compare.txt` are kept), and machine paths are cut from the Windows logs.
   Run on the committed logs, `compare.py` therefore prints an empty function table.
4. M2 was caught by another assertion of F2 than the one named.
5. F1's number is not in the logs of W0 and L1, which do not print a passing test's output.
6. The self-check of `compare.py` was corrected after the first use of the script (81adcdae1): its series was too
   short for the script's own growth rule. No number of a run was involved.

### Per test: options for the maintainer, with a recommendation (question 3 of ADR 1141)

Nothing is edited by this work. For the list of the second part: all three tests belong on the list of tests the
Linux gate does not run for as long as they stand as they are; none of the three should get a Linux value under
ADR 0137, since a second value of one trajectory checks nothing more.

1. **FT-G.** (a) kept with its Windows value and listed for Linux: it stays a test that fails on any change of
   rounding anywhere on its path, on Windows too; (b) a registered tolerance: none is sensible, the arms differ by 5,
   7 and 103 where the tolerance is 0.018; (c) replaced. **Recommended: (c)**, by what the four arms have in common:
   the run completes 600 iterations with finite values and is not steady by D5; or by a case that converges.
2. **FT-T.** (a) as above; (b) a tolerance on the value at 600 would have to be about 0.15, which no longer tells KT
   from a change (ADR 0770's M1 moved it by 0.368, which it would still catch); (c) the mean of `cl_eff` over the last
   600 of 2400 iterations, which the four arms give as 0.505 to 0.508, with a registered tolerance, at four times the
   run time (about 50 s). **Recommended: (c) in that form**, or (b) with 0.15 if the run time matters more.
3. **SR.** (a) as above; (b) a registered tolerance: the three differences measured are 2.5e-4 to 3.8e-4, so a
   tolerance near 5e-3, set from more arms than three and checked against ADR 0824's mutations, would hold on both
   platforms; (c) a case whose mesh does not come from the generator. **Recommended: (b).**

### Size and decision

Size (agent), actual: partial; 0; 2; 3; 330000

**Partial**, by the registered rule: it asks for no amendment, and amendment 1 exists (written before any code); H1
gives no growth factor for SR; `cargo fmt -p` could not run. Everything else registered is met: F1, F2, V1 to V4, L0,
D1, the measurements of c1 to c4 for the three tests, O2 with a function named for both f884 cases, and M1 to M3
caught.

## Open questions for the maintainer (after the runs)

1. FT-G: (a) kept and listed for Linux, (b) a tolerance, (c) replaced by "completes, finite, not steady" or by a
   converging case. Recommendation: (c).
2. FT-T: (a), (b) a tolerance of about 0.15 at iteration 600, (c) the window mean of a 2400-iteration run with a
   registered tolerance. Recommendation: (c).
3. SR: (a), (b) a registered tolerance near 5e-3 from more arms, (c) another mesh. Recommendation: (b).

Each changes an existing test, so none is taken here (rule 6).

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1142, 2026-12-16, partial: for FT-G, FT-T (naca0012_17_degrees_steady_f884) and SR (f885_kept_gradient_lag) the Linux run 49856088988 and Windows runs of the same commit show that the f884 histories first differ at iteration 1 through exp in the wall law's dy_du (powf in fw differs from the second call), that SR's mesh already differs in 26458 of 46575 coordinates, and that each record moves further on Windows under one last bit of the initial velocity (5.2 and 103 in cl_eff, 0.072 and 0.056, 3.8e-4) than between the platforms (7.29, 0.042, 2.5e-4); no arm of KG-a17 or KT-a17 is steady at 2400 iterations.

> Gap: Missing after ADR 1142: the classification of all failures of a dispatched Linux gate and the other three physically different tests (ADR 1143); the maintainer's word on FT-G, FT-T and SR (ADR 1142, three questions: replace, window mean, tolerance), which are records of one trajectory on Windows too; the approved list of tests the Linux gate does not run and a dispatched Linux gate that fails nothing outside it.

> Follow-up: FT-G, FT-T and SR assert what a last-bit perturbation leaves unchanged. Deps: F-1191. Acceptance: Every limit not stated here is registered in the ADR before the run. By the maintainer's answers to the three questions of ADR 1142, the tests f884_ft_g_fast_run_keeps_its_lift, f884_ft_t_fast_run_keeps_its_lift and f885_kg_short_run_on_the_check_h_path are replaced or given registered tolerances so that each passes on Windows for the base and for the plus and minus arms of ADR 1142 and passes in a dispatched Linux run, and each still fails under the committed mutation of its file.

The same entries are `docs/roadmap/proposals/1142-F-1191.json`.

## Sources read (2026-12-16)

The digest's definition, which the registration gave from memory, was read after the runs in RFC 9923, "The FNV
Non-Cryptographic Hash Algorithm" (Noll, Vo, Eastlake, Hansen), <https://www.rfc-editor.org/rfc/rfc9923.txt>: section 2
gives FNV-1a as "hash = offset_basis; for each octet_of_data to be hashed: hash = hash XOR octet_of_data; hash = hash *
FNV_Prime mod 2**HashSize"; its tables give the 64-bit FNV_Prime as 2^40 + 2^8 + 0xB3 (0x00000100000001B3 in its C
code) and the 64-bit offset_basis as 0xCBF29CE484222325. These are the function and the constants of the test file and
of the patch I; nothing is changed.
