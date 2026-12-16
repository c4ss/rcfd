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
