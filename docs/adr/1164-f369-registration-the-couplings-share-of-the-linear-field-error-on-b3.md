# ADR 1164: F-369 registration: the coupling's share of the error of a linear field on the planar B3

Status: **REGISTERED 2026-12-16, written before any code of F-369 and before any run of its checks.** What was done before
this text: reading (below) and the listing of gate runs with `gh run list` (to name the base). No code is written in the
worktree, nothing was compiled and no check of this registration was run. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f369-overset-coupling-error-share.md` ([the brief](briefs/f369-overset-coupling-error-share.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f369-overset-coupling-error-share`, at the brief's commit 4e585de40, the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f369-overset-coupling-error-share-scratch`.

Size (agent): done; 0; 0; 1; 150000

## The item

The acceptance of F-369 (read from `docs/roadmap.json` by a script), unchanged:

> On the planar B3 with the linear shear of ADR 0264 (error 8.7e-4 against 2.1e-4 for the planar component alone moving), the share of the fringe pressure, of the mass offset and of the flux of the faces that change kind measured separately, each by a run that removes it, with the cause of the excess named or the excess shown to be the time error of the turning mesh.

Clauses: **a1** the share of the fringe pressure, by a run that removes it; **a2** the share of the mass offset, likewise;
**a3** the share of the flux of the faces that change kind, likewise; **a4** the cause of the excess named, or the excess
shown to be the time error of the turning mesh. The note of F-369 offers `OversetSolver::set_fringe_flux(PrescribedOwnGradient)`
as a switch for these measurements (ADR 0347) and names the soft imposition of ADR 0340 as a candidate.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The F-369 and F-359 entries of
`docs/roadmap.json` (by a script). [ADR 0264](0264-f359-registration-linear-shear-flow-on-a-warped-overset-mesh.md) in
full with its addendum 1: the flow F, the derivation "Why the planar B3 keeps F" items 1 to 6 (item 6: the ALE transport of
a cell value is exact for a translation and leaves `(V / 2) A Omega Delta_0` per cell and step for a rotation), the set-ups
P3, PC1, N1, the limits A3, K3, U4, N1, and the measured `E(P3) = 8.7203e-4` (cell 16202, a calculated component cell next to
the component's fringe), `E(PC1) = 2.13e-4`, P3's largest pressure `4.76e-4` against PC1's `1.80e-3`, and question Q2 (this
item). `crates/rcfd-fv/tests/overset_f359.rs` in full (the set-up code reused here). `crates/rcfd-fv/src/overset.rs`: the
module text, `MassMode`, `FringeFlux` (ADR 0347), `OversetSolver::new`, the setters, `prepare`, `advance` (the kept faces,
M9: the fringe values from the new donors with the offset `delta` on the background fringe pressures, the face
interpolation for the faces that do not keep their flux), `piso` (M5 to M8), `overset_system`, `overset_rhs` and
`overset_pressure` (M7: the offset `delta` from the response `p1`, in a closed domain the one that keeps the reference
cell). Of `crates/rcfd-mesh/src/overset.rs` the fields of `Connectivity`. The rows of [the tolerance table](../process/tolerances.md).
Bytes read: about 150 000. Nothing outside the repository was opened; the method is the derivation of ADR 0264 and first
principles.

## The design

**What the three named parts are, in the code at B.** (1) *The fringe pressure*: a fringe cell's pressure row is the
interpolation of its donors' pressures (M5, M7); it acts on the calculated cells next to it through their pressure equation
and their Green-Gauss gradient, and enters the next step's predictor through M9. (2) *The mass offset*: in
`MassMode::Conservative` the background fringe pressures are shifted by one `delta` (M7; in this closed domain the one that
keeps the reference cell) and carried into the next step at M9. (3) *The flux of the faces that change kind*: a face that
did not have a calculated cell, or had a hole cell, in the last step does not keep its flux; M9 gives it the face
interpolation of the new cell values on the new geometry.

**"A run that removes it", fixed now.** For F the exact solution is `u_ex`, `p_ex = 0`, so the exact value of each part is
known: the exact fringe pressure is `0`, the exact offset is `0` (the interpolant of `p_ex` is exact), the exact flux of a
planar face is `u_ex(x_f) . S_f` (midpoint rule, linear field: ADR 0264 item 1). A run that removes a part gives it its
exact value and keeps everything else; its share of the excess is then the error that part's inexactness brings:

- **RF** (a1): every fringe cell's pressure row is `p = 0` instead of the interpolant (the offset `delta` still acts on the
  background fringe rows, as at B), and M9 sets the fringe pressures to `0` (plus the offset on the background ones).
  New opt-in `OversetSolver::set_fixed_fringe_pressure(Some(0.0))`.
- **RM** (a2): `MassMode::Interpolated` (`delta = 0`, M7 and M9), an existing mode; no new code.
- **RK** (a3): at M9 the faces that do not keep their flux take `u_ex(x_f) . S_f` (`x_f`, `S_f` of the new geometry).
  New opt-in `OversetSolver::set_exact_changed_face_velocity(Some(field))` taking a velocity field `Fn(Vec3) -> Vec3`.
- **RA**: RF, RM and RK together (printed).
- **RG** (printed, the switch the note names): `FringeFlux::PrescribedOwnGradient`, which takes the fringe pressure out of
  the calculated cells' equations altogether (prescribed ring flux, own-part gradient; ADR 0347 D5); it also drops the offset.
  A run that is refused is recorded as refused.

Both new switches are fields of `OversetSolver`, `None` by default; every line they add runs only under `Some`, so a solver
that does not ask for them is the solver at B, bit for bit. `set_fixed_fringe_pressure` is refused (at `advance`) together
with a prescribed fringe flux, whose pressure path does not read it.

**The reference runs.** **P3** (B3, default interpolation, conservative, 40 steps, as ADR 0264) and **PC1** (the planar
component alone, turning, Dirichlet `u_ex` every step), recomputed. Two runs to decide the second branch of a4, from ADR 0264
item 6: **RT**, P3 with the rotation angle held at its start value `0.3` (the same translation; the component translates and
does not turn), and **PT1**, PC1 likewise. By item 6 and items 1 to 5 every operator and every coupling step keeps F exactly
when the mesh only translates (the stencils are exact for F, K1 of ADR 0264; the face values, convection, diffusion and
pressure of the planar parts are exact, K2, K3; a translated cell value is transported exactly), so both should keep F to
round-off. If they do, nothing in the coupling makes an error of F without the turning: the whole of `E(P3)`, the excess
included, is the time error of the turning mesh as the coupling carries it.

**Why the excess is expected, and where (prediction, not a check).** PC1's pressure (`1.80e-3 abs(U0)^2`) is what a closed
component needs to take the gradient part of the turning mesh's forcing `(1/2) A Omega Delta_0 / dt` (item 6). In P3 the
component's fringe pressure is the interpolant of the background's, which has no such forcing (`<= 4.8e-4`), so the
component's calculated cells next to their fringe see a pressure fixed from outside; the part of the forcing that the
pressure cannot take near the fringe stays in the velocity of the cells there, where P3's largest error lies. If this is
right, RF changes little (it fixes the fringe pressure from outside as well, at `0`), RM and RK change little, and RG, which
frees the component's pressure from the fringe, brings `E` down toward PC1.

## Set-ups

As ADR 0264: B3 (background `24^3` cells of `0.1`, component `14^3`), the hole `max_d abs(x_d - 0.7) < 0.15`, the motion
`P(t)` (`angle = 0.3 + 0.5 t`, translation `(0.53 - 0.25 t, 0.52 + 0.25 t, 0.49 + 0.25 t)`), `PimpleSettings::piso(0.01)`
with central convection and the solves of ADR 0219 PS, `dt = 0.005`, 40 steps, default (linear) donor interpolation,
`MassMode::Conservative` unless stated. `E` is ADR 0264's: the largest `abs(u_c - u_ex(x_c)) / abs(U0)` over the steps and the
non-hole cells. **NT** (control): RT with every stencil weight times `1.001` after `prepare` (ADR 0264 N1 on RT). New test file
`crates/rcfd-fv/tests/overset_f369.rs` (release), each run computed once per test process; no existing test is edited.

## Checks

`d_X` is the largest `abs(u_c(X) - u_c(P3)) / abs(U0)` over the cells at step 40 (the switch acts). The base for every
comparison with ADR 0264's numbers is its addendum 1.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K0a | set-up | `abs(E(P3) - 8.7203e-4)` | `<= 5e-9` | tolerance table, "agreement with a published value": the published digits where the same discrete problem is reproduced (ADR 0264 addendum 1, five digits) | `1e-15` | 5e6 | unchanged default output |
| K0b | set-up | `abs(E(PC1) - 2.13e-4)` | `<= 5e-7` | as K0a (three digits) | `1e-15` | 5e8 | unchanged default output |
| F1 | a1 | RF: continuity of the calculated cells, every step | `<= 1e-9` | ADR 0264 A3 | `2e-14` | 5e4 | code verification |
| F2 | a1 | RF: `max abs(p_c) / abs(U0)^2` over the component fringe cells after every step | `<= 1e-12` | tolerance table, "same discrete problem by two routes", `1e-12` where only rounding separates (the row is `p = 0`, solved to `1e-12` relative) | `1e-15` | 1e3 | code verification |
| F3 | a1 | `d_RF` | `>= 1e-12` | as F2: a difference above rounding | `3e-5` | 3e7 | code verification |
| M1 | a2 | RM: `delta` reported by every step | `== 0` | the definition of `MassMode::Interpolated` | `0` | - | code verification |
| M2 | a2 | RM: continuity, every step | `<= 1e-9` | ADR 0264 A3 | `2e-14` | 5e4 | code verification |
| M3 | a2 | `d_RM` | `>= 1e-12` | as F3 | `1e-6` | 1e6 | code verification |
| C1 | a3 | RK: kind changes summed over the steps | `>= 20` | ADR 0264 U4 | `99` | 5 | code verification |
| C2 | a3 | RK: continuity, every step | `<= 1e-9` | ADR 0264 A3 | `2e-14` | 5e4 | code verification |
| C3 | a3 | `d_RK` | `>= 1e-12` | as F3 | `1e-6` | 1e6 | code verification |
| T1 | a4 | `E(RT)` | `<= 1e-10` | ADR 0264 K3 (the planar parts keep F to `1e-10`), with item 6 for the translation | `1e-14` | 1e4 | code verification |
| T2 | a4 | `E(PT1)` | `<= 1e-10` | as T1 | `1e-14` | 1e4 | code verification |
| T3 | a4 | RT: continuity, every step; RA: the same | `<= 1e-9` | ADR 0264 A3 | `2e-14` | 5e4 | code verification |
| N | control | `E(NT)` | `>= 3e-4` | ADR 0264 N1 | `1.85e-3` (N1 on P3) | 6 | code verification |
| D | defaults | the gate's `baseline_hashes`, `overset_f359` and `overset_fingerprints_adr0748` pass | pass | rule 3; tolerance table, bit-identity of default output | pass | - | unchanged default output |

Printed, no limit: `E`, its cell, step and class, the largest pressure, `delta`, kind changes and unconverged solves of every
run, and the shares below.

**The reading of a4, fixed now.** The excess `X = E(P3) - E(PC1)`; the share of a run R, `s_R = (E(P3) - E(R)) / X`, for R
in RF, RM, RK (the clauses a1 to a3), RA and RG (negative: the removal made it worse).

- **Branch T** (the excess is the time error of the turning mesh): T1 and T2 met. Then no step of the coupling makes an error
  of F unless the mesh turns, and the excess is the time error of the turning mesh as the coupling carries it.
- **Branch C** (the cause named): a run among RF, RM, RK and RG with `s_R >= 0.5`; the one with the largest share is named
  the part through which the excess arises (RG: the fringe pressure acting on the calculated cells as a condition from the
  other part).
- a4 is met when branch T or branch C holds; both are reported. Neither: a4 missed, the cause not named.

## The registered run

One full gate on GitHub, on the final head: `git push origin HEAD:refs/heads/gate/f369-overset-coupling-error-share`, then
`gh workflow run gate.yml --ref gate/f369-overset-coupling-error-share -f os=windows-latest -f shards=4`, made once, after the
local runs. **Base run: 49811001639** (`gate/gate-red-four-test-fixes` at 0c0f3f895, an ancestor of B, windows-latest, four
shards, every shard green: no failed test). It is the latest completed Windows full gate of a commit of main at or before B;
main's own last gate 49802544622 (c7260ba40) and the brief's 49646095945 (c7260ba40) are red at a commit before the test
fixes that 0c0f3f895 holds. **Met** when every test of `overset_f369.rs` is in the run's test log as `ok` and its set of
failed tests holds no test that is not failed in the base run; a failed test outside the base's is this work's miss until
shown otherwise, with the evidence. The gate branch is deleted after the run is read.

Local runs (this machine is not the gate): `cargo check`, fmt and clippy of `rcfd-fv`, the new test file once, and each
mutation against its test, release, `CARGO_BUILD_JOBS=2`, own target directory in the scratch folder.

## Mutations (rule 16)

Each alone on a scratch copy, the named test run once, it must fail.

| Id | Mutation | Must fail |
| --- | --- | --- |
| MU1 (committed as `crates/rcfd-fv/tests/overset_f369.mutation.patch`) | `overset_pressure`: the fixed fringe rows not used (the interpolation rows kept under the switch) | `a1_fringe_pressure_removed` (F2) |
| MU2 | M9: the exact field of the switch ignored (the face interpolation kept) | `a3_changed_face_flux_removed` (C3) |
| MU3 | `overset_system`: every stencil weight times `1.001` | `a4_cause_of_the_excess` (T1) |
| MU4 | `overset_pressure`: `delta` computed in `MassMode::Interpolated` too | `a2_mass_offset_removed` (M1) |

`scripts/limit_audit.py` is run on the new test file and every hit is read.

## Decision rule

- **done**: every check above met in the registered run, with no amendment; the defaults bit-identical (D); each mutation
  caught. F-369 is then done: a1 to a3 are measured runs that remove each part, and a4 holds by a registered branch.
- **partial**: otherwise, with each miss recorded with its number.
- **todo**: the runs could not be made.

## What is not covered

One flow, one resolution, one motion, 40 steps; the default (linear) interpolation only (the quadratic one gives the same
`E(P3)` to four digits, ADR 0264); the fringe velocity is not removed by a run of its own (not named by the acceptance); no fix:
if the cause is found and a remedy would change default results, it is proposed as a follow-up, not made (the brief).

## Open questions

Listed in the addendum, after the results.

## Addendum 1: results (2026-12-16)

Measured against the limits registered above; none was changed and there is no amendment. Commits after the registration
795a10d34: the two switches and the test file, compiled and not run, 2f83461d9 and a rustfmt of three lines 7315c1e96;
after the one local run, the known-miss records c4dbe5c2e; then a clippy fix of three needless borrows in the test file, the
committed mutation patch, this addendum and the proposal file. The local run: `cargo test --release -p rcfd-fv --test
overset_f369 -- --nocapture --test-threads=2`, once, 177 s, log `f369-run1.log` in the scratch folder. The registered run
is the gate run named in addendum 2.

### Checks (local run)

| Id | Measured | Limit | Verdict |
| --- | --- | --- | --- |
| K0a `abs(E(P3) - 8.7203e-4)` | `3.86e-9` (`E(P3) = 8.72034e-4`) | `<= 5e-9` | met |
| K0b `abs(E(PC1) - 2.13e-4)` | `3.34e-7` (`E(PC1) = 2.1267e-4`) | `<= 5e-7` | met |
| F1 RF continuity | `1.11e-14` | `<= 1e-9` | met |
| F2 RF component fringe pressure | `0` | `<= 1e-12` | met |
| F3 `d_RF` | `2.55e-5` | `>= 1e-12` | met |
| M1 RM largest `abs(delta)` | `0` | `== 0` | met |
| M2 RM continuity | `4.74e-3` | `<= 1e-9` | **missed** |
| M3 `d_RM` | `1.36e-3` | `>= 1e-12` | met |
| C1 RK kind changes | `99` | `>= 20` | met |
| C2 RK continuity | `2.24e-14` | `<= 1e-9` | met |
| C3 `d_RK` | `3.65e-6` | `>= 1e-12` | met |
| T1 `E(RT)` | `3.06e-4` | `<= 1e-10` | **missed** |
| T2 `E(PT1)` | `6.77e-15` | `<= 1e-10` | met |
| T3 RT continuity; RA continuity | `2.19e-14`; `4.29e-6` | `<= 1e-9` | met; **missed** |
| N `E(NT)` | `1.37e-3` | `>= 3e-4` | held |

After the run, `a2_mass_offset_removed` and `a4_cause_of_the_excess` became the ignored records
`a2_mass_offset_removed_known_miss` and `a4_cause_of_the_excess_known_miss`, limits intact (rule 2). The gate therefore runs
four of the six tests.

### The runs and the reading of a4

| Run | `E` | cell (step 40) | largest pressure | `abs(delta)` | share of the excess |
| --- | --- | --- | --- | --- | --- |
| P3 | `8.7203e-4` | 16202 (component 2378) | `4.76e-4` | `1.51e-4` | - |
| PC1 | `2.1267e-4` | 405 | `1.80e-3` | - | - |
| RF fringe pressure `0` | `8.7772e-4` | 16202 | `5.39e-4` | `7.59e-5` | `-0.009` |
| RM no offset | `1.3552e-3` | 1 (next to the reference cell) | `3.42e-2` | `0` | `-0.733` |
| RK exact changed-face flux | `8.7204e-4` | 16202 | `4.87e-4` | `1.52e-4` | `-0.00001` |
| RA (RF, RM, RK) | `8.7772e-4` | 16202 | `6.09e-4` | `0` | `-0.009` |
| RG `PrescribedOwnGradient` | `7.2151e-4` | 14777 (component 953) | `1.11e-3` | `0` | `0.228` |
| RT translation only | `3.0557e-4` | 14200 (component 376) | `3.69e-4` | `6.08e-5` | - |
| PT1 component alone, translation only | `6.77e-15` | | `0` | - | - |

`X = E(P3) - E(PC1) = 6.594e-4`. Branch T does not hold (T1 missed); branch C does not hold (no share reaches 0.5; the
largest is RG's 0.23). **a4 is missed: the cause of the excess is not named.** What the runs do show:

- **The fringe pressure** (a1) and **the flux of the faces that change kind** (a3) carry none of the excess: giving each its
  exact value leaves `E` within 0.7 % and 0.001 % of P3, at the same cell.
- **The mass offset** (a2) cannot be removed in this closed domain without breaking the scheme: with `delta = 0` the reference
  cell's pinned row takes the net flux into the hole region (continuity `4.7e-3`, the largest error in cell 1, beside the
  reference cell 0). Its share by removal is therefore not a share of P3's error; RA, which removes it with the fringe pressure
  fixed, has the same `E` as RF, so where the fringe pressure is exact the offset's removal changes nothing at P3's worst cell.
- **The excess is not the time error of the turning mesh alone.** With the component only translating, the component alone
  keeps F to `6.8e-15` (item 6 of ADR 0264 holds), but the overset run has `E = 3.06e-4`, larger than the turning component's
  own time error `2.1e-4`, in a calculated component cell next to the fringe, and a non-zero pressure (`3.7e-4`) and offset.
  The coupling itself makes an error of F that the derivation of ADR 0264 (items 1 to 5) says it should not, and it is not in
  any of the three parts the acceptance names. Freeing the component's pressure from the fringe (RG) lowers `E` by 0.23 of the
  excess only.

Candidates left for the follow-up (not measured): the fringe velocity and the interpolated `HbyA` and `rAU` of the fringe
cells in the Rhie-Chow flux of the faces between calculated and fringe cells (the soft imposition of ADR 0340), and the old
values of the cells that change kind.

### Mutations

Each alone on a `git archive` copy of c4dbe5c2e (`mut/` in the scratch folder, own target directory) by `mut.sh` (an exact
replacement that must occur once), the named test run once, the file restored and compared byte for byte with the worktree
(equal for all four). Logs `f369-MU1.log` to `f369-MU4.log`.

| Id | Must fail | Result |
| --- | --- | --- |
| MU1 the fixed fringe rows not used | `a1_fringe_pressure_removed` (F2) | caught: F2 `5.18e-5` |
| MU2 the exact field ignored at M9 | `a3_changed_face_flux_removed` (C3) | caught: C3 `0` |
| MU3 every stencil weight times 1.001 in `overset_system` | `a4_cause_of_the_excess_known_miss` (T1), run with `--ignored` | failed, but T1 misses unmutated too: `E(RT)` `4.28e-4` against `3.06e-4`. Not counted as caught |
| MU4 `delta` computed in the interpolated mode | `a2_mass_offset_removed_known_miss` (M1), run with `--ignored` | caught: M1 `1.51e-4` (M2 then met, `2.2e-14`) |

MU1 is committed as `crates/rcfd-fv/tests/overset_f369.mutation.patch`. `scripts/limit_audit.py` on the new test file: no hit.

### Other checks

`cargo fmt -p rcfd-fv --check` clean; `cargo clippy -p rcfd-fv --all-targets --release -- -D warnings` clean (after the fix
of three needless borrows in the test file, found by its first run). Library change: `crates/rcfd-fv/src/overset.rs` only,
two fields, two public setters, the public type `ExactVelocity`, one refusal, and three places gated on the switches (M9's
fringe pressure, M9's flux of the faces that do not keep their flux, the fringe rows of `overset_pressure`); with both
switches `None` each place computes what it computed at B. `baseline_hashes` and the existing overset tests were not run
locally (the brief: the gate runs them, check D).

### Actual size

Size (actual): partial; 1; 0; 1; 160000

### Open questions for the maintainer

- **Q1. The mass offset's share.** In ADR 0264's closed domain the offset cannot be removed without breaking continuity, so
  a2 is measured only as "not removable". Options: (a) accept the measurement as it is; (b) a variant of the set-up with an
  open boundary (a fixed pressure on one patch), where `MassMode::Interpolated` is a scheme of its own, as part of the
  follow-up. Recommendation (b), inside the follow-up, at low priority; not taken here because it changes the item's scope.

### For the lead: roadmap entries

> ADR 1164, 2026-12-16, partial: on the planar B3 with the linear shear of ADR 0264 (E(P3) 8.72e-4, the component alone turning 2.13e-4) each named part was given its exact value in a run of its own: the fringe pressure (opt-in OversetSolver::set_fixed_fringe_pressure) changes E by a share of -0.009 of the excess, the flux of the faces that change kind (opt-in set_exact_changed_face_velocity) by -0.00001, the mass offset (MassMode::Interpolated) cannot be removed in this closed domain (continuity 4.7e-3, a known miss), and PrescribedOwnGradient takes 0.23; with the component translating only the overset run keeps an error of 3.06e-4 while the component alone keeps F to 6.8e-15 (a known miss), so the excess is not the time error of the turning mesh alone and its cause is not named.

> Gap: Missing after ADR 1164: the cause of the excess. None of the fringe pressure, the mass offset and the flux of the faces that change kind carries it, and it is not the time error of the turning mesh alone: the overset run with the component only translating has E 3.06e-4 where every part alone keeps F to round-off. The mass offset's share cannot be measured by its removal in ADR 0264's closed domain. Follow-up: the coupling's own error under translation.

> Follow-up (F-1209 in the proposal file, the lead renumbers), "Overset: the coupling's own error of a linear field on the planar B3 when the component only translates", deps F-369: On the planar B3 with the linear shear of ADR 0264 and the component translating only (the run RT of ADR 1164: E 3.06e-4, the planar component alone translating 6.8e-15), the part of the coupling that makes the error named by runs that each give one part its exact value (at least the fringe velocity, the interpolated HbyA and rAU of the fringe cells and the values of the cells that change kind), each share of E(RT) measured, and E printed per class of cell; limits registered in the ADR before the run, defaults bit-identical.

The same entries are in `docs/roadmap/proposals/1164-F-369.json`.

### Decision by the registered rule (local part)

**Partial.** M2, T1 and T3 (RA) missed; a4 not met. The gate run decides check D and the tests that run there (addendum 2).

## Addendum 2: the registered gate run (2026-12-16)

Run **49893814872** (`gate.yml`, windows-latest, four shards) on a2a679b66, dispatched once: every job succeeded. Read from
its `gate-*` artifacts (the four `test.log` files): 6931 tests passed and none failed, against the base run 49811001639 with
none failed, so the failed set holds no test outside the base's. This work's tests: `k0_reference_runs_reproduce_adr_0264`,
`a1_fringe_pressure_removed`, `a3_changed_face_flux_removed` and `n_weights_control_without_turning` ok;
`a2_mass_offset_removed_known_miss` and `a4_cause_of_the_excess_known_miss` ignored (the records of addendum 1). Check D:
`baseline_hashes` (1 passed, 1 ignored as at B), `overset_f359` (5 passed, 2 ignored known misses of ADR 0264) and
`overset_fingerprints_adr0748` (5 passed, 2 ignored) passed: the defaults are bit-identical by these tests. The gate branch
was deleted from origin after the run was read.

**Decision by the registered rule: partial.** The run is met by its rule, the defaults are bit-identical and three of the
four mutations were caught, but M2, T1 and T3 (RA) missed in the registered measurement (addendum 1), a4 is not met (the
cause of the excess is not named) and MU3 is not counted as caught. The roadmap entries of addendum 1 stand.
