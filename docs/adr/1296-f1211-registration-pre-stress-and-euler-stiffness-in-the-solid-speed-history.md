# ADR 1296: F-1211 registration: the centrifugal pre-stress and the Euler stiffness term in the solid transient's speed history

Status: **REGISTERED 2026-12-22, written before any code of F-1211 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1211-speed-history-prestress.md` ([the brief](briefs/f1211-speed-history-prestress.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1211-speed-history-prestress`, base
bbed762cc (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f1211-speed-history-prestress-scratch`.

Size (agent): done; 0; 0; 0; 60000

## The acceptance (F-1211, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. With an opt-in key of [transient.speed_history] the transient adds the pre-stress K_sigma of F-396 scaled by omega(t)^2 and the skew term rho alpha(t) a x u; at a constant speed the run settles to the static result of F-396's K_eff within a registered limit; a case without the key keeps its bytes.

Clauses: (a1) the opt-in key; (a2) `omega(t)^2 K_sigma`; (a3) `rho alpha(t) a x u`; (a4) the settling at constant speed; (a5)
unchanged bytes. The brief adds: the refactorisation decided by name with its cost, spin softening counted once, the unsupported
combinations, a proof that the solver takes the skew term, and an independent row.

## What was read

`crates/rcfd-fem/src/transient.rs` (`Integrator`, `with_rotation`, `advance_rotating`), `rotating.rs` (`RotatingPart`),
`rotating/whirl.rs` (`coriolis_matrix`), `geometric.rs`, `loads.rs`; `crates/rcfd-api/src/solid_case.rs` (`run_transient`, `build`)
and `solid_case/speed_history.rs`; the tests `solid_speed_history_f1073.rs` and `transient_rotation_f1073.rs`;
[ADR 1121](1121-f1073-registration-solid-transient-speed-history.md) (D1 to D5, registration 2),
[ADR 0403](0403-f396-registration-rotating-part-modes-and-campbell-table.md) (D1),
the entries of F-842 and F-709 (neither touches this path: the nonlinear report, and shell layups). No external source was read;
the terms are derived below. F-1073 is partial for its schema entry only (held: three digests in existing tests).

## Design

**D1. The equation.** In the frame that turns with `omega(t)` about the unit axis `a` through `p`, a point at `x + u` has the
acceleration `u'' + 2 omega a x u' + alpha a x (x - p + u) + omega^2 a x (a x (x - p + u))`. ADR 1121 has the two parts of `x - p`
as loads, the Coriolis term, and `-omega^2 M_perp u` (`spin_softening`). Missing are the part of `alpha` on `u`, on the left

`alpha(t) E u`, `E = int rho N^T [a x] N dV`,

which is the Coriolis matrix per unit speed `C` of F-499 (`coriolis_matrix`): the term `2 omega C v` and the term `alpha C u` have
the same matrix; and the stress stiffening `omega(t)^2 K_sigma,1 u`, with `K_sigma,1` of the static centrifugal stress at 1 rad/s
(`RotatingPart::unit_geometric_stiffness`). With all keys on:

`M a + (C_R + 2 omega C) v + (K + omega^2 (K_sigma,1 - M_perp) + alpha C) u = f(t)`.

**D2. The key.** `prestress = true` in `[transient.speed_history]`, default `false`, adds both terms of the acceptance. It is read
beside the schema by the reader of ADR 1121 D1. Its schema row and registry entry are held with the six others of that table.

**D3. Spin softening is counted once.** It is in the transient already, under its own key `spin_softening`. `prestress` does not
add it. So `prestress` with `spin_softening` settles to F-396's `K_eff = K + omega^2 (K_sigma,1 - M_perp)`, and `prestress` alone to
F-396 with `spin_softening(false)`. Row S2 would show a double count.

**D4. In the integrator.** A new method `Integrator::with_prestress(geometric, euler)` after `with_rotation`, which it requires.
`omega` is taken at the time of the alpha-point, as ADR 1121 D4 does. `alpha` is taken as the method weighs the loads, `(1 -
alpha_f) alpha(t_{n+1}) + alpha_f alpha(t_n)` with ADR 1121 D2's right-continuous slope, so that the Euler load on `x - p` and the
Euler term on `u` have the same `alpha` in each step, also at a kink. The terms enter the first acceleration, the right-hand side,
the effective matrix and `equilibrium_residual`. Without the method the lines of ADR 1121 do the arithmetic they did.

**D5. The solver and the refactorisation.** `alpha C` is skew, so the effective matrix is unsymmetric; the rotating path already
uses the unsymmetric envelope factorisation `EnvelopeLu`, and it takes this term. The matrix is refactored **whenever `omega` or
`alpha` of the step differs in its bits from the last factored step**: every step of a ramp, once at constant speed. No tolerance is
offered: with a frozen `omega^2` the step solves another equation, or needs an iteration to correct it. Row K1 records the cost and
the error of the alternative. A counter `Integrator::rotating_factorisations()` makes the choice testable.

**D6. What the pre-stress is.** That of the centrifugal load alone, linear in `omega^2`, as F-396 has it. The case's other loads and
the Euler load act fully as loads, but their own stress gives no stiffness; that is documented at the key. What the key would
get wrong or cannot take is refused when the case is built, at `transient.speed_history.prestress` with its line:

| Combination | Why |
|---|---|
| shells or beams | the Coriolis matrix of the case path has no shell or beam form; the pair of terms is not checked there |
| `[linear_constraints]`, `[rigid_sets]`, `[supports]` | the transformation path (ADR 0393), as the other two keys |
| `[load_only.<name>]` | its nodal masses are in neither matrix |
| a centrifugal load of the case's own | a second speed whose stress would be left out |
| a body that is not held against rigid motion | the static solve of the pre-stress is singular |
| `[nonlinear]` | the nonlinear path finds the stress stiffening itself, and contact is only there; the file also refuses two analyses |

A value that is not a boolean is refused by the reader. The file has no temperature load for `[transient]`.

**D7. The energy.** The report's `strain` stays `u^T K u/2`: it does not hold the work of `K_sigma`. Documented.

These choices are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation). Files:
`transient.rs`, `speed_history.rs`, one call in `solid_case.rs`, tests, and a section in `docs/solid-case-file.md`.

## The models

**Point** (W): a mass `m = 1` on isotropic springs `k = 100` to the axis, with a tension stiffness `s omega^2`, `s = 1.2`, in all three
directions; `omega = 1 + t`, so `alpha = 1`. In the fixed frame the point obeys `m X'' + (k + s omega(t)^2) X = 0` for each
component: no Coriolis, Euler or centrifugal term. The test solves that by its Taylor series (steps of 0.05, 30 terms), then turns
the result by `theta = t + t^2/2`. The Euler and softening terms of the rotating equation are thus checked by an equation that does
not have them. Start `X = (1, 0, 0.5) 1e-3`, `X' = (0, 6, 2) 1e-3`; error over 1e-3 at `t = 4`; average acceleration. Not a zero-load or a
symmetric state: all three components move, and at `t = 4` none of the terms is zero.
**Rod** (S): that of ADR 1121 (Hex8, 20 x 1 x 1, from 0.5 to 1.5 m, steel, clamped at the hub), axis z, 0 to 300 rad/s in 1 s and then
constant to 2 s, step 0.01, `rho_inf = 0`, a tip traction of `(0, 1, 1)` MPa. The centrifugal load alone would leave the bending
unloaded by symmetry, and the bending is where `K_sigma` acts; hence the traction.
**Twin** (T): the rod with 4 elements, an axis `(1, 2, 2)` through `(0.1, -0.2, 0.05)`, `rho_inf = 0.5`, step 0.005, 40 steps, speeds 0,
300 and 50 rad/s at 0, 0.0975 and 0.2 s (a kink inside a step), all three keys on, the same traction. The test integrates it on
its own: dense matrices, Gauss elimination with pivoting, the generalised-alpha formulas written again, `E` from the consistent
mass and `[a x]`, `alpha` from the table.

## Checks

Tests: `crates/rcfd-fem/tests/transient_prestress_f1211.rs` (W, A, F), `crates/rcfd-api/tests/solid_speed_history_prestress_f1211.rs`
(S, T, E, K) and `crates/rcfd-api/tests/solid_speed_history_default_bits_f1211.rs` (B1; it must compile on the base commit).

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1, a2, a4 | Rod, all keys: last displacement against the static solve of `RotatingPart::operator(300)` under the same loads, largest difference over largest displacement | `<= 1e-8` | tolerances: same discrete problem, two routes | 1e-11 | 1e3 | code verification |
| S2 | a4, D3 | the same with `prestress` alone, against `K_eff` with `spin_softening(false)` | `<= 1e-8` | as S1 | 1e-11 | 1e3 | code verification |
| W1 | a2, a3 | Point, step 5e-4, against the fixed-frame solution | `<= 1e-3` | tolerances: closed form of the continuum problem | 5.7e-5 | 18 | code verification |
| W2 | a2, a3 | Point: error at 1e-3 over error at 5e-4 (second order: 4) | 3.9 to 4.1 | order of the method, +-2.5 percent | 3.9994 | - | code verification |
| A1 | a2, a3, D4 | Point: at the start and after each of 100 steps, `M a + ... - f` formed in the test from its own matrices, over the largest term | `<= 1e-10` | tolerances: solver residual | 1e-15 | 1e5 | code verification |
| A2 | D5 | the effective matrix of A1 is unsymmetric with the Coriolis matrix left out: largest entry of its skew part from `alpha C` in the test, and A1 again without Coriolis | `> 0`; `<= 1e-10` | D5 | 6e-8; 1e-15 | 1e5 | code verification |
| T1 | a1, a2, a3 | Twin: last displacement and velocity of the case against the test's own integration | `<= 1e-8` each | as S1 | 1e-11 | 1e3 | code verification |
| F1 | D5 | factorisations: a ramp of 50 steps; constant speed, 50 steps; a table with its peak midway between two steps (binary fractions: equal `omega`, opposite `alpha` on both sides) of 8 steps | 50; 1; 8 | D5 | exact | exact | code verification |
| E1 | D6 | refused at the key and its line: a shell section, a support, a linear constraint, a rigid set, a load-only set, a centrifugal load, a rod held only by a node, `[nonlinear]`, `prestress = 1` | 9 of 9 | D6 | 9 | exact | code verification |
| B1 | a5 | digests (time, energies, displacement, velocity as bits; the report without its paths; the `.vtu` text) of the rod with a speed history, without and with the two older keys, recorded from the base commit; the same with `prestress = false` | 2 of 2; equal | acceptance; rule 3 | equal | exact | unchanged default output |
| B2 | a5 | unedited: `solid_speed_history_f1073`, `transient_rotation_f1073`, `solid_rigid_modes_f1080`, `solid_case_nl_transient_f1142`, `si_solid_case`, `si_solid_case_default_bits`, `docs_site`, `case_hashes_w48u`, `build_mesh_solid_f1097`, `baseline_hashes`, the transient tests of `rcfd-fem`, the `--lib` tests of `rcfd-api` and `rcfd-fem` | all pass | rule 3 | pass | exact | unchanged default output |
| N1 | a2, a4 | negative control of S1: the rod without `prestress`, the same difference | `>= 1e-2` | S1 times 1e6 | 0.3 | 30 | code verification (negative control) |
| N2 | a2, a3 | negative controls of W1: without `K_sigma`; without the Euler term; with its sign reversed | `>= 0.05` each | W1 times 50 | 1.08; 0.16; 0.34 | 3 | code verification (negative control) |
| N3 | a3 | negative control of T1: the test's own integration without the Euler term | `>= 1e-6` | T1 times 100 | 1e-3 | 1e3 | code verification (negative control) |
| K1 | D5 | cost, one run of an `#[ignore]`d test: rod 40 x 4 x 4 (3000 unknowns), all keys, ramp to 300 rad/s in 100 steps: wall time and factorisations with the rule of D5; the same with `omega^2` frozen until it has changed by 1 percent of its maximum (a staircase speed in the integrator, the loads exact), and the difference of the last displacements | recorded, no limit | the brief asks for the record | 100 factorisations; about 60 | - | record |

No row is a validation: the acceptance claims no agreement with a measured case. Margins are limit over estimate; the estimates of W
come from a script of the scratch folder (`arith.py`, the scalar recurrences of the point, no rcfd code). Those of S and T: rounding
of a solve with condition 1e5, and for the decay ADR 1121's `0.392^100`. N1: a rotating cantilever's bending stiffness grows by
about `1.5 omega^2/omega_1^2 = 0.5` with `omega_1 = 512` rad/s. N3: `alpha/omega_1^2 = 3000/512^2 = 0.012`, times a direction
factor.

**Mutations** (rule 16), each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the Euler term has the other sign in the forces and in the effective matrix | W1 (committed as `transient_prestress_f1211.mutation.patch`) |
| MU2 | `K_sigma` is scaled by `omega` | W1 |
| MU3 | the kept factor is judged by `omega` alone | F1 |
| MU4 | `prestress` adds the spin softening too | S2 |
| MU5 | the effective matrix leaves out the Euler term | A1 |
| MU6 | the first acceleration leaves out the new terms | A1 |
| MU7 | the case's own centrifugal load is not refused | E1 |
| MU8 | the key is on by default | B1 |
| MU9 | the case passes the matrix `E` about the wrong axis (z always) | T1 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. The digests of B1 come first, from the base commit in the
copy that later holds the mutations. Then `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` are built, each test runs once, then K1 and the
mutations; `rustfmt --check` on the tracked `.rs` files of the crates touched; clippy of them with `--all-targets -- -D warnings`;
`git apply --check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py --check`.
Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row with a limit holds in the one run and each mutation is caught by what it names. An amendment that only
corrects a defective set-up is reported beside the result and leaves the decision to the lead. **Partial** if a row is missed or a
mutation survives; a miss is kept as an ignored `*_known_miss` test. **Todo** if the run cannot be made. The held schema row (D2) is no
miss: the acceptance does not ask for it.

## What is not covered

Shells, beams, the transformation path and load-only sets (D6). The stress stiffening of the case's other loads and of the Euler
load. Large rotations of the deformed part: the pre-stress is linear. The nonlinear transient has no speed history. A check for a
speed beyond the loss of stiffness: the run then grows, as the equation does. The file form of the table (F-1074). The keys of the
table in the schema listing, the registry and the Studio inventory (D2).

## Amendment 1 (2026-12-22, after the run): the kind of row K1

"record" is not one of the four kinds of the rules. K1 is no check and has no limit; its kind for the process report:

| Id | Kind |
|---|---|
| K1 | solution verification (a record without a limit) |

## Addendum 1: results (2026-12-22)

One run on 03c1ddb4b, made once. The digests of B1 were recorded from the base commit before it. Every row with a limit is met.

| # | Limit | Measured | Met |
|---|---|---|---|
| S1 | 1e-8 | 3.2e-12 | yes |
| S2 | 1e-8 | 1.3e-12 | yes |
| W1 | 1e-3 | 5.68e-5 | yes |
| W2 | 3.9 to 4.1 | 3.9994 | yes |
| A1 | 1e-10 | 4.3e-16 | yes |
| A2 | above 0; 1e-10 | 6.25e-8; 3.7e-16 | yes |
| T1 | 1e-8 each | displacement 1.9e-12, velocity 8.0e-12 | yes |
| F1 | 50; 1; 8 | 50; 1; 8 | yes |
| E1 | 9 of 9 | 9 of 9 | yes |
| B1 | 2 of 2; equal | 2 of 2; equal with `prestress = false` | yes |
| B2 | pass | all pass, unedited; `--lib` 167 (`rcfd-api`) and 17 (`rcfd-fem`) | yes |
| N1 | at least 1e-2 | 0.53 | yes |
| N2 | at least 0.05 each | 1.08; 0.160; 0.342 | yes |
| N3 | at least 1e-6 | 7.4e-4 | yes |

**K1**, the cost, rod of 40 x 4 x 4 (3075 equations), 100 steps, on a machine that other jobs were using:

| Rule | Factorisations | Time |
|---|---|---|
| every change, all terms (D5) | 100 | 4.35 s |
| every change, without the Euler term | 100 | 3.22 s |
| `omega^2` frozen until it changes by 1 percent of its maximum, without the Euler term | 68 | 2.07 s |

A factorisation with its step costs 0.03 to 0.04 s here. The first two rows do the same number of factorisations, so their difference
is mostly noise of the machine, and the saving of the third (about a third) is no more accurate than that. The last displacements
of the second and third run differ by 1.3e-12. **That is not the error of the frozen rule**: near the end of this ramp each step
exceeds the 1 percent, so the frozen speed is exact there, and `rho_inf = 0` forgets the steps before. The set-up was
unsuitable for the error, which stays unmeasured; the record is not repeated, as it has no limit and D5 does not rest on it. For
this ramp a tolerance of 1 percent saves a third at the most, against an equation that is no longer the case's.

**Mutations: 9 of 9 caught**, each by the row it names: MU1 and MU2 by W1 (and A1), MU3 by F1, MU4 by S2, MU5 by A1, MU6 by A1 (and
W2), MU7 by E1, MU8 by B1, MU9 by T1.

Clippy (`--all-targets -- -D warnings`) of `rcfd-api` and `rcfd-fem`: exit 0. `git apply --check`: 393 of 393 patches. In the run
`rustfmt` did not start (exit 126, argument list too long); started again in parts on the same commit: exit 0. No existing test,
golden or hash was edited.

**Shared solver file changed**: `crates/rcfd-fem/src/transient.rs`. Without `with_prestress` the rotating path does the arithmetic it did (B1,
`solid_speed_history_f1073`, `transient_rotation_f1073`), and without a speed history no changed line runs. The reduction to the free
equations moved from a closure into the method `free_block`.

**Decision by the rule.** Every row with a limit holds in the one run and every mutation is caught: **done**.

Size (actual): done; 0 further registrations; 0 heavy runs; 0 questions; about 75000 bytes.

## Open questions for the maintainer

None new. The schema row and the registry entry of `prestress` are held with the six other keys of the table (ADR 1121 question 1).

## For the lead: roadmap entries

> F-1211: done.

> ADR 1296, 2026-12-22, done: prestress = true in [transient.speed_history] adds omega(t)^2 K_sigma of F-396's centrifugal pre-stress and the Euler term rho alpha(t) a x u to the solid transient. At 300 rad/s the rod of F-1073 with a tip traction settles to the static result of F-396's K_eff within 3.2e-12 (limit 1e-8), without the spin softening within 1.3e-12; a point on springs under omega = 1 + t agrees with its equation in the fixed frame within 5.7e-5 (limit 1e-3), order 2; a case on an oblique axis agrees with an integration written in the test within 8.0e-12 (limit 1e-8). The unsymmetric envelope factorisation takes the skew term and is made again whenever omega or alpha changes. Refused at the key: shells, the transformation path, load-only sets, a centrifugal load of the case's own, a body not held, [nonlinear] (9 of 9). 9 of 9 mutations caught; the bytes of cases without the key unchanged. Held with F-1073: the schema row and the registry entry.
