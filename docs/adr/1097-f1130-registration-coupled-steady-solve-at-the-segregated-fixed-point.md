# ADR 1097: F-1130 registration: the coupled steady solve at the fixed point of the segregated default, opt-in

Status: **REGISTERED 2026-12-16, written before any code of F-1130 and before any run of its checks.** Before this text
nothing of the work was written, compiled or run: the files under "What was read" were read, one paper was fetched and
read, and nothing else was done. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1130-coupled-steady-amg.md` and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f1130-coupled-steady-amg`, at the brief's commit 2b3dff120.
Scratch folder `E:/projects/cfd/w49i-work/f1130-coupled-steady-amg-scratch`, target directory in that folder.

## The item

F-1130, "Coupled pressure-velocity steady solver with AMG, opt-in", todo, a follow-up of F-1128
([ADR 0943](0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md)). Its acceptance, read from
`docs/roadmap.json` with a script: "Every limit not stated here is registered in the ADR before the run. C2 and C4 of ADR
0943 run to 1e-8 with a 1-thread CPU time at most 0.2 of the SIMPLE default's, fields within 1e-6 of the default's
converged fields; the default stays bit-identical."

C2 is `bench/speed/c2_cavity128_simple.toml` (lid-driven cavity, Re 100, 128 x 128, `algorithm = "simple"`, linear
upwind); C4 is `example-projects/wind-tunnel/cases/step-re400.toml` (backward-facing step, Re 400, 200 x 40,
`algorithm = "simplec"`, linear upwind, a fixed-pressure outlet). Neither sets `alpha_u` or `alpha_p`, so both run with
the schema defaults `alpha_u = 0.9`, `alpha_p = 1.0`.

## What was read

In full: AGENTS.md; the rules (version 6); the brief; ADR 0943 with its addendum; `crates/rcfd-fv/src/coupled.rs`;
`crates/rcfd-fv/src/simple.rs` lines 1 to 1530 and `simplec_flux_correction`; `crates/rcfd-fv/src/pressure.rs` lines 1
to 520 and 625 to 800 (`pressure_bc`, `boundary_values_pbc`, `face_interpolate`, `solve_pressure_inner`,
`corrected_flux_impl`, `boundary_hby_a`). In part: `convection.rs` (`lag_boundary_inflow`, `face_flux`), `gradient.rs`
(`green_gauss`), `fvmatrix.rs` (`relax`, `solve`), `crates/rcfd-linalg/src/matrix.rs` (`LduMatrix::relax`),
`solvers.rs` (`gmres`), the list of public functions of `amg.rs`; `crates/rcfd-api/src/sim.rs` lines 1960 to 2250 (how
the engine is chosen), 2424 to 2450 and 3990 to 4090 (the steady and coupled branches of `step`), 3315 to 3336
(`set_steady_amg_pressure`); `case.rs` lines 455 to 500; the schema defaults of `solver.alpha_u`, `alpha_p`,
`non_orthogonal_correctors`, `max_iterations`, `tolerance_u`; `crates/rcfd-api/examples/speed_bench.rs` and
`scripts/speed_bench.py`; the test set-ups of `crates/rcfd-fv/tests/coupled.rs` and `coupled_open.rs`; the head of ADR
0029; `docs/process/tolerances.md`; `scripts/process_report.py` lines 400 to 440 and 526 to 570; the cases C1, C2, C4.

The source (rule 4), fetched and read in this conversation, sections 1 to 4 with tables I and II: C. M. Klaij and C.
Vuik, "SIMPLE-type preconditioners for cell-centered, colocated finite volume discretization of incompressible
Reynolds-averaged Navier-Stokes equations", Int. J. Numer. Meth. Fluids 71 (2013) 830-849, DOI 10.1002/fld.3686, read
from the second author's copy at `https://diamhomes.ewi.tudelft.nl/~kvuik/papers/Kla12V.pdf`. Cited below as KV with its
equation, section and table numbers. It is a journal paper of a research institute and a university, not a vendor's
document. No other source is used; nothing is cited from memory.

## What `coupled.rs` already does

`CoupledSolver` (F-032, ADR 0029) assembles, per outer iteration, the block system KV (1): the momentum blocks `M_k`
(upwind convection with the lagged face flux, higher-order convection as a deferred correction, as KV section 2.2), the
pressure-gradient blocks `G_k` with linear face pressure (KV (5)), the divergence blocks `D_k` (KV section 2.3) and the
stabilisation block `C` of the pressure-weighted interpolation (KV (7) to (9)): the face flux is

    phi_f = [u + rAU grad p]_f . S_f - (rAU)_f |S|^2/(S.d) (p_N - p_P),   rAU = V / diag(M),

with `[.]_f` the linear interpolation, which is KV (2) with the coefficients KV (9). It solves the system by GMRES,
right-preconditioned with the SIMPLE block preconditioner (KV section 3.3, algorithm 1, with the approximation KV (19)
in the Schur complement KV (18)): ILU(0) of each `M_k` for the velocity solve and one aggregation-AMG V-cycle of
`rcfd_linalg::Amg` on `S = C - sum_k D_k diag(M_k)^-1 G_k` for the pressure solve. `diag(M)` is the diagonal after the
solver's own implicit relaxation `alpha_u` (KV (25)), so the converged solution depends on `alpha_u`, the dependence KV
section 2.5 (last remark) describes. `solver.algorithm = "coupled"` reaches it from a case.

It does not reproduce the fixed point of the segregated default (ADR 0029's addendum records the coupled against
SIMPLEC differences as misses), and with the default `alpha_u = 0.9` its outer iteration is a pseudo-time march (below).

## Design: what is new

**The fixed point of the segregated default, derived from `simple.rs` and `pressure.rs` as read.** Take the steady
engine without body force, sink, pseudo-time, non-orthogonal correctors or any opt-in, and velocity conditions whose
coefficients are the same for every active component (so the component diagonals are equal). At a fixed point
(`u`, `p` unchanged by `iterate`, the predictor equal to `u`):

1. momentum, per component: `M u_k = b_k - V (grad p)_k`, with `M`, `b` from `convection`, `lag_boundary_inflow` and
   `laplacian_opt` (with the least-squares gradient when the scheme needs one), and `grad p` the Green-Gauss gradient
   with the boundary values of `boundary_values_pbc`. The implicit relaxation cancels (KV (25): "upon convergence the
   original equation is solved"), but it leaves its mark on `a_P`: `LduMatrix::relax` sets
   `a_P = max(diag, sum of absolute off-diagonals) / alpha_u`.
2. `HbyA = H / a_P = u + rAU grad p` with `rAU = V / a_P`, by 1.
3. internal faces: `phi_f = [HbyA]_f . S_f + (rAtU - rAU)_f lap_f (p_N - p_P) - (rAtU)_f lap_f (p_N - p_P)`, the middle
   term being `simplec_flux_correction` (zero for SIMPLE, where `rAtU = rAU`). So for both couplings
   `phi_f = [u + rAU grad p]_f . S_f - (rAU)_f lap_f (p_N - p_P)`: the flux of `coupled.rs`, with
   `rAU = alpha_u V / max(diag, sum of absolute off-diagonals)` of the unrelaxed matrix.
4. fixed-velocity boundary faces: `phi = u_b . S` (as `coupled.rs`).
5. open faces (velocity zero-gradient, pressure fixed): `phi = (u_P + rAU_P (grad p)_P) . S - rAtU_P |S|/dn (p_b - p_P)`
   (`corrected_flux_impl` with `gamma_p` the owner's `rAtU`; `simplec_boundary_compensation` is off by default). For
   SIMPLEC `rAtU = V / max(a_P - h1, 1e-3 a_P)`, `h1` the component mean of the sums of absolute off-diagonals; for
   SIMPLE `rAtU = rAU`. `coupled.rs` has `rAU_P` here.
6. continuity: `sum_f phi_f = 0` in every cell; the pinned reference cell (`diag += diag`) holds `p = p_ref` at a
   fixed point because the other rows sum to its row.

So the segregated fixed point is the solution of the coupled system KV (1) when (i) the momentum blocks are assembled by
the same calls, (ii) the coefficient of the pressure-weighted interpolation is the `rAU` of 3, which carries the
segregated `alpha_u` and not the coupled solver's own relaxation, and (iii) open faces carry `rAtU`. (ii) is the
separation KV section 2.5 makes ("in the pressure-weighted interpolation only, we omit these contributions from
diag(Q)"), applied the other way round: the contribution of the segregated factor is kept in the interpolation,
whatever the coupled solver's own relaxation is, because the target is the default's solution.

**D1, in `crates/rcfd-fv/src/coupled.rs`:** a public field of `CoupledSolver`, `segregated: Option<SegregatedFixedPoint>`
(`alpha_u`, `coupling`), `None` by default; `None` leaves every operation of the solver as it is. With `Some`: the
momentum blocks are assembled as in 1 (`least_squares_partner` without partners, `lag_boundary_inflow`,
`laplacian_opt` with the gradient); `rAU` is that of 3 from the unrelaxed matrix and the segregated `alpha_u`, the
matrix then being relaxed with the coupled solver's own `settings.alpha_u`; open faces carry `rAtU` of 5. Solid cells
and a body force are outside the derivation above; the opt-in of D2 refuses them.

**D2, in `crates/rcfd-api/src/sim.rs`:** `Simulation::set_coupled_segregated_fixed_point(simplec: bool) -> bool`, a
library call like ADR 0943's `set_steady_amg_pressure`: on a case with `solver.algorithm = "coupled"` (an existing
value of an existing key), before the first step, without body force, energy or solid zones, it sets `segregated` with
the case's `alpha_u`, sets the coupled solver's own `alpha_u = 1` and the relative tolerance of the coupled linear solve
to 0.1; otherwise it returns `false` and changes nothing. No case key (a key is a schema golden edit; see the open
question).

**The two parameters, fixed here from a derivation and a published value.**

- Own relaxation `alpha_u = 1`. Implicit relaxation KV (25) with factor `a` adds `(1 - a)/a diag(Q)` to the matrix,
  which is a pseudo-time step `dt = a/(1 - a) V/a_P` per cell. An error mode with eigenvalue `s` of the momentum
  operator is then damped per outer iteration by `b d/(s + b d)`, `b = (1 - a)/a`, `d` the diagonal, even when the
  coupled system is solved exactly. On C2 (h = 1/128, nu = 0.01, unit depth): `d` is about `4 nu + U h = 0.045`
  and the smoothest mode has `s` about `U k h^2 = 1e-4` (k = 2 pi), so with `a = 0.9` the factor is about 0.98 and
  eight decades need of the order of 900 outer iterations, the same bound as the segregated default's. A factor at most
  0.5 needs `b <= s/d`, about 2e-3, so `a >= 0.998`; `a = 1` (no pseudo-time term; `relax` then only enforces
  diagonal dominance, consistently at a fixed point) is taken. The equations are then "solved directly in their
  stationary form" (KV section 2.1) by Picard iteration. The deferred correction of linear upwind over upwind has, by
  the symbols of the two schemes, the amplification `1/(2 + 4/Pe)` at the highest frequency, below 0.5 for every cell
  Peclet number `Pe`, so it does not ask for relaxation.
- Relative tolerance 0.1 of the coupled linear solve per outer iteration: KV section 4.4 ("to solve the linear system
  up to a relative tolerance of 0.1"), with which KV table II reports 51 to 111 nonlinear iterations to machine
  precision for a backward-facing step with the SIMPLE preconditioner, against 475 to 666 for SIMPLE as solver (table
  I). The restart length 40 and the cap of 400 linear iterations stay as they are.

Risks seen beforehand, stated so that a miss can be read against them. (a) KV table I shows SIMPLE as solver with
pressure relaxation 1.0 diverging on all three of their cases; C2's default is SIMPLE with `alpha_p = 1.0`, so the
default may not converge to 1e-8 on C2 at all. Then "the default's converged fields" and its time do not exist for C2,
and rows A2 and A3 are not decided for it. (b) Picard without relaxation at Re 400 on C4 may converge slowly or not at
all. (c) The estimate of A3 on C4 is near the limit.

## Tests and commands

New files: `crates/rcfd-fv/tests/coupled_segregated_f1130.rs` (V1, V2, the committed mutation beside it),
`crates/rcfd-api/tests/coupled_steady_f1130.rs` (V3, V4 and the heavy record A1, A2),
`crates/rcfd-api/examples/f1130_bench.rs` (the timing runs; it speaks the protocol of `speed_bench`, so
`scripts/speed_bench.py` drives it unchanged). A unit test in `coupled.rs` on an 8 x 8 cavity is the development check;
while the code is written it and smoke runs on meshes not registered here are run as often as needed, and they are not
registered runs. Every registered test is run once, on the final code.

The measure `m(a, b)` of two solutions: the largest, over `ux`, `uy` and `p - mean(p)`, of
`max over cells abs(q_a - q_b) / max over cells abs(q_b)` (the measure of ADR 0943's A1).

- **V1** (rcfd-fv level, both solvers built directly): (a) cavity 32 x 32, nu = 0.01, linear upwind, SIMPLE with the
  `SimpleSettings` defaults (`alpha_u = 0.7`, `alpha_p = 0.3`); (b) channel behind a step, `box_2d(48, 8, 6, 1)`, nu =
  0.01, inlet profile `max(0, 24 (y - 0.5)(1 - y))` on `xmin`, zero-gradient velocity and `p = 0` on `xmax`, walls,
  linear upwind, SIMPLEC with its defaults (0.9, 1.0); (c) the cavity 24 x 24 of (a) sheared by `x += 0.3 y`
  (non-orthogonal), SIMPLE defaults. Segregated: iterate until `res_u < 1e-12` and `res_p < 1e-12` or 20000 iterations
  (the parameters of ADR 0943's A1). Coupled with `segregated` set, own `alpha_u = 1`, linear tolerance 0.1: until both
  residuals are below 1e-12 or 300 iterations. The two are compared where they stopped.
- **V2**, negative control of V1: case (a) with `segregated.alpha_u = 0.9` in place of 0.7.
- **V3** (API): C1 (`example-projects/quick-start/cases/cavity-re100.toml`, SIMPLEC, 32 x 32) with
  `tolerance_u = tolerance_p = 1e-8`: the default with `max_iterations = 20000`; the same text with
  `algorithm = "coupled"`, the call of D2 with `simplec = true` and `max_iterations = 500`. The fast test on the code
  path of A1 and A2.
- **V4** (API): the call of D2 returns `false` and changes nothing (a) on C1 as it is (the steady engine): the bits of
  `ux`, `uy`, `p` and the flux after 20 steps equal those of a run without the call; (b) on the coupled C1 with
  `physics.body_force = [0, -1, 0]`; (c) on the coupled C1 after one step.
- **A1, A2** (API, `#[ignore]`d heavy record `c2_c4_to_1e8_heavy_record`, run once): C2 and C4, each with
  `tolerance_u = tolerance_p = 1e-8`: the default with `max_iterations = 20000`, the coupled opt-in (`simplec = false`
  for C2, `true` for C4) with `max_iterations = 500`. Printed: iterations, convergence, residuals, `m`.
- **A3** (timing, waits for the lead's word, brief section 3): the example built beforehand with
  `cargo build -p rcfd-api --release --example f1130_bench` (target directory in the scratch folder); then, when the
  machine is quiet, once and back to back, with `<exe>` the built `f1130_bench.exe` and `<t>` the folder `timing` of the
  scratch folder:

      python scripts/speed_bench.py --exe <exe> --threads 1 --repeat 3 --out <t>/default.json c2 c4
      python scripts/speed_bench.py --exe <exe> --threads 1 --repeat 3 --out <t>/coupled.json --option coupled c2 c4

  The example runs the same set-ups as A1, A2 (`Simulation::run` to convergence or the cap) and prints steps,
  convergence, the digest of ADR 0943 and the times. The statistic is ADR 0943's (the process CPU time, user plus
  kernel, at `RAYON_NUM_THREADS=1`, the median with minimum and maximum), over 3 repeats and not 5 because a run to
  convergence is 10 to 100 times longer than ADR 0943's capped runs. The base is the default path in the same binary:
  the acceptance compares the opt-in with "the SIMPLE default's" time, and A4 shows that the default's code and bits
  are those of 2b3dff120. A row of A2 or A3 whose default run does not reach 1e-8 within its cap is recorded as not
  decided, with what the run did.
- **A4**: `cargo test -p rcfd-api --release --test baseline_hashes` (it holds the cavity hashes of `simple`, `simplec`
  and `coupled`), and `git diff --stat 2b3dff120 HEAD -- crates/rcfd-fv/src/simple.rs crates/rcfd-fv/src/pressure.rs
  crates/rcfd-linalg crates/rcfd-api/tests/baseline_hashes.rs docs/roadmap.json docs/process/ledger.tsv` empty, and
  `git diff --name-status 2b3dff120 HEAD` showing no existing test or golden file changed.
- **Rule 7**: `--lib` of rcfd-fv and rcfd-api; the named existing test files that exercise `coupled.rs`: rcfd-fv
  `coupled`, `coupled_open`, `coupled_solid`; rcfd-api `coupled`, `coupled_cht`, `w36b_coupled_guard`; `docs_site`;
  fmt and clippy of the two crates; `python scripts/roadmap_proposals.py check --start 1184`;
  `python scripts/process_report.py --check`.

## Checks (rule 14)

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | acceptance, "C2 and C4 run to 1e-8": the coupled opt-in reports `converged` (`res_u` and `res_p` below 1e-8) on C2 and on C4 within 500 outer iterations | converged, both | acceptance of F-1130 (1e-8); the cap from KV table II (at most 371 nonlinear iterations in the column of the SIMPLE preconditioner at velocity relaxation 1.0) | 40 iterations | 12 | code verification |
| A2 | acceptance, "fields within 1e-6 of the default's converged fields": `m(coupled, default)` on C2 and on C4, both run to 1e-8 | `<= 1e-6`, each | acceptance of F-1130 | 3e-7 | 3 | code verification |
| A3 | acceptance, "a 1-thread CPU time at most 0.2 of the SIMPLE default's": median CPU time of the coupled opt-in over the default's, C2 and C4, all six runs of a case converged | `<= 0.2`, each | acceptance of F-1130 | C2 0.06, C4 0.15 | 3.3, 1.3 | unchanged default output |
| A4 | acceptance, "the default stays bit-identical": `baseline_hashes` passes; the diffs of A4 above are empty | pass, exact | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| V1 | the coupled solve with `segregated` set has the fixed point of the segregated solver: `m(coupled, segregated)` in the cases (a), (b), (c) | `<= 1e-8`, each | tolerance table, "Same discrete problem by two routes" | 1e-10 | 100 | code verification |
| V2 | negative control of V1: `m` in case (a) with the wrong factor 0.9 | `>= 1e-5` | V1's row, the other way round (a measure that cannot see a wrong coefficient is not a check) | 1e-3 | 100 | code verification |
| V3 | the opt-in through the API on C1: both runs converged to 1e-8, and `m(coupled, default)` | converged, both; `<= 1e-6` | acceptance of F-1130 (its two numbers, on the 32 x 32 case) | 20 iterations; 1e-7 | 10 | code verification |
| V4 | the opt-in refuses and changes nothing: (a) equal bits, (b) `false`, (c) `false` | 0 differing bits; `false`; `false` | rule 3; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| R7 | the runs of rule 7 listed above | pass; only a generated file that is not current may fail in `process_report.py --check` | rule 7 | pass | 1 | unchanged default output |

No row is of kind validation: the acceptance claims agreement with the default path, not with a measured case.

## Negative controls and planned mutations (rule 16)

V2 above. Mutations, each applied by exact text replacement (the old text checked to occur once) to a `git archive`
copy of the head in the scratch folder and run once against the test that must catch it; MU0, the copy without a
mutation, runs first and must pass. A mutant that does not compile is not a run and is reported.

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed) | with `segregated` set, `rAU` is taken from the diagonal relaxed by the coupled solver's own `alpha_u` instead of the segregated one | V1 |
| MU2 | with `segregated` set and SIMPLEC, open faces carry `rAU` instead of `rAtU` | V1, case (b) |
| MU3 | with `segregated` set, the momentum Laplacian is assembled without the gradient (no non-orthogonal correction) | V1, case (c) |
| MU4 | the call of D2 no longer refuses a case with a body force | V4 (b) |

MU1 is committed as `crates/rcfd-fv/tests/coupled_segregated_f1130.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fv --target-dir target/mutation --test coupled_segregated_f1130`.

## Size

Size (agent): partial; 0; 2; 1; 330000

(Expected partial, because of the risks (a) to (c) above; the lead's size says done. No further registration expected.
Heavy runs: the record A1, A2 and the timing session A3. One question for the maintainer. Bytes read: about 330000.)

## Decision rule

- **done** for F-1130: every row A1 to A4, V1 to V4 and R7 met in its registered run with no amendment, the defaults
  bit-identical, and MU1 to MU4 each caught by its registered check.
- **partial**: A4 met, and any other row missed, not decided or not run, or met only after an amendment, or a mutation
  not caught. A miss is recorded with its number and its diagnosed cause and is held as rule 2 says; nothing is tuned.
- **todo**: A4 missed. A commit that changes a default bit is reverted before the report.

## What is not covered

- Body force, energy, turbulence, solid zones, periodic patches, non-orthogonal correctors and every opt-in of the
  steady engine: the call of D2 refuses them or the coupled case path does; the derivation above does not cover them.
- Velocity conditions whose coefficients differ between components (a symmetry plane): the derivation assumes equal
  component diagonals; none of C1, C2, C4 has one, and the call of D2 does not detect one.
- A converged state with inflow through a zero-gradient face (`lag_boundary_inflow` active at the fixed point): the
  call is made as the segregated solver makes it, and no registered case has such inflow.
- Reuse of the AMG hierarchy or of the Schur product across outer iterations, and any other speed work on the coupled
  iteration: not built; A3 measures the solver as D1 and D2 leave it.
- A case key for the opt-in (schema golden, rule 3): the open question below.
- 16-thread times: the acceptance names the 1-thread CPU time only.

## Open questions for the maintainer

1. A case key for the opt-in (for example `solver.coupled_fixed_point = "simple" | "simplec"`, an additive edit of the
   schema golden). Options: (a) no key, the library call only, as ADR 0943's O1 was left; (b) the key, off by default.
   Recommendation: (a) until the results below are in, then (b) only if A1 to A3 are met.

## Amendment 1 (2026-12-16): the timing session without the default runs of C2

Written and committed before any timing run, after the registered runs of V1 to V4, A1, A2, A4 and R7 (their results
go in addendum 1; none is run again). The one run of the heavy record gave, for C2's default (SIMPLE with the schema
defaults `alpha_u = 0.9`, `alpha_p = 1.0`): 20000 steps, not converged, `res_u` and `res_p` NaN, 8578 s of wall time.
The default diverges on C2, the risk (a) of the registration. So rows A2 and A3 are not decided for C2 by the
registered rule, and that is their recorded outcome; nothing below changes it and no limit changes.

The registered timing commands would run that diverging default three more times, about seven hours of the shared
machine for a time that is not "the default's time to 1e-8". The set-up of the session is corrected, from that run
alone: the default is timed on C4 only; the coupled runs are as registered.

    python scripts/speed_bench.py --exe <exe> --threads 1 --repeat 3 --out <t>/default.json c4
    python scripts/speed_bench.py --exe <exe> --threads 1 --repeat 3 --out <t>/coupled.json --option coupled c2 c4

A3 is then decided for C4 only (limit `<= 0.2`, unchanged); the coupled time of C2 is recorded without a ratio. By the
decision rule an amended row cannot make the item done.

## Addendum 1: results (2026-12-16)

Model: Claude Fable 5.2 (`claude-fable-5-2`). Rules: `docs/process/agent-rules.md`, version 6. All runs in the release
profile, target directory in the scratch folder, each registered run made once. The code is 8270864ee and 8737f1ee4
(its formatting); V1 to V4 and the heavy record ran at 8737f1ee4, R7 and A4 at e5ac24f95 (which adds the mutation
patch only), the timing at c495b717e (which adds amendment 1 only).

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | converged to 1e-8, both, within 500 | C2 22 outer iterations (`res_u` 4.6e-9, `res_p` 3.6e-12); C4 118 (8.6e-9, 1.9e-11) | yes |
| A2 | `<= 1e-6`, each | C4 6.71e-7 (default converged in 613 iterations). C2: the default did not converge (20000 steps, residuals NaN, 8578 s wall), so there are no converged default fields | C4 yes; C2 not decided |
| A3 | `<= 0.2`, each | C4 2.141: coupled 22.312 [22.234, 22.703] s over default 10.422 [10.375, 10.672] s (median [min, max] of 3, 1-thread CPU; all six runs converged, one digest per route). C2: coupled 7.000 [6.812, 7.000] s, no default time (amendment 1) | C4 no; C2 not decided |
| A4 | pass, exact | `baseline_hashes` 3 passed, 0 failed, 1 ignored; the registered `git diff --stat` empty; `git diff --name-status 2b3dff120` shows five added files and `coupled.rs`, `sim.rs` modified, no existing test or golden | yes |
| V1 | `<= 1e-8`, each | (a) 4.71e-11, (b) 3.81e-12, (c) 3.17e-11. In (a) and (c) both solvers stopped at their caps (20000 and 300) with residuals between 1e-16 and 6e-11, short of 1e-12, and were compared there, as registered; in (b) both reached 1e-12 (301 and 55 iterations) | yes |
| V2 | `>= 1e-5` | 2.31e-2 | yes |
| V3 | converged, both; `<= 1e-6` | default 173 iterations, coupled 23; 1.14e-7 | yes |
| V4 | 0 bits; `false`; `false` | 0 differing bits; `false`; `false` | yes |
| R7 | pass | `--lib`: rcfd-fv 117 passed, 6 ignored; rcfd-api 161 passed, 5 ignored. rcfd-fv `coupled` 2 passed (1 ignored), `coupled_open` 10 (3 ignored), `coupled_solid` 2. rcfd-api `coupled` 3, `coupled_cht` 12 (1 ignored), `w36b_coupled_guard` 2. `docs_site` 2 passed. `scripts/fmt_check.py rcfd-fv rcfd-api` clean (`cargo fmt -p rcfd-api` fails on Windows with os error 206). Clippy `-D warnings` on both crates clean. The proposal check and `process_report.py --check` are run after this addendum and are in the report | yes, but see the report for the last two |

The heavy record `c2_c4_to_1e8_heavy_record` failed as a whole, on C2's two rows. It stays as it is: ignored, its
limits intact, the numbers above its record (rule 2).

### Mutations

On a `git archive` copy of 8737f1ee4, each run once. MU0: the fv file 4 passed, V4 (b) passed. MU1: caught by V1
(a) 7.5e-3, (b), (c) 5.5e-2 (V2 still passes, as it should). MU2: caught by V1 (b), 7.3e-3. MU3: caught by V1 (c),
5.0e-2. MU4: caught by V4 (b). MU1 is committed as the patch; `git apply --check` passes on it.

### Timing session

Load read before: 48 % (no cargo or rustc process); after: 63 % (3 cargo or rustc processes, started by others during
the two minutes). The minimum and maximum of each triple are within 3 % of its median, so the load did not decide A3.

### Diagnosis of the misses

- **A2, A3 on C2, not decided.** The risk (a) of the registration: C2 is SIMPLE with the schema default
  `alpha_p = 1.0`, and it diverges to NaN (KV table I shows the same for SIMPLE with pressure relaxation 1.0). At which
  step it diverges was not measured. ADR 0943 ran C2 for 100 steps only and did not look at convergence. The coupled
  route converges on C2 in 22 iterations and 7.0 s; there is nothing to compare it with.
- **A3 on C4, missed (2.14 against 0.2).** Two causes, both read from the counts above, not from a profile. (i) The
  default is far cheaper than the registration's arithmetic said: SIMPLEC converges C4 in 613 iterations of 0.017 s
  (C1 in 173), where the pseudo-time bound gave of the order of a thousand or more; that bound was applied to the
  smoothest mode of a cavity and does not describe SIMPLEC on these cases. The estimate 0.15 was wrong by a factor
  of 14. (ii) The coupled route needs 118 Picard iterations on C4 (a contraction of about 0.86 per iteration at Re
  400, against 22 iterations on the cavity at Re 100) at 0.19 s each, 11 times a SIMPLEC iteration: every outer
  iteration assembles the blocks from triplets, forms the Schur product, builds the AMG hierarchy and two ILU
  factors anew. The iteration ratio 613/118 = 5.2 does not pay for a cost ratio of 11. With these counts 0.2 on C4
  needs the two together to improve by a factor of about 11.
- What holds: the coupled route reaches the default's solution (V1 to 5e-11, C4 to 6.7e-7 at 1e-8 residuals, C1 to
  1.1e-7), which the solver of ADR 0029 did not.

### Deviations

- Amendment 1 (the timing session without C2's default).
- A report was sent to the lead before the heavy record had ended, on the lead's request, which the lead then
  withdrew; no run was stopped or repeated because of it.
- The fetch service had no credits; the paper was downloaded with curl and read from the text of the PDF.
- Not run: nothing registered, except the C2 default timing of amendment 1.

### Size

Size (actual): partial; 0; 2; 2; 330000

(One amendment in this file. Heavy runs: the record, 2.4 hours because of the diverging default, and the timing
session, 2 minutes. Two questions.)

### Decision

**partial**, by the registered rule: A4 is met (the defaults are bit-identical) and A1, V1 to V4 and the mutations
hold, but A3 is missed on C4, A2 and A3 are not decided on C2, and the timing was amended.

### Open questions for the maintainer

1. A case key for the opt-in. Options: (a) no key, the library call only; (b) `solver.coupled_fixed_point`, off by
   default (an additive schema golden edit). Recommendation: (a), since A3 is missed.
2. C2 of the acceptance: its default diverges, so "at most 0.2 of the SIMPLE default's" and "within 1e-6 of the
   default's converged fields" cannot be decided on it. Options: (a) the acceptance takes the 128 x 128 cavity with a
   default that converges (the same file with `algorithm = "simplec"`, or `alpha_p` set), as a new bench file; (b) the
   C2 clause is dropped and C4 alone decides; (c) it stays, and the item cannot be done. Recommendation: (a). It
   changes the acceptance, so it is not taken here (rule 6). Whether C2's default should be reported to the user as
   diverging (the steady guard did not end the run in 20000 steps of NaN) is a second matter for the lead.

### For the lead: roadmap entries

Status proposed: partial.

> ADR 1097, 2026-12-16, partial: the coupled engine reaches the segregated default's fixed point through the library call Simulation::set_coupled_segregated_fixed_point (two routes agree to 5e-11; C4 to 6.7e-7 and C1 to 1.1e-7 at 1e-8 residuals; defaults bit-identical; 4 of 4 mutations caught), and converges C2 in 22 and C4 in 118 outer iterations; but on C4 its 1-thread CPU time is 2.14 of the default's against the limit 0.2, and C2's default (SIMPLE, alpha_p 1.0) diverges to NaN, so C2's two clauses are not decided.

> gap: Missing: the time limit and C2. On C4 the coupled route takes 22.3 s against the default's 10.4 s (ratio 2.14, limit 0.2): 118 Picard iterations at 0.19 s each against 613 SIMPLEC iterations at 0.017 s. C2's default diverges to NaN, so its time ratio and field comparison cannot be decided until the acceptance names a converging default (ADR 1097, question 2). No case key; the opt-in is a library call.

> Follow-up (key coupled-iteration-cost): title "Coupled steady solve: cost of an outer iteration and its count"; deps ["F-1130"]; acceptance "Every limit not stated here is registered in the ADR before the run. C4 of ADR 0943 by the coupled route of ADR 1097 to 1e-8 with a 1-thread CPU time at most 0.5 of the 22.3 s of ADR 1097 and fields within 1e-6 of the default's; the default stays bit-identical."

## Sources read (2026-12-16)

Added because `python scripts/process_report.py --check` counts this file among those that cite without having read
(the registration contains those words in a sentence that says the opposite). The one source of this ADR was read
before the registration, in this work: C. M. Klaij and C. Vuik, Int. J. Numer. Meth. Fluids 71 (2013) 830-849, DOI
10.1002/fld.3686, sections 1 to 4 with equations (1) to (25) and tables I and II, from the PDF at
`https://diamhomes.ewi.tudelft.nl/~kvuik/papers/Kla12V.pdf`. Everything else is derived in the registration from the
repository's code.

## Amendment 2 (2026-12-16): a converging default for C2, named by a rule

Written and committed alone, before any code or run it covers. Rules: `docs/process/agent-rules.md`, version 6.

**What changed.** The lead recorded on main (9ccee919b, 2026-12-16) the maintainer's answer to question 2 of addendum
1, "name a converging default for C2". The acceptance of F-1130 there now ends: "For C2 the default compared with is a
converging one, named in the registration before it is run"; the limits 1e-8, 0.2 and 1e-6 are unchanged. Question 1
is taken at (a), no case key, by the lead's message. The benchmark set of ADR 0943 is not changed: its C2 stays as
written (`bench/speed/c2_cavity128_simple.toml`, SIMPLE with the schema's 0.9 and 1.0). Only F-1130's comparison uses
the default named here.

**The rule.** The default is not chosen by trying until one pleases: the candidates and their order are fixed here,
each from the repository, and the first that converges is the one.

| | Candidate (the text of C2's file, changed in memory) | From |
|---|---|---|
| K1 | `algorithm = "simple"`, `solver.alpha_u = 0.7`, `solver.alpha_p = 0.3` | the library's defaults for SIMPLE, `SimpleSettings::new` in `crates/rcfd-fv/src/simple.rs` (`Coupling::Simple => (0.7, 0.3)`); the schema's text for `alpha_p` says "SIMPLE: ~0.3" (`crates/rcfd-api/src/schema.rs`) |
| K2 | `algorithm = "simplec"`, nothing else (the schema's 0.9 and 1.0) | SIMPLEC as C4 and C1 use it; the library's defaults for SIMPLEC are the same pair |

There is no third candidate. Each candidate runs with `tolerance_u = tolerance_p = 1e-8` and
`max_iterations = 20000` (the registered cap of the default), stepped by the test, and stops at the first step whose
`res_u` or `res_p` is not finite, or after which `Simulation::diverged()` is true, or that reports done. Its outcome
is recorded whatever it is: steps, converged or not, the residuals, the reason of the stop. K2 runs only if K1 does
not converge. The first candidate that reports converged within the cap is **D2, the default of C2 for F-1130**. If
neither converges, A2 and A3 stay not decided for C2.

Before the candidates one record without a limit, **K0**: C2 as written, stepped in the same way with the same stops,
to record at which step the steady guard (ADR 0077) trips and at which the residuals stop being finite. It is the
run that addendum 1 reported as going on for 20000 steps; see the note at the end.

**The checks.** New rows; the rows of the registration and their recorded outcomes stay.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1b | the coupled opt-in on D2's case (the same text with `algorithm = "coupled"`, the call with `simplec` true for K2 and false for K1, cap 500) converges to 1e-8 | converged | the acceptance | 22 iterations if K1's fixed point behaves as the one already run | - | solution verification |
| A2b | `m(coupled, D2)`, the measure of the registration | `<= 1e-6` | the acceptance | 1e-7 to 7e-7 (V3, C4) | 1.4 to 10 | solution verification |
| A3b | 1-thread CPU time of the coupled run over D2's, medians of 3 | `<= 0.2` | the acceptance | not estimated: the coupled run took 7.0 s at SIMPLE's 0.9, so the limit needs D2 to take 35 s or more; D2's time is not known before K1 or K2 is run | - | solution verification |

A1b and A2b are one new test, run once: `c2_named_default_heavy_record`, `#[ignore]`d, in the new file
`crates/rcfd-api/tests/coupled_steady_c2_f1130.rs`, which runs K0, then the candidates, then the coupled run and the
measure. The existing test file and its ignored record are not edited. The example `f1130_bench.rs` (a file of this
work) gains two options, `k1` and `k2`, that apply the candidate's change to `c2`; without them it runs as before. No
library code changes, so the mutations of the registration stand and none is added; A4 is not run again (no shared
solver file is touched), `--lib` neither. After the code: `scripts/fmt_check.py rcfd-api`, clippy of rcfd-api, the
new test once.

A3b is a timing and waits for the lead's word (brief, section 3). With `<k>` the option of D2:

    python scripts/speed_bench.py --exe <exe> --threads 1 --repeat 3 --out <t>/c2-default.json --option <k> c2
    python scripts/speed_bench.py --exe <exe> --threads 1 --repeat 3 --out <t>/c2-coupled.json --option coupled --option <k> c2

The statistic and the base are those of the registration. If the coupled set-up of D2 is the one already timed (it is
not: K1 changes `alpha_u`, K2 the coupling), no time of addendum 1 is reused.

**Decision rule.** Unchanged. A row decided under an amendment cannot make the item done by it; whether the changed
acceptance alters that is the lead's to say. C4's miss of A3 stands.

**Note on the 20000 steps of addendum 1.** Addendum 1 says "the steady guard did not end the run in 20000 steps of
NaN". Read since: `Simulation::step` records the guard's trip and by its documentation keeps iterating when stepped
(`steady_divergence` in `crates/rcfd-api/src/sim.rs`); the run is ended by the driver, `runctl::drive`, on the trip or
on residuals that are not finite (`crates/rcfd-api/src/runctl.rs`). The heavy record and the example of this work
call `step` in their own loop and looked at neither. So what ran on was this work's test loop, not a run of the
product; K0 records what the guard did. Whether a product path exists that steps without these checks was not
searched.

## Addendum 2: results of amendment 2 before the timing (2026-12-16)

The one run of `c2_named_default_heavy_record` at 6968011b1 (release, all threads, 300 s). The test failed, on A2b.

| Id | Limit | Measured | Met |
|---|---|---|---|
| K0 (record) | none | C2 as written: the steady guard tripped after step 11 (`res_u` 0.68, `res_p` 0.77, still finite), 0.6 s | - |
| K1 | converges to 1e-8 within 20000 | converged in 6101 steps (`res_u` 9.99e-9, `res_p` 8.92e-9), 283 s wall; no trip | yes: **D2 is K1** |
| K2 | - | not run (K1 converged) | - |
| A1b | converged | 22 outer iterations (`res_u` 4.4e-9, `res_p` 4.2e-12), 15.6 s wall | yes |
| A2b | `<= 1e-6` | 7.36e-6 | **no** |

After the code: `scripts/fmt_check.py rcfd-api` clean; clippy `-D warnings` of rcfd-api clean.

**The miss of A2b** is recorded as a miss; the test stays ignored with its limit and is not run again. Cause, not
measured, a reading of the counts: SIMPLE at 0.7 and 0.3 needs 6101 iterations for eight decades, a contraction of
about 0.997 per iteration, so when its residuals pass 1e-8 its fields can still be some 1e-8 / (1 - 0.997), a few
1e-6, from its own fixed point. The coupled run contracts by about 0.4 per iteration and stops much nearer to it. On
this reading the difference is the default's remaining iteration error and not a difference of the fixed points (V1
(a), the same pair of solvers at 0.7 and 0.3 on 32 x 32, agrees to 5e-11 at residuals of 1e-12). The check that would
decide it, the default run on to 1e-11 and compared again, is not registered and was not made.

**K0 and the 20000 steps.** The guard works: it trips at step 11, before any residual stops being finite. The run of
addendum 1 went on because this work's test loop called `Simulation::step` and did not look at `diverged()`. No defect
of the product was found, so no roadmap item is proposed for one.

A3b waits for the lead's word. D2 is K1, so the commands are those of amendment 2 with `<k>` = `k1`; about 20 minutes.

### For the lead: roadmap entries (replaces those of addendum 1)

Status proposed: partial.

> ADR 1097, 2026-12-16, partial: the coupled engine reaches the segregated default's fixed point through the library call Simulation::set_coupled_segregated_fixed_point (two routes agree to 5e-11 at 1e-12 residuals; C4 to 6.7e-7 and C1 to 1.1e-7 at 1e-8; defaults bit-identical; 4 of 4 mutations caught) and converges C2 in 22 and C4 in 118 outer iterations; missed: on C4 its 1-thread CPU time is 2.14 of the default's (limit 0.2), and on C2 against the named converging default (SIMPLE at 0.7 and 0.3, 6101 iterations) the fields differ by 7.4e-6 (limit 1e-6).

> gap: Missing: on C4 the coupled route takes 22.3 s against the default's 10.4 s (ratio 2.14, limit 0.2): 118 Picard iterations at 0.19 s against 613 SIMPLEC iterations at 0.017 s. On C2 the fields are 7.4e-6 from the named default's at 1e-8 residuals (limit 1e-6); the likely cause, the default's own remaining iteration error after 6101 slow iterations, is not measured. C2's time ratio is not yet measured. No case key; the opt-in is a library call.

> Follow-up (key coupled-iteration-cost): title "Coupled steady solve: cost of an outer iteration and its count"; deps ["F-1130"]; acceptance "Every limit not stated here is registered in the ADR before the run. C4 of ADR 0943 by the coupled route of ADR 1097 to 1e-8 with a 1-thread CPU time at most 0.5 of the 22.3 s of ADR 1097 and fields within 1e-6 of the default's; the default stays bit-identical."

No item is proposed for the 20000 steps: see K0 above.

## Addendum 3: the timing of C2 against its named default, and the decision (2026-12-16)

The two commands of amendment 2 with `<k>` = `k1`, at f94de906a, once each, on the lead's word, 15:48 to 16:04.

| Id | Limit | Measured | Met |
|---|---|---|---|
| A3b | `<= 0.2` | 0.0417: coupled 12.250 [11.734, 12.359] s over D2's 293.469 [291.344, 298.859] s (median [min, max] of 3, 1-thread CPU). D2: 6101 steps, converged, digest 7da7ddca8b1a13be in all 3; coupled: 22 steps, converged, digest f6847e5473ec874e in all 3 | yes |

**The load.** The machine was not quiet: 99 % with 16 cargo or rustc processes before the first command, 100 % with 11
between the two, 99 % with 10 after the second. So these are times under full load, not clean measurements. How far
that can move the ratio: the coupled run of addendum 1 (the same mesh and 22 iterations, at SIMPLE's 0.9, load 48 to
63 %) took 7.000 s where this one took 12.250 s, a factor of 1.75 that is the only measure here of what the load
does to a CPU time. If the load had inflated D2's time by that factor and the coupled time not at all, the ratio would
be 12.250 / (293.469 / 1.75) = 0.073; the limit is crossed only if the load moved the two times apart by a factor of
4.8. The spread inside each triple is 2.6 % and 5.1 %. The row is met with that reservation; it was not run again.

### All rows after amendment 2

| Row | C2 | C4 |
|---|---|---|
| A1 converged to 1e-8 | yes (22 iterations, as written and on D2's case) | yes (118) |
| A2 fields `<= 1e-6` | **no**: 7.36e-6 against D2 (A2b) | yes: 6.71e-7 |
| A3 time ratio `<= 0.2` | yes: 0.0417 against D2 (A3b), under full load | **no**: 2.141 |
| A4 defaults bit-identical | yes | yes |

V1 to V4, R7 and the four mutations as in addendum 1.

### Deviations since addendum 1

- Amendment 2, on the changed acceptance. The record K0 and the correction about the steady guard are in addendum 2.
- The timing was made at full load, on the lead's word, with the reservation above.
- Not run: K2 (the rule did not reach it); A4, `--lib` and `docs_site` again (no library code and no link changed).

### Size

Size (actual): partial; 0; 4; 3; 345000

(Two amendments in this file. Heavy runs: the record of addendum 1, its timing, the record of amendment 2, its
timing. Three questions: the two of addendum 1 and the one below.)

### Decision

**partial**, by the registered rule: A4 holds, but A3 is missed on C4 and A2 is missed on C2 against the named
default, and two rows were decided under amendments.

### Open questions for the maintainer

3. A2 on C2 misses at 7.36e-6 where the default stopped at residuals of 1e-8 after 6101 slow iterations; the likely
   cause is the default's own remaining iteration error (addendum 2), not measured. Options: (a) one further registered
   run, the default continued to 1e-11 and the coupled fields compared with it, to say whether the two fixed points
   agree to 1e-6, the acceptance unchanged and the miss at 1e-8 standing; (b) the acceptance compares with the
   default's fields at tighter residuals; (c) the miss stands with no further run. Recommendation: (a). Not taken:
   (b) changes the acceptance, and (a) is a new run after a miss, which is the maintainer's to ask for.

### For the lead: roadmap entries (replaces those of addenda 1 and 2)

Status proposed: partial.

> ADR 1097, 2026-12-16, partial: the coupled engine reaches the segregated default's fixed point through the library call Simulation::set_coupled_segregated_fixed_point (two routes agree to 5e-11 at 1e-12 residuals; C4 to 6.7e-7, C1 to 1.1e-7 at 1e-8; defaults bit-identical; 4 of 4 mutations caught). C2 against its named converging default (SIMPLE at 0.7 and 0.3, 6101 iterations): time ratio 0.042 (limit 0.2, measured at full machine load), fields 7.4e-6 (limit 1e-6, missed). C4: fields met, time ratio 2.14 (limit 0.2, missed).

> gap: Missing: C4's time, 22.3 s against the default's 10.4 s (ratio 2.14, limit 0.2). And C2's fields, 7.4e-6 from the named default's at 1e-8 residuals (limit 1e-6). Open for the maintainer (ADR 1097, question 3): (a) one more registered run, the default continued to 1e-11 and compared again; (b) the acceptance compares at tighter residuals; (c) the miss stands. Recommended: (a). No case key; the opt-in is a library call.

> Follow-up (key coupled-iteration-cost): title "Coupled steady solve: cost of an outer iteration and its count"; deps ["F-1130"]; acceptance "Every limit not stated here is registered in the ADR before the run. C4 of ADR 0943 by the coupled route of ADR 1097 to 1e-8 with a 1-thread CPU time at most 0.5 of the 22.3 s of ADR 1097 and fields within 1e-6 of the default's; the default stays bit-identical."

## Amendment 3 (2026-12-16): the default of C2 continued to 1e-11 (question 3, option (a))

Written and committed alone, before the code and the run it covers. Rules: `docs/process/agent-rules.md`, version 6.

**The answer.** The lead's message of 2026-12-16 gives the maintainer's answer to question 3 of addendum 3 in these
words: "yep do the registered run that was recommended", that is option (a). The words are as the lead relayed them;
they are not on the local `main` (c7260ba40) at the time of writing, and the lead writes the dated answer there.

**What stays.** A2b is the miss it was (7.36e-6 against D2 at residuals of 1e-8), its test ignored with its limit. The
acceptance and its limits are unchanged. The decision rule is unchanged.

**The run.** One new test, run once: `c2_default_to_1e11_heavy_record`, `#[ignore]`d, in the new file
`crates/rcfd-api/tests/coupled_steady_c2_tight_f1130.rs`. No library code changes; no existing test is edited.

- The default: D2 (K1: C2's text, `algorithm = "simple"`, `alpha_u = 0.7`, `alpha_p = 0.3`) with
  `tolerance_u = tolerance_p = 1e-11` and `max_iterations = 20000`, stepped by the test, stopped at the first step
  whose `res_u` or `res_p` is not finite, or after which `Simulation::diverged()` is true, or that reports done.
- The coupled run: exactly that of A1b and of the acceptance, D2's case with `algorithm = "coupled"`, the call with
  `simplec = false`, `tolerance_u = tolerance_p = 1e-8`, cap 500. Its own tolerance stays 1e-8 because the acceptance
  runs the opt-in "to 1e-8"; the question is whether those fields are within 1e-6 of the default's converged ones.
- A record without a limit beside it: the coupled run at 1e-11 (cap 500) against the same default, printed, so that a
  result near the limit can be read.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A2c | `m(coupled at 1e-8, D2 at 1e-11)`, the measure of the registration | `<= 1e-6` | the acceptance | about 1e-8: the coupled run stops at `res_u` 4.4e-9 with a contraction near 0.4 per iteration; the default at 1e-11 with 0.997 per iteration is some 3e-9 from its fixed point | about 100 | solution verification |

**What each outcome means**, fixed here:

- A2c met (the default reports converged at 1e-11 and `m <= 1e-6`): the coupled fields at 1e-8 are within 1e-6 of the
  default's fixed point, and A2b's 7.36e-6 was the default's own remaining iteration error at 1e-8. A2b still stands as
  recorded.
- A2c missed (the default converged at 1e-11 and `m > 1e-6`): the miss stands and the two solutions differ by more
  than the limit; the cause read in addendum 2 is wrong.
- Not decided (the default does not report converged at 1e-11 within 20000 steps, or stops on the guard or on a
  residual that is not finite): the miss stands; the steps, the residuals where it stopped and `m` there are recorded.
  A floor of the residuals above 1e-11 is possible: nothing in the repository says this case reaches 1e-11.

**Time.** Not a timing. The default needed 6101 steps for eight decades in 283 s of wall time, so eleven decades are
about 8400 steps, 6.5 minutes at that rate; the machine is at full load now, so 7 to 15 minutes are expected, and up
to 35 if it runs to the cap. The two coupled runs take under a minute. `CARGO_BUILD_JOBS=2`.

After the code: `scripts/fmt_check.py rcfd-api`, clippy of rcfd-api, the new test once. Not run again: A4, `--lib`
(no library code changes).

## Addendum 4: result of amendment 3 (2026-12-16)

The one run of `c2_default_to_1e11_heavy_record` at 07a46fdfb (release, all threads, 512 s). The test failed, on its
first assertion: the default did not report converged at 1e-11.

| Id | Limit | Measured | Met |
|---|---|---|---|
| A2c | `<= 1e-6`, the default converged at 1e-11 | the default (D2) ran to the cap: 20000 steps, not converged, `res_u` 1.09e-12, `res_p` 1.55e-9, no trip, residuals finite, 444 s. The coupled run at 1e-8: 22 iterations, converged, as A1b. `m` where they stopped: 4.28e-9 | **not decided**, by the rule of amendment 3 |
| record, no limit | - | the coupled run at 1e-11: 500 iterations (the cap), not converged, `res_u` 1.22e-10, `res_p` 3.0e-13; `m` against the same default 5.87e-10 | - |

After the code: `scripts/fmt_check.py rcfd-api` clean; clippy `-D warnings` of rcfd-api clean.

**What it means, by what amendment 3 fixed beforehand.** The outcome is the third one: the default did not reach
1e-11, so the row is not decided and the miss of A2b stands. That is the verdict of the A2 clause for C2 by the
registered rule: missed at the acceptance's tolerance (7.36e-6), and not repaired by this run. The rule is not changed
and the run is not made again.

**What the numbers show beside the rule.** The pressure residual of the default fell from 8.9e-9 at step 6101 to
1.55e-9 at step 20000, less than one decade in 13899 steps, where the first eight decades took 6101: it converges
far more slowly there or has reached a floor, which of the two was not measured. The estimate of amendment 3 (8400
steps for eleven decades) was wrong; its last sentence named the risk. With the default 14000 steps further on, the
coupled fields at 1e-8 are 4.28e-9 from it, against 7.36e-6 at step 6101: the difference of A2b shrank by a factor of
1700 as the default went on, and the coupled fields did not move (the same 22 iterations). This is what the reading of
addendum 2 predicts, that A2b measured the default's own remaining iteration error. It is evidence, not a met row:
the default's fields at step 20000 are not shown to be converged to 1e-11.

### Deviations

- The answer of the maintainer is as the lead relayed it (amendment 3).
- Not run: A4, `--lib`, `docs_site` again (no library code and no link changed).

### Size

Size (actual): partial; 0; 5; 3; 350000

(Three amendments in this file; the fifth heavy run is this record.)

### Decision

**partial**, by the registered rule, unchanged from addendum 3: A4 holds; A3 is missed on C4; A2 is missed on C2
against the named default at 1e-8 (A2b) and A2c did not decide otherwise; rows were decided under amendments.

### Open questions for the maintainer

Question 3 is closed by the run: option (a) was carried out and did not decide. One follows from it:

4. The acceptance's "fields within 1e-6 of the default's converged fields" on C2, when the named default at 1e-8 is
   itself 7e-6 from where it is going and does not reach 1e-11 in 20000 steps. Options: (a) the clause stays missed on
   C2 as recorded, and the 4.28e-9 is kept as evidence in this ADR; (b) the acceptance says how converged the
   default must be for the comparison (for example its fields at the cap of 20000 steps), which changes the acceptance;
   (c) a second candidate default (K2, SIMPLEC, not yet run) is named by a new amendment. Recommendation: (a): the
   item is partial on C4's time whatever is done here. Not taken: (b) and (c) change the acceptance or the named
   default after a run.

### For the lead: roadmap entries (replaces those of addenda 1 to 3)

Status proposed: partial.

> ADR 1097, 2026-12-16, partial: the coupled engine reaches the segregated default's fixed point through the library call Simulation::set_coupled_segregated_fixed_point (two routes agree to 5e-11 at 1e-12 residuals; C4 to 6.7e-7, C1 to 1.1e-7 at 1e-8; defaults bit-identical; 4 of 4 mutations caught). C2 against its named converging default (SIMPLE at 0.7 and 0.3): time ratio 0.042 (limit 0.2, at full machine load); fields 7.4e-6 at 1e-8 (limit 1e-6, missed); the default continued toward 1e-11 stopped at 20000 steps with res_p 1.6e-9, so that run did not decide, the fields then 4.3e-9 apart. C4: fields met, time ratio 2.14 (limit 0.2, missed).

> gap: Missing: C4's time, 22.3 s against the default's 10.4 s (ratio 2.14, limit 0.2). And C2's fields: 7.4e-6 from the named default's at 1e-8 residuals (limit 1e-6). Question 3 of ADR 1097 is closed: the default continued toward 1e-11 did not reach it in 20000 steps (res_p 1.6e-9), so the run did not decide and the miss stands; where it stopped the fields were 4.3e-9 apart. Open: question 4 of ADR 1097 (recommended: the miss stands). No case key; the opt-in is a library call.

> Follow-up (key coupled-iteration-cost): title "Coupled steady solve: cost of an outer iteration and its count"; deps ["F-1130"]; acceptance "Every limit not stated here is registered in the ADR before the run. C4 of ADR 0943 by the coupled route of ADR 1097 to 1e-8 with a 1-thread CPU time at most 0.5 of the 22.3 s of ADR 1097 and fields within 1e-6 of the default's; the default stays bit-identical."
