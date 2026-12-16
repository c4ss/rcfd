# ADR 1193: F-127 registration: diagnosis of the axisymmetric wedge of ADR 1192 on small meshes

Status: **REGISTERED 2026-12-16, written before any code of this diagnosis and before any run of its checks.** What was
done before this text: reading (below) and the arithmetic in section "What was read". No test code of this registration
is written and no check was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-127 controller. It answers the brief
`docs/adr/briefs/f127-wedge-diagnosis.md` ([the brief](briefs/f127-wedge-diagnosis.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. It is a follow-up of a miss of F-127
(ADR 1192's V1 and V2), registered under F-127 by rule 13. Branch `f127-wedge-diagnosis`, at the brief's commit
b44235136 (`b44235136828ddd8350ce6a57801df85c4f9cc82`), the base B of every comparison below; B is part B's head
462ee4f9f plus the brief. Scratch folder `E:/projects/cfd/w49i-work/f127-wedge-diagnosis-scratch` (S below).

Size (agent): done; 1; 1; 1; 130000

## The item and this diagnosis

F-127, partial. Acceptance (unchanged): "Bubble-column void-fraction profile and a cavitating hydrofoil/venturi
sheet-length trend match literature". This registration adds no acceptance clause: it locates why ADR 1192's thin wedge
missed V1 (uniform flow: 1.128e-2 in velocity and 5.343e-2 in pressure against 1e-6), why V2's set-up was refused
(phase-fraction Courant number 1541 at dt = 0.01 s for a creeping flow) and why a venturi step on 6900 cells took 61 s.
The lead took ADR 1192's open question 1, option (a), on the standing instruction of 2026-11-11 (take the
recommendation); that is the lead's taking of the recommended option, not the maintainer's word.

## What was read

In full, before any other work: `AGENTS.md`, the rules (version 6), [ADR 1190](1190-f127-bubble-column-and-sheet-cavity-scoping-record.md),
[ADR 1192](1192-f127-registration-venturi-sheet-length-trend.md) with its addendum 1, the brief, and ADR 1192's test
`crates/rcfd-fv/tests/cavitation_venturi_sheet_f127.rs`. In part, at B: `crates/rcfd-fv/src/vof.rs` (the alpha
transport, its Courant number and sub-steps, lines 152 to 233; `VofSettings::new`, lines 545 to 585; `VofStepInfo`,
lines 723 to 762; the cavitation pressure loop `CavIter::solve`, lines 871 to 911, and `CAV_MAX_ITERS = 60`, line 783;
`VofSolver::new`, lines 954 to 1007; `step`, lines 1636 to 1925), `crates/rcfd-fv/src/bc.rs` (`FaceCoeffs`, `Symmetry`,
`SlipWall`, lines 10 to 320), `crates/rcfd-fv/src/pressure.rs` (`pressure_bc`, lines 46 to 89; `corrected_flux_impl`,
lines 707 to 762; `boundary_hby_a`, lines 768 to 779), `crates/rcfd-fv/src/geometry.rs` (`active`, `empty`, lines 71 to
85), `crates/rcfd-fv/src/convection.rs` (`face_flux`, lines 313 to 328), `warp` and `box_mesh` in
`crates/rcfd-mesh/src/gen.rs` (lines 224 to 236, 967 to 973), and [the tolerance table](../process/tolerances.md).

What the reading shows, before any run (a mechanism to be checked, not a result):

- `pressure_bc` (pressure.rs lines 49 to 57) treats a boundary face as fixed-flux (`fixed_u`: Neumann pressure, flux
  `u_b . S`) only when the velocity coefficient `a` of the face normal's largest component is below `1e-12`. `Symmetry`
  has `a = 1 - n_k^2` (bc.rs line 250), so only a plane whose normal lies along a coordinate axis passes. On ADR 1192's
  wedge the side planes `zmin`, `zmax` lie at `phi = -+1 deg`: `1 - n_z^2 = sin^2(1 deg) = 3.046e-4`, not fixed-flux.
  Their pressure condition is then the field's default (zero gradient) and their flux is `HbyA_owner . S` (pressure.rs
  line 749 with `co.gradient = 0`; `boundary_hby_a` gives the owner's `HbyA`). A side face's flux is zero only if the
  owner's `HbyA` has no component along the face normal; in a wedge cell a radial `HbyA` component at the cell centre
  (`phi = 0`) has `-u_r sin(1 deg)` along the normal of `zmax`. So mass can cross the side planes. `SlipWall` has the same
  form (`a = kappa (1 - n_k^2)`), so the "planes as slip walls" control of the brief would meet the same classification
  and cannot separate it; it is not used.
- The axis strip `ymin` of the straight pipe is a cylinder face whose four points have the same `y`: its normal is `-e_y`
  exactly, so it is fixed-flux. On the venturi's cone (`R` varying) its normal has an `x` component, so it is not.
- The sliver of the axis cell (C1): straight pipe `R = 0.01 m`, `nr = 8`, `f = 0.01`: radial size 1.2375e-3 m, centroid
  radius 8.96e-4 m, azimuthal width at the centroid 3.13e-5 m; at the inner face the azimuthal width is 2.8e-3 of the
  radial size.
- `VofStepInfo` already exposes, per step, `p_iters` (linear iterations summed over the correctors and, with cavitation,
  over the re-linearisations), `res_p` (initial normalised residual of the first corrector), `continuity` (largest
  `|div phi|` over the largest face area after the last corrector, which is the final residual of the last pressure
  equation in flux units), `alpha_courant` and `n_sub`; `VofSolver::cav_iters` the re-linearisations. Per-corrector
  numbers are not exposed; the measurements below use these, so **no library line is needed** and no library file is
  changed.
- With equal densities and viscosities of the two phases, `rho`, `mu_c` and `rho_phi` do not depend on `alpha` (vof.rs
  lines 1689 to 1703, `r1 - r2 = 0`, `mu[0] - mu[1] = 0`), so the alpha transport cannot change the velocity or the
  pressure: setting `transport.courant_max` to infinity (one sub-step) is a pure cost knob for the single-phase pipe-flow
  runs below.

## Design

### Meshes (all built in the new test file; 20 x 8 x 1 cells, 160 cells, `R = 0.01 m`, `L = 0.1 m`, as ADR 1192's V0 to V2)

Wedge builder: `box_mesh([20, 8, 1], [L, 1, 1])` and `warp` of a box point `(s_x, s, s_z)` to `x = s_x`,
`r = R (f + (1 - f) s)`, `phi = phi0 + s_z theta`, point `(x, r cos phi, r sin phi)`; for ADR 1192's wedge the
angle is written as ADR 1192 writes it, `phi = (s_z - 1/2) theta`. Patches as ADR 1192: `xmin` inlet, `xmax` outlet,
`ymax` outer wall, `ymin` axis strip, `zmin`, `zmax` the side planes.

| name | theta | phi range | f | side planes (`zmin`, `zmax`) | what it isolates |
|---|---|---|---|---|---|
| W | 2 deg | -1 to 1 deg | 0.01 | `Symmetry` | ADR 1192's wedge |
| Qa | 90 deg | 0 to 90 deg | 0.01 | `Symmetry` | side planes along coordinate axes (fixed-flux) |
| Qr | 90 deg | -45 to 45 deg | 0.01 | `Symmetry` | Qa rotated by -45 deg about `x`: the same problem, side normals at 45 deg |
| Q90 | 90 deg | 90 to 180 deg | 0.01 | `Symmetry` | Qa rotated by 90 deg: the same problem, side normals still along axes |
| Sa | 2 deg | -1 to 1 deg | 0.01 | `FixedValue` of the exact velocity | W's slivers with impermeable (fixed-flux) side planes |
| Sb | 2 deg | -1 to 1 deg | 0.1 | `FixedValue` of the exact velocity | as Sa with the axis strip at `f = 0.1` |
| B | planar box `[0, L] x [0, R] x [0, 3.5e-4]` | | | `Symmetry` (axis-aligned) | the host without a wedge |

"Exact velocity" on the side planes: `U e_x` for uniform flow, the Poiseuille profile at the face centre for pipe flow.
It is consistent with the exact solution, so it adds no error where the host keeps that solution.

### Flows

- **Uniform flow (U)**, ADR 1192's V1 set-up unchanged: outer wall `ymax` `Symmetry`, inlet `U = 1 m/s`, `p_out = 0`,
  `rho = 1000`, `mu = 1e-3`, `alpha = 1`, no cavitation, `n_correctors = 3`, every other setting the default, 20 steps of
  1e-3 s from zero velocity. Measured: `E_u = max_c |u - U e_x|_inf / U`, `E_p = max_c |p - p_out| / (rho U^2/2)` (ADR
  1192's V1 measure), per step `p_iters`, `res_p`, `continuity`, and the side leak `L_s = max over zmin, zmax faces of
  |phi_f| / (U |S_f|)` after the last step.
- **Pipe flow (P)**, ADR 1192's V2 set-up at `nr = 8`: no-slip outer wall, `rho = 1000`, `mu = 1`, `U = 0.01 m/s`,
  inlet and initial field the Poiseuille profile, 200 steps of 0.01 s, `transport.courant_max = infinity` (inert, see
  above). Measured: `E(8)` as ADR 1192 (over `0.03 <= x <= 0.07`), per step `alpha_courant` (the Courant number the
  host computes), `p_iters`, `continuity`.
- **Rotation residual**: for a pair (A, A') where A' is A rotated by `beta` about `x`, cell `c` of A' corresponds to cell
  `c` of A (same box index); `D_u = max_c |R(-beta) u'_c - u_c| / U_scale`, `D_p = max_c |p'_c - p_c| / (rho U_scale^2/2)`,
  `U_scale = 1` (U) or `2 U` (P). The test first checks that the cell centres correspond: `max_c |R(-beta) x'_c - x_c|
  <= 1e-12 R`, else the comparison is not made.

### C1: the sliver cells of the axis strip

Sa (side planes impermeable by construction, so C2's mechanism is absent) under U; Sb the same with `f = 0.1`. C1 is
**a cause** of the uniform-flow miss if Sa misses `1e-6` and Sb meets it; **not a cause** if Sa meets it; **undecided**
otherwise. Negative control NC1: Sa with no-slip side planes (`FixedValue` zero): uniform flow is not a solution, so
`E_u > 1e-6` must hold (the measure can fail on this mesh). Pipe flow on Sa: `E(8)` reported.

### C2: `Symmetry` on planes whose normals are not along a coordinate axis

Qa against Qr: one problem in two orientations. C2 is **a cause** if the rotation residual Qr-Qa exceeds `1e-8` (U or P),
Qa meets `1e-6` under U and Qr misses it; **not a cause** if the residual is `<= 1e-8` under U and P and Qr meets
`1e-6`; **undecided** otherwise. Positive control C2e: Q90-Qa, a rotation that keeps the side normals along axes, has a
residual `<= 1e-8` under U and P (a rotation alone does not trip the check). Negative control NC2: Qa with no-slip side
planes, `E_u > 1e-6`. Mechanism K: the count of `zmin`/`zmax` faces with `fixed_u = false` in `pressure_bc` of W, Qa,
Qr (estimate 320, 0, 320: 20 x 8 faces per plane) and of the registered venturi mesh of ADR
1192 (per patch `ymin`, `zmin`, `zmax`), and `L_s` of W, Qa, Qr, Sa: reported.

### C3: the pressure solver on these cells

- C3a: W under U with the pressure solver tightened (`tol_rel = 1e-14`, `tol_abs = 1e-300`, `max_iter = 50000`).
  C3 is **a cause** of the uniform-flow miss if this meets `1e-6`; **not a cause** if it misses and C3b holds.
- C3b: W under U at the defaults: every step `p_iters < 5000`, so no pressure solve of the step reached the default cap
  `max_iter = 5000` (vof.rs line 572: the sum over the three correctors bounds each solve); `res_p` and `continuity` per
  step printed.
- Negative control NC3: B under U with `pressure_solver.max_iter = 1`: `E_u > 1e-6` or `E_p > 1e-6` must hold (an
  unconverged pressure solve is visible to the measure). Baseline B0: B under U at the defaults meets `1e-6`.
- C3c, the cost: ADR 1192's registered venturi (6900 cells, `sigma = 0.40`, its settings unchanged, `amg_pressure =
  true`), **2 steps** of 1e-5 s on 4 threads: per step the wall time, `p_iters`, `cav_iters`, `n_sub`, `alpha_courant`,
  and the mean linear iterations per pressure solve `p_iters / cav_iters`. The cost is **located in pressure solves that
  stop at their cap** if that mean equals 5000 at both steps; otherwise the parts are recorded and the cost is located by
  the largest of: pressure solves (`p_iters`), re-linearisations (`cav_iters`, cap `3 x 60`), sub-steps (`n_sub`, cap
  2000). Expected wall time about 2 x 61 s plus the build.

### H: what explains V2's phase-fraction Courant number of 1541

W under P (V2's set-up, `courant_max = infinity`), 3 steps. After each step `k`, the test computes the Courant number of
`s.phi` by the host's formula (`dt max_c (sum of outflow |phi_f|)/V_c`, vof.rs lines 170 to 191) with its own loop, checks
it against `s.transport.courant(&s.phi, dt)` (relative `<= 1e-12`, tolerance table "Same discrete problem by two
routes"), and at the first step with Courant `> 1` locates the cell `c*` of the largest value, the face `f*` of `c*`'s
largest outflow and its patch, and recomputes the Courant number with the flux of every `zmin`/`zmax` face set to zero.
Registered explanation H1: `f*` lies on `zmin` or `zmax` and the Courant number without the side planes is `<= 1`.
Contrast HN: Qa under P, the Courant number of each of the 3 steps `<= 1` (side planes fixed-flux). If no step of W
exceeds 1, H1 is missed and the 1541 is not explained by these runs.

### Table of checks

| row | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| W0 | W under U with this file's builder: `E_u`, `E_p` against ADR 1192 addendum 1 | equal to 1.128e-2 and 5.343e-2 at 4 significant digits | tolerance table, "Agreement with a published value" (the published digits where the same discrete problem is reproduced) | equal | n.a. | code verification |
| B0 | B under U: `E_u`, `E_p` | each `<= 1e-6` | ADR 1192 V1 (tolerance table, "Agreement with a closed form", exact for the discrete problem) | 1e-10 | 1e4 | code verification |
| C1a | Sa under U: `E_u`, `E_p` | each `<= 1e-6` | as B0 | 1e-10 | 1e4 | code verification |
| C1b | Sb under U: `E_u`, `E_p` | each `<= 1e-6` | as B0 | 1e-10 | 1e4 | code verification |
| NC1 | Sa with no-slip side planes under U: `E_u` | `> 1e-6` | the negation of B0's limit | 1e-2 | 1e4 | code verification |
| C2a | rotation residual Qr-Qa under U: `D_u`, `D_p` | each `<= 1e-8` | tolerance table, "Same discrete problem by two routes" | 1e-2 (missed if C2 is a cause) | 1e-6 | code verification |
| C2b | Qa under U: `E_u`, `E_p` | each `<= 1e-6` | as B0 | 1e-10 | 1e4 | code verification |
| C2c | Qr under U: `E_u`, `E_p` | each `<= 1e-6` | as B0 | 1e-2 (missed if C2 is a cause) | 1e-4 | code verification |
| C2d | rotation residual Qr-Qa under P: `D_u`, `D_p` | each `<= 1e-8` | as C2a | 1e-2 (missed if C2 is a cause) | 1e-6 | code verification |
| C2e | rotation residual Q90-Qa under U and P: `D_u`, `D_p` | each `<= 1e-8` | as C2a | 1e-13 | 1e5 | code verification |
| NC2 | Qa with no-slip side planes under U: `E_u` | `> 1e-6` | the negation of B0's limit | 1e-2 | 1e4 | code verification |
| K | `fixed_u = false` faces of `zmin`/`zmax` (W, Qa, Qr; venturi also `ymin`) and `L_s` | reported | n.a. (measurement) | 320, 0, 320 | n.a. | code verification |
| C3a | W under U, tightened pressure solver: `E_u`, `E_p` | each `<= 1e-6` | as B0 | 1e-2 (missed if C3 is not a cause) | 1e-4 | code verification |
| C3b | W under U at the defaults: `p_iters` of every step | `< 5000` | the cap `pressure_solver.max_iter = 5000` of `VofSettings::new` (vof.rs line 572) | 100 | 50 | code verification |
| NC3 | B under U with `max_iter = 1`: `max(E_u, E_p)` | `> 1e-6` | the negation of B0's limit | 1e-1 | 1e5 | code verification |
| C3c | venturi, 2 steps: wall, `p_iters`, `cav_iters`, `n_sub`, `alpha_courant`; mean iterations per pressure solve | "capped" if the mean is 5000 at both steps | the cap 5000 (as C3b) | unknown | n.a. | code verification |
| H0 | the test's Courant loop against `transport.courant` on every measured step of H | relative `<= 1e-12` | tolerance table, "Same discrete problem by two routes" | 1e-16 | 1e4 | code verification |
| H1 | W under P: `f*` on `zmin`/`zmax`, and the Courant number without the side-plane fluxes | `f*` on a side plane; `<= 1` | the Courant limit of ADR 1192's R0 (ADR 0056 addendum item 4) | met; 0.04 | 25 | code verification |
| HN | Qa under P: the Courant number at each of the 3 steps | `<= 1` | as H1 | 0.04 | 25 | code verification |
| PE | `E(8)` under P for W, Qa, Qr, Sa | reported | n.a. (measurement) | 1e-2 | n.a. | solution verification |
| D1 | the defaults' bits: `git diff --stat B..head` lists only new files (this ADR, the test, its patch, the proposal) | as stated | rule 3 | met | n.a. | unchanged default output |
| D2 | `cargo fmt -p rcfd-fv --check`; `cargo clippy -p rcfd-fv --all-targets -- -D warnings` | clean | rule 7 | clean | n.a. | code verification |
| D3 | `python scripts/roadmap_proposals.py check --start 1209` on the proposal; `python scripts/process_report.py --check` | pass, except a generated file only not current | rules 7 and 9 | pass | n.a. | code verification |

The estimates of C2a, C2c, C2d and C3a are what the mechanism read above predicts; they are not limits.

### Tests (one new file, `crates/rcfd-fv/tests/wedge_diagnosis_f127.rs`)

One test per row group; each asserts its row's limit as registered. A row that misses is kept as an ignored
`*_known_miss` test with the limit intact and the measured number in its ignore reason (rule 2); for C2a, C2c, C2d and
C3a a miss is the expected finding, recorded the same way. C3c (about 2 min of venturi steps) is `#[ignore]`d as a heavy
record (rule 7) and run once; the other rows run on 160 cells and are fast.

### Runs and their order

All local, release, one at a time, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, `CARGO_TARGET_DIR` in S, each registered
run once: the fast rows (W0, B0, C1, C2, K, C3a, C3b, NC3, H), then C3c, then the mutations on copies in S, then D1 to
D3. No venturi validation run (R of ADR 1192) and no probe is run by this registration.

### Remedy

No remedy is planned in a file this work may touch: if the cause is located in `pressure_bc` (pressure.rs) or another
shared solver file, it is outside F-127's files and is proposed as a follow-up item (title, deps, acceptance, number
from F-1209), not built; then ADR 1192's V1 and V2 are not re-run and the probe is not made here. A remedy inside the
test file alone (for example a test-local symmetry condition that is fixed-flux on oblique planes) would not change the
host the case tree uses; it is put to the maintainer as an option, not built.

### Negative controls and mutations (rule 16)

Negative controls: NC1, NC2, NC3, the positive control C2e and the contrast HN (above). Mutations, each on a copy of the
test in S against the test that should catch it:

- **Y1** the back-rotation of the residual with the wrong sign (`R(+beta)` instead of `R(-beta)`): C2e must fail (the
  cell-centre correspondence check).
- **Y2** the patch test of H1 looks for `xmax` instead of `zmin`/`zmax`: H1's test must fail (if H1 holds unmutated).
- **Y3** B's lateral planes no-slip instead of `Symmetry`: B0 must fail.
- **Y4** `E_u` taken from the `x` component only, `|u_x - U|`: NC2 is not expected to catch it (its error is axial);
  recorded as a test of the controls' reach, caught or not.

Committed: Y1, as `crates/rcfd-fv/tests/wedge_diagnosis_f127.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test wedge_diagnosis_f127 c2e_rotation_by_90_degrees_keeps_the_solution`.

## Decision rule

**Done for this diagnosis** if each candidate C1, C2, C3 is decided (a cause or not a cause) by its registered check,
with its negative control behaving as registered (NC1 for C1; NC2 and C2e for C2; NC3 and B0 for C3; for C3 both the
uniform-flow part, C3a with C3b, and the cost part, C3c, give a verdict). **Partial** otherwise, with the rows that
missed their decision or were not run. V2's Courant number is explained if H1 holds with HN. F-127 stays partial whatever
this gives: clause 2 is not measured here.

## What is not covered

The venturi validation runs and the probe of ADR 1192; any library change; a remedy (proposed as a follow-up); the
cavitation model; turbulence; per-corrector pressure numbers (not exposed: the per-step sums and the final continuity are
used instead); the 3-D O-grid alternative.

## Amendment 1 (2026-12-16): corrected set-ups, written after the first run of the fast rows and before any run of the rows below

The fast rows above were run once (commit 1423370be; the numbers go in addendum 1, unchanged). Two defects of set-up
showed, and are corrected here by new rows under new names (rule 2); the rows above, their limits and their results
stand as records:

1. **B0 missed** (`E_u` 7.381e-3, `E_p` 2.279e-2 on the planar box): ADR 1192's V1 set-up, uniform flow from rest after
   20 steps, is not met by the host even where every plane lies along an axis. So it does not measure whether the wedge
   *keeps* uniform flow; the rows that use it (W0, C1a, C1b, C2a to C2c, C3a) cannot decide C1, C2 or C3.
2. **The maxima skip NaN**: `fold(0.0, f64::max)` returns the other operand when one is NaN. The pipe flows on W and
   Qr diverged (largest alpha Courant 3.4e49 and 5.5e44, `p_iters` 15000), so C2d's `0, 0` and PE's `E(8) = 0` for W
   and Qr are void. Also C2e's `D_p` under P is normalised by `rho (2U)^2/2 = 0.2 Pa`, while the pressure in that flow
   is viscous, of order `8 mu U L / R^2 = 80 Pa`: the scale is wrong by a factor 400 for a rounding check.

### Corrected rows

Every maximum below is NaN-aware: a non-finite value makes the measure infinite, so the row misses.

| row | check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|---|
| A0-B | B under U from rest, 2000 steps of 1e-3 s: `E_u`, `E_p` at step 2000 (also printed at 20 and 200) | each `<= 1e-6` | as B0 | unknown | n.a. | code verification |
| A0-W | W under U from rest, 2000 steps: as A0-B | reported | n.a. | unknown | n.a. | code verification |
| A1-B | B under U **started from the exact field** `u = U e_x` in every cell, 20 steps: `E_u`, `E_p` | each `<= 1e-6` | as B0 | 1e-12 | 1e6 | code verification |
| A1-Sa | Sa (2 deg, `f = 0.01`, impermeable sides), as A1-B | each `<= 1e-6` | as B0 | 1e-12 | 1e6 | code verification |
| A1-Sb | Sb (`f = 0.1`), as A1-B | each `<= 1e-6` | as B0 | 1e-12 | 1e6 | code verification |
| A1-Qa | Qa, as A1-B | each `<= 1e-6` | as B0 | 1e-12 | 1e6 | code verification |
| A1-Qr | Qr, as A1-B | each `<= 1e-6` | as B0 | 1e-3 | 1e-3 | code verification |
| A1-W | W, as A1-B | each `<= 1e-6` | as B0 | 1e-3 | 1e-3 | code verification |
| A1-Wt | W as A1-W with the tightened pressure solver of C3a | each `<= 1e-6` | as B0 | 1e-3 | 1e-3 | code verification |
| A2-d | rotation residual Qr-Qa under P, `D_p` normalised by `8 mu U L / R^2` | each `<= 1e-8` | as C2a | infinite (diverged) | n.a. | code verification |
| A2-e | rotation residual Q90-Qa under U and P, `D_p` under P normalised by `8 mu U L / R^2` | each `<= 1e-8` | as C2a | 1e-13 | 1e5 | code verification |
| A2-PE | `E(8)` under P for W, Qa, Qr, Sa, NaN-aware, with the first step at which a value is non-finite | reported | n.a. | | n.a. | solution verification |
| A3 | W and Sa under P, 10 steps: the host's Courant number of the new flux at each step, and the first step at which it passes 1541 | reported | n.a. | | n.a. | code verification |

### How the corrected rows decide (written before their run)

- **C1**: not a cause if A1-Sa is met; a cause if A1-Sa misses and A1-Sb is met; undecided otherwise. Control: NC1 (as
  registered, its run is recorded in addendum 1) and A1-B met.
- **C2**: a cause if A1-Qa is met and A1-Qr misses; not a cause if A1-Qr is met and A2-d is met; undecided otherwise.
  Controls: NC2 (recorded in addendum 1), A2-e met (a rotation that keeps the side normals along axes keeps the solution)
  and A1-B met.
- **C3**, the uniform-flow part: not a cause if A1-W is met (nothing to cause), or if A1-W and A1-Wt both miss with C3b
  met; a cause if A1-W misses and A1-Wt is met. Controls: NC3 (recorded) and A1-B met. The cost part is C3c as
  registered.
- V2's Courant number: H1 as registered (its result is recorded); A3 reports how the number grows.
- The decision rule of this ADR is unchanged in its words: done if each candidate is decided by its registered checks
  (here the corrected rows of this amendment, which replace the rows of defect 1 for the decision) with its controls
  behaving as registered; partial otherwise.

### Mutations, re-aimed

Y1 (back-rotation sign) is aimed at A2-e's test and committed against it:
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test wedge_diagnosis_f127 a2e_rotation_by_90_degrees_keeps_the_solution`.
Y3 (B's lateral planes no-slip) is aimed at A1-B. Y2 stays aimed at H1 and Y4 at NC2 as registered.

## Addendum 1: results (2026-12-16)

Runs, local, release, `CARGO_BUILD_JOBS=2`, `RAYON_NUM_THREADS=4`, the target in S: the registered fast rows at commit
1423370be (one run, 47 s with the build check); C3c at the same commit (one run, 311 s); the rows of amendment 1 at
ffd1c62ca (one run, 40 s). No limit above is changed. Logs: `S/run_fast.log`, `S/run_c3c.log`, `S/run_amend.log`.

### Registered rows

| row | measured | limit | result |
|---|---|---|---|
| W0 | `E_u` 1.1276e-2, `E_p` 5.3432e-2 | 1.128e-2 and 5.343e-2 at 4 digits | met (ADR 1192's V1 reproduced) |
| B0 | `E_u` 7.381e-3, `E_p` 2.279e-2 | each `<= 1e-6` | **missed** (defect 1 of amendment 1) |
| C1a | `E_u` 6.474e-3, `E_p` 1.465e-2 | each `<= 1e-6` | **missed** |
| C1b | `E_u` 6.540e-3, `E_p` 1.464e-2 | each `<= 1e-6` | **missed** |
| NC1 | `E_u` 9.864e-1 | `> 1e-6` | met |
| C2a | `D_u` 5.932e-5, `D_p` 1.520e-4 | each `<= 1e-8` | **missed** |
| C2b | `E_u` 8.163e-3, `E_p` 2.454e-2 | each `<= 1e-6` | **missed** |
| C2c | `E_u` 8.135e-3, `E_p` 2.440e-2 | each `<= 1e-6` | **missed** |
| C2d | `0, 0` from a NaN-blind maximum: the Qr pipe flow diverged | each `<= 1e-8` | **void** (defect 2), kept as an ignored record |
| C2e | U: `D_u` 4.300e-9, `D_p` 1.415e-14; P: `D_u` 1.839e-9, `D_p` 6.785e-6 | each `<= 1e-8` | **missed** (P pressure, scale of defect 2) |
| NC2 | `E_u` 1.107e-1 | `> 1e-6` | met |
| K | not fixed-flux: W 320 of 320, Qa 0 of 320, Qr 320 of 320; venturi `ymin` 171 of 345, `zmin` and `zmax` 6900 of 6900 each; `L_s` (U): W 6.540e-5, Qa 1.9e-21, Qr 1.571e-5, Sa 1.3e-19 | reported | as estimated |
| C3a | `E_u` 1.1276e-2, `E_p` 5.3432e-2 (unchanged by the tighter solver) | each `<= 1e-6` | **missed** |
| C3b | largest `p_iters` of a step 75 | `< 5000` | met |
| NC3 | `E_u` 7.608e-1, `E_p` 6.459 | `> 1e-6` | met |
| C3c | step 1: 0.44 s, `p_iters` 308, `cav_iters` 48 (6.4 per solve), `n_sub` 1; step 2: 310.37 s, `p_iters` 614, `cav_iters` 180 (3.4 per solve), `n_sub` 1 | "capped" if 5000 per solve at both steps | not capped; by the registered rule the cost lies in the part nearest its cap: the re-linearisations, 180 of 180 at step 2 |
| H0 | relative difference 0 at each step | `<= 1e-12` | met |
| H1 | first step with Courant `> 1`: step 2 (1.044); its largest outflow face is internal; without the side planes 1.044 | `f*` on a side plane; `<= 1` | **missed** |
| HN | 4.886e-2, 7.075e-2, 6.359e-2 | each `<= 1` | met |
| PE | `E(8)`: Qa 4.764e-1, Sa 2.832e-3; W and Qr void (NaN, see A2-PE) | reported | as stated |

### Rows of amendment 1

| row | measured | limit | result |
|---|---|---|---|
| A0-B | step 20: 7.381e-3, 2.279e-2; step 200: 6.220e-9, 2.358e-10; step 2000: 7.485e-12, 1.769e-10 | each `<= 1e-6` at 2000 | met |
| A0-W | step 20: 1.128e-2, 5.343e-2; step 200: 8.506e-6, 1.934e-6; step 2000: 2.718e-11, 4.854e-10 | reported | |
| A1-B | 6.66e-16, 0 | each `<= 1e-6` | met |
| A1-Sa | 1.11e-15, 0 | each `<= 1e-6` | met |
| A1-Sb | 1.67e-15, 0 | each `<= 1e-6` | met |
| A1-Qa | 1.33e-15, 0 | each `<= 1e-6` | met |
| A1-Qr | 2.22e-15, 0 | each `<= 1e-6` | met |
| A1-W | 1.11e-15, 0 | each `<= 1e-6` | met |
| A1-Wt | 2.00e-15, 1.82e-14 | each `<= 1e-6` | met |
| A2-d | infinite (Qr non-finite from step 65) | each `<= 1e-8` | **missed** |
| A2-e | U: 4.300e-9, 1.415e-14; P: 1.839e-9, 1.696e-8 | each `<= 1e-8` | **missed** (P pressure) |
| A2-PE | W non-finite from step 14; Qr non-finite from step 65; Qa `E(8)` 4.764e-1; Sa `E(8)` 2.832e-3 | reported | |
| A3 | W: 5.353e-2, 1.044, 7.602e1, **1.541e3**, 1.220e5, 4.951e8, 5.624e9, 5.407e16, 2.411e23, 2.550e30 (1541 passed at step 4); Sa: 3.979e-2 at every step | reported | |

### Mutations

| mutation | test | caught |
|---|---|---|
| Y1 back-rotation sign | A2-e (`a2e_..._known_miss`) | **not run**: A2-e misses unmutated, so it cannot tell |
| Y2 H1's patch test on `xmax` | H1 | **not run**: H1 misses unmutated |
| Y3 B's side planes no-slip | `a1b_box_keeps_uniform_flow` | caught (exit 101; `E_u` 5.726e-2) |
| Y4 `E_u` from `x` only | `nc2_aligned_quarter_wedge_no_slip_sides_fails` | not caught (exit 0), as expected: NC2's error is axial |

Committed: Y3, as `crates/rcfd-fv/tests/wedge_diagnosis_f127.mutation.patch` (first line
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test wedge_diagnosis_f127 a1b_box_keeps_uniform_flow`),
instead of Y1, whose target misses unmutated.

### Decisions by the rules of amendment 1

- **C1, the sliver cells: not a cause.** A1-Sa is met (1.1e-15), as is A1-Sb; NC1 and A1-B behave as registered.
- **C2, oblique `Symmetry` planes: undecided by the registered rule.** A1-Qa and A1-Qr are both met (uniform flow is
  kept whatever the orientation), so the "cause" branch does not apply. A2-d misses, so the "not a cause" branch does
  not apply either, and the control A2-e misses by 1.7e-8 against 1e-8 in the pipe-flow pressure. The measurements
  say where the fault is, outside that rule: the side planes that are not fixed-flux (K: W and Qr, 320 of 320 faces)
  are exactly the meshes whose pipe flow diverges (W non-finite from step 14, Qr from step 65), while Qa (aligned,
  fixed-flux) and Sa (the same slivers with impermeable sides) stay finite with a Courant number near 0.04. The cause
  is located in `pressure_bc`, `crates/rcfd-fv/src/pressure.rs` lines 49 to 57 (the `1e-12` test on the largest normal
  component), with the flux `HbyA . S` under a zero-gradient pressure at line 749. It is not proven by a registered
  check.
- **C3, the pressure solver: not a cause of the uniform-flow miss.** A1-W is met. **Cost:** the solves are not capped
  (3.4 to 6.4 linear iterations each). The cost lies in the re-linearisation loop, at its cap of 180 at step 2. Each
  re-linearisation took about 1.7 s at step 2 against 9 ms at step 1, so the time per re-linearisation is not set by the
  iteration count. Where in the loop the time goes cannot be seen through the public API: it needs timing lines in
  `CavIter::solve` (`crates/rcfd-fv/src/vof.rs` lines 884 to 909, owned by part A) and in
  `solve_pressure_parts_src_k` (`crates/rcfd-fv/src/pressure.rs` from line 310, its AMG set-up at line 500). These are
  not opt-in lines in a file this work may touch, so the work stops there (the brief, task 2): follow-up F-1210.
- **ADR 1192's V1 miss**: a start-up transient of its set-up, not a fault of the wedge. The planar box misses the same
  way at step 20 (B0) and settles (A0-B). W settles to 2.7e-11 by step 2000 (A0-W), and every mesh keeps an exact
  uniform field to 2e-15 (A1).
- **V2's 1541**: not explained by H1, which is missed. A3 shows it: 1541 is step 4 of a divergence that grows by about
  20 to 1e7 per step on W, which ADR 1192 read as the first step. It does not occur with impermeable side planes (Sa).

**Verdict: partial** by the registered rule. C2 is not decided by its registered check, and its control A2-e missed.
C1 and C3 are decided. F-127 stays partial: clause 2 is not measured here.

### Deviations

- Amendment 1 was written after the first run, for two set-up defects found by it (rule 2). The first run's rows are
  kept as ignored records (`*_known_miss`, C2d as a void record).
- The run of the amendment rows used the filter `a`, so it also ran the non-ignored first-run rows again: W0, NC1 to
  NC3, C3b, K, HN, PE. They are deterministic and gave the same numbers. No verdict uses the repeat.
- The committed mutation is Y3, not Y1 (above).
- After the runs, `rustfmt` changed only the layout of the test file (commit after 9a4142906).
- C3c ran while part A's heavy run shared the machine. Its 310 s for step 2 is not comparable with ADR 1192's 61 s per
  step in absolute terms; the split between the parts is what this row measures.
- No library file was changed, so there is no gate (brief, task 5). No remedy was built, V1 and V2 were not re-run, and
  the probe was not made (section "Remedy" above).

### Size

Size (agent), actual: partial; 2; 1; 2; 150000. One heavy local run (C3c, 311 s), one amendment, and two follow-ups
proposed (F-1209, F-1210).

## Open questions for the maintainer

1. How the wedge goes on. (a) Build F-1209: a fixed-flux pressure condition on oblique symmetry planes, as an opt-in in
   `pressure.rs`. Then re-run ADR 1192's V1 from the exact field and V2, and make the probe. (b) A symmetry condition
   local to the test, fixed-flux on oblique planes. It is cheap, but the case tree would not use it. (c) The 3-D O-grid
   duct. Recommended: (a). It is the located fault, and the wedge stays the affordable model.
2. The cost (F-1210). (a) A diagnosis with timing lines in `vof.rs` and `pressure.rs`, after part A releases
   `vof.rs`. (b) Leave it until F-1209 is built, since the venturi's oblique planes may drive the re-linearisations.
   Recommended: (b) first, then (a) if a step still costs more than 1 s.

## For the lead: roadmap entries

> Status of F-127: partial (unchanged).

> Note: "ADR 1193, 2026-12-16, partial: a diagnosis of ADR 1192's thin wedge on 160-cell meshes found its uniform-flow miss to be an unsettled start-up transient (a planar box misses the same way at step 20; both reach 1e-11 by step 2000, and every wedge keeps an exact uniform field to 2e-15), ruled out the axis-strip slivers and the pressure solver, and located V2's Courant number 1541 at step 4 of a pipe-flow divergence that occurs only where symmetry side planes are oblique, which pressure_bc does not treat as fixed-flux."

> Gap: "No cavitating venturi sheet-length trend matched with literature: ADR 1192's runs were not made. ADR 1193: wedge symmetry planes not along an axis are not fixed-flux in pressure_bc and pipe flow diverges there; a cavitating venturi step costs 310 s with the re-linearisations at their cap. Bubble-column profile: part A (ADR 1191). No full multi-fluid Euler-Euler. Known misses: N3, N4, N4', N5, bitwise tree equality."

> Follow-up F-1209: "Fixed-flux pressure condition on symmetry planes whose normals are not along a coordinate axis (axisymmetric wedge)"; deps F-127; acceptance: a symmetry or slip face is fixed-flux in the pressure equation whatever its normal, opt-in with the defaults bit-identical; on ADR 1193's 2-degree wedge and 45-degree rotated quarter wedge, ADR 1192's pipe flow stays finite with a phase-fraction Courant number <= 1 for 200 steps, the rotation residual is <= 1e-8 (row A2-d), and ADR 1192's V2a order is >= 1.5.

> Follow-up F-1210: "Diagnosis of the cost of the cavitation pressure re-linearisations on the wedge venturi"; deps F-127; acceptance: on ADR 1192's venturi, the wall time of each re-linearisation is split into solver set-up, iterations and source evaluation through an opt-in with the defaults bit-identical, and the part that makes step 2 cost 310 s (180 re-linearisations at about 1.7 s, against 9 ms at step 1, row C3c) is located with its numbers.

The same entries are in `docs/roadmap/proposals/1193-F-127.json`.
