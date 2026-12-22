# ADR 1273: F-1046 registration: k-omega SST on the sliding annulus and sector pairs

Status: **REGISTERED 2026-12-21, written before any code of F-1046 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1046-sst-on-sliding-mesh.md` ([the brief](briefs/f1046-sst-on-sliding-mesh.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1046-sst-on-sliding-mesh`, base
6079d6da6, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1046-sst-on-sliding-mesh`, scratch folder
`E:/projects/cfd/w49i-work/f1046-sst-on-sliding-mesh-scratch`.

Size (agent): done; 0; 1; 0; 1000000

## The item

The acceptance of F-1046 (`docs/roadmap.json`), in clauses:

- **a1** Every limit not stated is registered in the ADR before the run.
- **a2** `turbulence.model = k_omega_sst` runs with `[mesh.sliding]` on the full annulus and the sector pair with `piso` or
  `pimple`; the refusal is lifted for this model only.
- **a3** k and omega are convected by the flux relative to the mesh, with their interface fluxes on the faces rebuilt every
  step; the wall distance follows a rule fixed here.
- **a4** The low-Re and wall-function treatments of F-203 act on rotor walls with the velocity relative to the wall.
- **a5** The decaying free stream of ADR 0931 D7 stays uniform within 1e-10 on the turning mesh and equals the run on the
  mesh at rest within 1e-12.
- **a6** The k flux summed over the interface faces is conservative within F-250's limit (1e-10 relative per step, ADR 0216 A1).
- **a7** At zero angular velocity the run equals the frozen join with SST within 1e-12.
- **a8** An axisymmetric rotor on the sliding mesh gives the torque of the same case on a conforming mesh at rest with a
  moving-wall condition within a registered multiple of the difference between the two finest conforming meshes, with the
  low-Re treatment and with wall functions.
- **a9** Other turbulence models stay refused with the key.
- **a10** Laminar sliding runs keep their bits.

## What was read

AGENTS.md, the rules and the brief, whole; the entries of F-1046, F-250 and F-1067; ADR 0931 (D7, gap 3), ADR 0216, ADR 0199
(D1 to D3), ADR 0205 (D1 to D5), ADR 0637, ADR 0646, ADR 1262, ADR 1265 (amendment 1) in the parts used below; the tolerance
table. Code: `rcfd-turb` `sst.rs`, `model.rs`, `eddy.rs`, `wall.rs` (wall distance); `rcfd-fv` `pimple.rs` (the step and its
hook), `pimple/moving.rs`, `motion_mesh.rs`, `sliding_periodic.rs`, `sixdof.rs` (loads), `convection.rs`, `diffusion.rs`,
`fvmatrix.rs`, `ddt.rs`, `bc.rs`; `rcfd-api` `turb.rs`, `sim.rs` (the transient step, the reports), `sim/sliding.rs`,
`motion_history.rs`; the tests of F-303, F-711 and F-1072. No new published source is needed: the model is the one of ADR 0015
and ADR 0199, and what is added is its finite-volume balance on a moving mesh, derived below.

**One probe of an existing capability** (no code of this item): a frozen join whose blocks have equal cell counts (a conforming
mesh) with an inner `moving_wall` at 1 rad/s, SST and `pimple`, 300 steps of 0.02 s, coarser than every level of T below.
Wall functions (64 x 8 cells per block, nu 2e-5): y+ 93 to 85, torque -1.96e-3 N m at t = 3 s. Low-Re (64 x 14, expansion 40,
nu 5e-5): y+ 2.4 to 1.8, torque -2.25e-3 N m at t = 3 s. It shows that the set-up runs and stays turbulent, and it fixes nu and
the wall cells of T; the levels of T were not run.

## Derivation

**The balance on a moving cell.** For a cell that sweeps the volume `W_f = dt m_f` through its faces the implicit Euler balance
of a scalar q with the volume flux `phi` is

```text
(V1 q1 - V0 q0)/dt + sum_f sigma (phi_f - m_f) q_f - sum_f sigma Gamma_f (grad q)_f . S_f = sources
```

and the step data of the sliding join satisfy the geometric conservation law `V1 - V0 = dt sum_f sigma m_f` with
`sum_f sigma phi_f = 0` (ADR 0216 M3, M4). For a uniform q the convection term is `-(V1 - V0) q1/dt`, so the left side is
`V0 (q1 - q0)/dt`.

**The volume of the source terms.** With `k` and `omega` uniform the destruction `beta* omega k1` integrated over a volume `V*`
gives `V0 (k1 - k0)/dt + V* beta* omega k1 = 0`, whose solution is uniform, and that of the mesh at rest, for every cell
exactly if `V* = V0`. (V1 leaves an error of `beta* omega dt (V1 - V0)/V0` per step in the cells at the interface, whose
faceted outline changes: about `9e-6` relative in the case U below, far above 1e-10.) Production, destruction and cross
diffusion of a sliding step are therefore integrated over the volume of the start of the step. That is a first-order choice
in time like the Euler scheme itself, and it leaves every flux conservative.

**Wrap pairs.** On a sector the interface faces beyond the stator's seam are periodic pairs, which the scalar operators couple
with a lagged partner value: with the partner of the last sweep on each side the two fluxes of a pair differ by
`O(k_new - k_old)`, and with each side's own diffusivity by more (ADR 0199 amendment 2, ADR 0205). For conservation the pair
takes one diffusivity (ADR 0205 D1) and the partner's value is solved for, as on an internal face.

## Design

**D1. A closure in the sliding step** (new module `rcfd-fv/src/pimple/closure.rs`). A trait with `install` (the new geometry,
the old volumes, the step size and the wrap pairs; returns the face viscosity on the new mesh) and `sweep` (the velocity and
the flux relative to the mesh; returns the face viscosity). `PimpleSolver` holds an optional closure; `sliding_advance` with
one installs it after the new geometry and passes the step's outer iterations through the existing hook of ADR 0045. Without
one the step is today's, with today's refusal of a set face viscosity. `step_explicit`, `SlidingJoin` and the recorder of
motions keep their signatures. The api lends its turbulence state to the solver for the step in a module of its own
(`rcfd-api/src/sim/sliding_turb.rs`).

**D2. SST on the new mesh** (new child module `rcfd-turb/src/sst/moving.rs`, reached by a default-refusing method of
`TurbulenceModel`). The geometry, wall distance, wall faces and periodic pairs are renewed at every step; Menter's wall omega
is written again only on a patch whose wall-cell height changed by more than 1e-12 relative, so a condition a caller set stays.
k, omega and their old levels are cell values, and the cells keep their numbers. Sweeps then solve the balance above. A model
that never gets a moving step runs today's code.

**D3. Wall distance rule.** The exact distance of the cell centre to the nearest wall face of the current joined mesh (the
function of every other run), renewed every step; for a mesh with periodic patches also to the images of the wall faces one
period forward and back. The images can only matter where a wall lies beyond a seam. At angle 0 the walls of both generators
are concentric and the images change nothing; for a named sector whose walls are not, the frozen join ignores the images and
the sliding run does not, so clause a7 is claimed for the generators.

**D4. Wrap pairs** take one diffusivity and an implicit partner in k and omega, and one diffusivity in momentum, whatever
`turbulence.periodic_seam.diffusivity` says; the true seams follow that key, as in the frozen join.

**D5. `piso`** is accepted with SST when `[mesh.sliding]` is written: the one outer iteration makes one sweep. Without the
table the refusal and its text stay (ADR 0199 D3).

**D6. Refusals.** Other models: as today, at `turbulence.model`. SST on the planar slider (`box_2d`), which the item does not
name: refused at `turbulence.model`. A radial inlet (`[mesh.sliding.radial_inlet]`) whose patch would count as a wall:
refused at `boundaries.inner.turbulence`.

**D7. The load of a solved motion** uses the face viscosity of the momentum equation when one is set, as the moment report does
(ADR 0170 D1); laminar runs keep the molecular one.

**D8. Monitor `sliding_k_flux`**, on SST sliding runs only: the k flux (convection relative to the mesh and diffusion) that leaves
the rotor's side of the interface faces and wrap pairs, taken from the rows of the rotor cells, plus the one from the rows of
the stator cells, over the sum of the magnitudes, of the step's last sweep.

**D9. A library option** `linear_tolerance` of the SST model (`TurbulenceModel::set_option`, no case key): the relative
tolerance of its linear solves. The default stays 1e-6, at which a linear solve alone leaves about `1e-6` of a step's change:
clauses a5 and a7 ask for less, so their runs set 1e-14 on both sides of each comparison. Conservation does not depend on it.

## The cases

- **UA** (annulus): ADR 0637's UT with fixed planes, `U = (1, 0.5, 0)`, 1 rad/s, `dt = 0.005` (no node coincidence), nu 1e-3;
  every patch fixed at U; `piso`; k0 = 1 m2/s2, omega0 = 2 1/s. `inner` has the role wall (the model needs one) with the k
  and omega conditions set to zero gradient by the test, every other patch the role zero_gradient. 40 steps (0.2 rad, 3.8
  stator pitches). F1 = 1 to rounding (its argument is at least 5.5, to the fourth power), so beta = 0.075.
- **US** (sector): ADR 0646's US, U = (0, 0, 1), 60 degrees, `pimple` with 2 outer iterations, 20 rad/s with `dt = 0.0021`:
  30 steps turn 1.26 rad, 1.2 pitches, so one step re-images the rotor. k and omega as UA.
- **FA, FS** (flow): ADR 0637's strain field and ADR 0646's FS field as initial fields, walls rotating at 1 rad/s, nu 1e-3, k0 =
  0.01, omega0 = 5, `pimple` with 2 outer iterations; `dt` 0.005. FA 20 steps, FS 220 steps (1.1 rad: one re-imaging).
- **Z1 to Z4** (zero speed): FA and FS at 0 rad/s against the same without the table, 10 steps. Z1 annulus, automatic,
  `pimple`; Z2 annulus, low_re, `piso`; Z3 sector, automatic, `piso`; Z4 sector, low_re, `pimple`. The frozen join does not
  run SST with `piso`: Z2 and Z3 compare with `pimple` at `n_outer = 1` and the same `n_correctors`, the same discrete step.
- **T** (torque): radii 1, 1.5, 2 m, lz 0.1 m, symmetry planes, fluid at rest at t = 0, inner wall at 1 rad/s, outer at rest, k0 =
  0.01, omega0 = 2, `pimple` with 3 outer iterations, central convection, `dt = 0.02`, the torque at t = 3 s (150 steps, more
  than 20 rotor cells of the turn). **TW** wall functions (`automatic`), nu 2e-5, uniform cells, per block C1 96 x 12, C2 144 x
  18, C3 216 x 27 (y+ about 60, 40 and 25). **TL** `low_re`, nu 5e-5, expansion 60, C1 96 x 16, C2 144 x 24, C3 216 x 36 (y+ about
  1.3, 0.9, 0.6). The conforming mesh is the join of two blocks of equal counts at rest, whose interface faces match one to
  one, with `velocity = "moving_wall"`. The sliding run S has the radial cells of C2, 144 rotor and 120 stator cells round.
- **Both sides carry the same known error of the torque**: the `moment` report with the effective face viscosity, whose v/r part
  comes from the owner cell (ADR 1265 amendment 1), first order in the wall cell, on meshes with the same wall cell.

## Checks

In `crates/rcfd-api/tests/sliding_sst_f1046.rs` unless another is named. Each test prints its numbers and `met` or `MISSED`
before its assertion. No row is a validation: the item claims no agreement with a measured case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| U1 | a5 | UA and US, every step: `max_c abs(q_c - mean q)/mean q` for k and omega | 1e-10 | the acceptance | 1e-13 | 1e3 | code verification |
| U2 | a5 | UA and US at the end: `max_c abs(q_c - q_c,rest)/q_rest` for k and omega, `rest` the same case without the table | 1e-12 | the acceptance | 1e-13 | 10 | code verification |
| U3 | a5 | UA at the end against `omega0/(1 + beta omega0 t)` and `k0 (1 + beta omega0 t)^(-beta*/beta)` | 1e-3 relative | the tolerance table, "Agreement with a closed form", continuum | 1e-4 | 10 | code verification |
| C1 | a6 | FA and FS, every step: `sliding_k_flux` | 1e-10 | the acceptance; ADR 0216 A1 | 1e-15 | 1e5 | code verification |
| C2 | a3 | FA and FS: all steps run, k and omega positive and finite, `sliding_gcl` of every step | 1e-12 | ADR 0216 check T5 | 1e-14 | 100 | code verification |
| Z | a7 | Z1 to Z4: the largest difference of u over the largest speed, of k, omega and nu_t over their largest value | 1e-12 each | the acceptance | 1e-13 | 10 | code verification |
| W1 | a4 | one step of FA with `piso`: y+ of `inner` recomputed in the test from the cell velocity of the start of the step less `Omega x r` at the face centre, against the report, with both treatments | 1e-8 relative | the tolerance table, "Same discrete problem by two routes" | 1e-12 | 1e4 | code verification |
| W2 | a3 | FS after 210 steps: the model's wall distance against the smallest distance to the wall faces and their two images over all faces, computed in the test by brute force over sampled cells | 1e-12 m | the same row, rounding only | 1e-15 | 1e3 | code verification |
| T1 | a8 | TW: `abs(T_S - T_C2) <= 1.5 abs(T_C3 - T_C2)` | as stated | the multiple is F-250's (ADR 0216 A2, 1.5 times the conforming error); the acceptance leaves it to this ADR | 0.1 | 15 | solution verification |
| T2 | a8 | TL: the same | as stated | the same | 0.2 | 7 | solution verification |
| T0 | a8 | the fast test of T1 and T2: 25 steps, S with the radial cells of C1 and 96 and 80 cells round, `abs(T_S - T_C1) <= 1.5 abs(T_C2 - T_C1)` | as stated | the same | 0.2 | 7 | solution verification |
| E1 | a9 | `smagorinsky`, `wale`, `mixing_length` (piso), `k_epsilon`, `spalart_allmaras` (pimple) on both pairs, `rsm` on both: refused, with a diagnostic at `turbulence.model`; the first five name `[mesh.sliding]` | 12 of 12 | the acceptance | as stated | 1 | code verification |
| E2 | a2 | SST on the planar slider at `turbulence.model`; SST with a radial inlet of role wall at `boundaries.inner.turbulence`; SST with `piso` without the table at `turbulence.model` with the text of today | 3 of 3 | D5, D6 (the refusals this ADR fixes) | as stated | 1 | code verification |
| L1 | a4 | a solved motion (F-1069) with SST on the annulus, 5 steps: the recorded fluid torque against the `moment` report of `inner` | 1e-8 relative | the tolerance table, "Same discrete problem by two routes" | 1e-12 | 1e4 | code verification |
| B1 | a10 | `baseline_hashes`; every non-ignored test of `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_named_interface_f1031`, `sliding_sector_named_interface_f1092`, `sliding_planar_case_f729`, `sliding_coincidence_f710`, `sliding_sector_coincidence_f730`, `sliding_pressure_keys_f1199`, `sliding_swirl_report_f1203`, `sliding_turned_axis_f1209`, `turning_wall_shaft_f1224`, `motion_history_f1072` | 0 failed | the acceptance (a10); rule 3 | 0 failed | 1 | unchanged default output |
| B2 | a10 | the sliding generator cases without SST write the same `solution.vtu` bytes as the base binary: NA of ADR 0637 and FS of ADR 0646, 20 steps, run with the command line program of both | equal bytes | the acceptance (a10); rule 3 | equal | 1 | unchanged default output |
| B3 | a2 | every non-ignored test of `f286_transient_sst`, `f286_default_bits`, `sst_schema`, `turb_models` of rcfd-api and `f286_transient_sst`, `f295_seam_diffusivity`, `sst_moving_wall_w34d` of rcfd-turb: SST runs without the table keep their results | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |

T1 and T2 are one heavy run, `#[ignore]`d, made once. If the two finest conforming torques happen to agree far better than the
order of the scheme suggests, the limit gets small and the check may miss for that reason; it is then a miss all the same.

**Runs**, release profile, each once: the new file; `--lib` of rcfd-fv, rcfd-turb and rcfd-api; B1 to B3; the feature-registry
tests (the registry's row on SST and `piso` gains the exception of D5); `docs_site`; `fmt_check` and clippy of the touched
crates; the mutations; `git apply --check` on every tracked `*.mutation.patch`; `roadmap_proposals.py check`;
`process_report.py --check`. Then one hosted gate as the brief says, read by the lead.

## Mutations (rule 16)

| Id | Mutation | Must fail |
|---|---|---|
| MU1 (committed as `sliding_sst_f1046.mutation.patch`) | the sources take the volumes of the end of the step | U1 |
| MU2 | the sweep gets the absolute flux in place of the relative one | U1 |
| MU3 | the wrap pairs keep each owner's diffusivity | C1 (FS) |
| MU4 | the wrap pairs keep the lagged partner value | C1 (FS) |
| MU5 | the wall distance is not renewed | W2 |
| MU6 | the wall speed leaves out the wall's velocity | W1 |

## Decision rule

**Done** if U1, U2, U3, C1, C2, Z, W1, W2, T0, T1, T2, E1, E2, L1, B1, B2 and B3 hold in their registered run, an amendment
being allowed only for a defective set-up, and MU1 to MU6 are caught. **Partial** otherwise; a miss is kept as an ignored
`*_known_miss` record with its limit. A failure of the hosted gate is read by the lead against the gate of the base.

## Not covered

BDF2 on the sliding mesh (F-1047's subject in ADR 0931 gap 3); SST on a deforming rotor; the planar slider; every other model;
a comparison with a measured rotor flow; the order in time of the source volume choice; the cost of the exact wall distance
on large meshes, which is renewed every step (cells times wall faces, with a box rejection).

## Amendment 1 (2026-12-21, before any run of a check): the set-up of W2

FS has its interface at the middle of the gap, so the wall nearest to every cell is on the cell's own side of the interface:
neither the renewal of the wall distance nor the images of D3 can change a value there, and W2 (with MU5) would test nothing.
W2 is therefore run on **FW**: FS with `r_interface = 1.7`, whose outer rotor cells are nearest to the outer wall, 220 steps, with
the check at step 100 (0.5 rad, half a pitch: rotor cells stand beyond the stator's seam) and at step 210 (just after the
re-imaging). The limit is the registered one. The walls are cylinders of flat facets with the same section at every z, so the
reference is the distance in the plane to the wall facets as segments and to their images by plus and minus 60 degrees. The
rest run of UA in U2 is `pimple` with one outer iteration, as in Z2 and Z3, because the frozen join does not run SST with `piso`.

## Amendment 2 (2026-12-21, after the first run of the new file, before the corrected runs)

**The first run** (commit d544e9dc3, all tests but T1 and T2) met U1, U2 and U3 on UA, C1, C2, W2, T0 and E2, and missed:

| Check | Measured in the first run | Limit |
|---|---|---|
| U1 on US | spread 1.258e-4 | 1e-10 |
| U2 on US | k 1.295e-4, omega 7.097e-5 | 1e-12 |
| Z1 | u 5.600e-3, k 1.459e-4, omega 1.137e-5, nu_t 1.018e-4 | 1e-12 |
| Z2 | u 5.197e-3, k 2.189e-4, omega 2.608e-5, nu_t 1.034e-4 | 1e-12 |
| Z3 | u 1.271e-3, k 6.439e-4, omega 3.067e-5, nu_t 2.065e-3 | 1e-12 |
| Z4 | u 1.190e-3, k 2.341e-4, omega 1.781e-5, nu_t 1.749e-3 | 1e-12 |
| W1 | 2.129e-1 (automatic), 2.021e-1 (low_re) | 1e-8 |
| E1 | 6 of 12 | 12 of 12 |
| L1 | 1.908 | 1e-8 |

The causes were then measured on a scratch copy, with diagnostic tests that are not committed.

**Z is a miss and is not amended.** The sliding step replaces the old flux on every interface face by its interpolated and
corrected value (ADR 0216 M4) also when the rotor has not turned, so the flow differs from the frozen join at zero speed. A
laminar run does the same (10 steps: 2.98e-3 m/s annulus, 1.09e-3 m/s sector), without any code of this item. With the old flux and
its defect kept on a step that turns nothing, the difference is 0 in u and k on both pairs, laminar and SST. The coupling of
SST therefore adds nothing to it. The remedy changes laminar runs, which a10 forbids; confined to SST runs at exactly zero
speed it would satisfy the check and leave the remap as it is at any other speed. It is not made here. The four tests become
ignored `*_known_miss` records with their limit.

**Four set-ups are defective** and get a corrected test with the registered limits; the first tests stay as ignored records.

- **US** (U1, U2). The true seams of a sector take the partner's value of the last sweep, on the mesh at rest too: with 2 outer
  iterations the reference itself is not uniform (existing code, 3 steps: 5.3e-5 in k, 2.4e-5 in omega). The lag contracts per
  sweep by at most `d/(1 + d)`, `d = Gamma dt/h^2 = (1e-3 + 0.85 x 0.5) x 0.0021/0.045^2 = 0.44`, that is 0.31; from the
  change of a step, about 4e-4, to 1e-14 it takes 21 sweeps. Corrected: 30 outer iterations on both sides. **What this does
  not show:** with few outer iterations a sliding sector keeps a non-uniformity of about 1e-4, as the frozen sector does.
- **W1**. The report's default statistic is the patch average and the test computes the maximum. Corrected: `statistic = "max"`.
- **E1**. The test removed the initial k and omega that `k_epsilon` and `rsm` need, gave `mixing_length` no length and `rsm`
  walls it has no treatment for, so other refusals came first. Corrected: those keys written, the fixed patches of `rsm`
  with `turbulence = "zero_gradient"`.
- **L1**. A solved motion takes its load at the start of the step, so the load of step n + 1 is the report after step n.
  Corrected: compared with that shift.

The diagnostic tests already ran forms of the corrected US (3 steps), E1 and L1 set-ups, so those outcomes were partly known when
this was written. **Consequence for the decision rule:** Z missed for a reason that is not a defective set-up, so the outcome
is partial whatever the remaining runs give.

## Addendum 1: results (2026-12-22)

Release profile, Windows, the shared machine. Code of the item: commit d544e9dc3; the monitor was changed after the corrected
runs (f87605937, deviation 3). Corrected tests: 2309873f1.

| Id | Measured | Limit | Met |
|---|---|---|---|
| U1 | UA 5.781e-14; US (30 outer iterations, amendment 2) 1.158e-14, with a re-imaging step | 1e-10 | yes |
| U2 | UA k 4.946e-15, omega 5.260e-15; US k 3.593e-15, omega 4.483e-15 | 1e-12 | yes |
| U3 | k 2.620e-6, omega 2.665e-15 | 1e-3 | yes |
| C1 | FA 1.540e-16; FS 2.615e-16, up to 43 wrap pairs | 1e-10 | yes |
| C2 | GCL 1.044e-14 and 1.119e-14; smallest k or omega 7.475e-3 and 1.154e-4 | 1e-12; above 0 | yes |
| **Z1** | u 5.600e-3, k 1.459e-4, omega 1.137e-5, nu_t 1.018e-4 | 1e-12 | **no** |
| **Z2** | u 5.197e-3, k 2.189e-4, omega 2.608e-5, nu_t 1.034e-4 | 1e-12 | **no** |
| **Z3** | u 1.271e-3, k 6.439e-4, omega 3.067e-5, nu_t 2.065e-3 | 1e-12 | **no** |
| **Z4** | u 1.190e-3, k 2.341e-4, omega 1.781e-5, nu_t 1.749e-3 | 1e-12 | **no** |
| W1 | 0 with both treatments (amendment 2) | 1e-8 | yes |
| W2 | 7.216e-16 m at steps 100 and 210; leaving out the images would be wrong by 0.313 m at step 100 | 1e-12 m | yes |
| T0 | wall functions 2.747e-6 (limit 3.568e-4); low-Re 1.880e-6 (limit 4.671e-6) N m | 1.5 times the conforming difference | yes |
| T1 | 5.420e-5 N m | 5.442e-5 N m | yes, barely |
| T2 | 2.525e-5 N m | 5.152e-5 N m | yes |
| E1 | 12 of 12 (amendment 2) | 12 of 12 | yes |
| E2 | 3 of 3 | 3 of 3 | yes |
| L1 | 6.661e-16 (amendment 2); the molecular load would differ by 3.3 percent | 1e-8 | yes |
| B1 | 0 failed; `baseline_hashes` unchanged | 0 failed | yes |
| B2 | NA 826892 bytes and FS 126350 bytes, equal to the base program's | equal | yes |
| B3 | 0 failed | 0 failed | yes |

**T1 is a weak pass.** Its margin is 1.004, not the 15 estimated. The torques (N m, t = 3 s):

| | C1 | C2 | C3 | S |
|---|---|---|---|---|
| TW | -2.036019e-3 | -2.088446e-3 | -2.124728e-3 | -2.034246e-3 |
| TL | -2.223309e-3 | -2.260325e-3 | -2.294673e-3 | -2.285575e-3 |

The sliding torque differs from the conforming one on the same radial cells by 2.6 percent (TW) and 1.1 percent (TL), and the
conforming differences fall only by factors of 1.45 and 1.08 per refinement of 1.5, so the conforming sequence is not in its
asymptotic range and the limit is loose. The checks hold as registered; they do not show a converged torque. After 25 steps
the two differ by about 0.1 percent (T0), so the difference grows with time. Its cause was not looked for.

**Z, diagnosis** (amendment 2): the sliding step remaps the old interface flux at zero speed too, laminar as well. With the
flux and its defect kept on such a step (scratch copy only) the difference is exactly 0 in u and k on the annulus and the
sector, low_re, `pimple` with 2 outer iterations, 10 steps, laminar and SST; `piso` and `automatic` were not tried.

**A limitation of the sector.** With few outer iterations the lagged true seams leave the free stream non-uniform by about 1e-4
(first run of US, 2 outer iterations), on the frozen sector too. The passing US runs use 30.

**Mutations** on a scratch copy:

| Id | Caught by | Measured |
|---|---|---|
| MU1 (committed) | U1, U2 | spread 6.005e-7 (UA), 4.179e-7 (US) |
| MU2 | U1, U2 | spread 8.104e-4 (UA), 1.809e-3 (US) |
| MU3 | C1 on FS | 3.485e-4 |
| MU4, dropped from the solve alone and from the couplings themselves | C1 on FS | 9.385e-5 in both forms |
| MU5 | W2 | 4.520e-4 m |
| MU6 | W1 | 4.330e-1 (automatic), 4.168e-1 (low_re) |

**Deviations.** (1) The first run missed nine rows; amendment 2 lists them, four set-ups were corrected and the first forms are
ignored records. (2) Diagnostic tests ran before the corrected runs, as amendment 2 says. (3) The first form of the monitor
`sliding_k_flux` computed the wrap couplings again in place of taking those of the solve, so it could not have seen a solve
that lagged them. It was corrected after C1 was measured, and C1 was run again with the same result. (4) The first
diagnostic build shared the target folder of the worktree; the worktree's sources were then touched and built again before the
corrected runs.

**Checks of the tree.** `--lib` of rcfd-fv 117, rcfd-turb 25, rcfd-api 162 passed; the feature-registry tests and `docs_site`
pass; `fmt_check` and clippy with `-D warnings` of the three crates are clean; every tracked mutation patch applies.

**Not run.** The hosted gate is read by the lead.

Size, actual: partial; 1; 1; 1; about 900000 (the bytes read are an estimate, they were not counted).

**Decision by the registered rule: partial.** Clause a7 is missed by Z1 to Z4 for a reason that is not a defective set-up. Every
other row holds, U1, U2, W1, E1 and L1 after amendment 2.

### Open questions for the maintainer

1. **How should a sliding run at zero speed become equal to the frozen join (a7)?** (a) An opt-in key that keeps the interface flux
   on faces that did not move, for laminar and SST runs, as an item of its own. (b) The same as the default: it changes the
   results of laminar sliding runs. (c) Only for SST runs at exactly zero speed: a7 would pass, and nothing changes at any
   other speed. Recommendation: (a). It is open because (b) changes default results.

### For the lead: roadmap entries

F-1046: partial. Note:

> ADR 1273, 2026-12-22, partial: turbulence.model = k_omega_sst runs with [mesh.sliding] on the annulus and sector pairs with piso or pimple; the decaying free stream stays uniform to 5.8e-14 and equals the mesh at rest to 5.3e-15 (the sector with 30 outer iterations; with 2 it is non-uniform by 1.3e-4, as the frozen sector is), the k flux over the interface is conservative to 2.6e-16, both wall treatments use the wall-relative velocity, the torque checks hold (wall functions 5.420e-5 against 5.442e-5 N m, a margin of 1.004; low-Re 2.525e-5 against 5.152e-5), other models stay refused, laminar runs keep their bits, 6 of 6 mutations caught; missed: equality with the frozen join at zero speed.

Gap:

> At zero angular velocity the sliding run differs from the frozen join by up to 5.6e-3 in velocity and 6.4e-4 in k (limit 1e-12; Z1 to Z4 of ADR 1273). The sliding step remaps the interface flux even when the rotor does not move, in laminar runs too; with that flux kept the difference is 0. The remedy would change laminar results, so it needs an opt-in or the maintainer's word.

Follow-up, deps F-1046: Sliding step that keeps the interface flux where the rotor has not moved.

> Every limit not stated here is registered in the ADR before the run. Behind an opt-in, the defaults bit-identical (baseline_hashes unchanged), a sliding step keeps the old flux and its defect on interface faces that did not change; at zero angular velocity the runs Z1 to Z4 of ADR 1273 and the same four laminar equal the frozen join within 1e-12 (ADR 1273 measured 5.6e-3 to 1.2e-3 in velocity), and the uniform-flow, GCL and interface-flux checks of ADR 0637 and ADR 0646 hold with the opt-in at their limits.

Follow-up, deps F-1046: k and omega solved with the true seams of a sector at the new level.

> Every limit not stated here is registered in the ADR before the run. Behind an opt-in, the defaults bit-identical (baseline_hashes unchanged), k and omega of k_omega_sst take the partner value of every periodic pair at the new level; the run US of ADR 1273 with 2 outer iterations stays uniform within 1e-10 and equals the mesh at rest within 1e-12, on the sliding and on the frozen sector (ADR 1273 measured 1.3e-4), and the sliding sector at zero speed equals the frozen one as closely as without the opt-in.
