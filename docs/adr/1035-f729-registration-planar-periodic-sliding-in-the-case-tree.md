# ADR 1035: F-729 registration: planar periodic sliding in the case tree

Status: **REGISTERED 2026-12-05, written before any code of F-729 and before any run of its checks.** Before this text
nothing of F-729 was written, compiled or run. The only build made was of the base, unchanged (`rcfd-cli`, `rcfd-runner`
and `rcfd-mcp` in release in a `git archive` copy of the base in the scratch folder, for the inventory record S2 below; no
test ran). The arithmetic below was done in the scratch folder's `arith.py` and `arith2.py` (disclosed; they run no
solver). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f729-planar-periodic-sliding-case.md` ([the brief](briefs/f729-planar-periodic-sliding-case.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f729-planar-periodic-sliding-case`, at the brief's commit 5099686e (`5099686e3aeee7d39030edefe141d69d03eec33c`), the
base of every comparison below. Scratch folder `E:/projects/cfd/w49i-work/f729-planar-periodic-sliding-case-scratch`.

## The item

The acceptance of F-729 (read from `docs/roadmap.json` by a script), unchanged:

> a case file runs a planar slider against a stator of the same period beyond one period (PeriodicSlidingInterface::mesh_turned on a planar pair) through [mesh.sliding] with a periodic channel rotor-stator generator; the wall conditions of the slider's walls in its image; a uniform flow kept to 1e-10 on every step including the re-imaging steps and a through-flow checked against a registered reference; defaults bit-identical. Every limit not stated here is registered in the ADR before the run.

Clauses: **a1** a case file runs a planar slider against a stator of the same period beyond one period, through
`PeriodicSlidingInterface::mesh_turned` on a planar pair, through `[mesh.sliding]`, with a periodic channel rotor-stator
generator; **a2** the wall conditions of the slider's walls in its image; **a3** a uniform flow kept to `1e-10` on every
step including the re-imaging steps; **a4** a through-flow checked against a registered reference; **a5** defaults
bit-identical.

The lead's decision of 2026-12-04 (in the brief): F-729 is todo, the follow-up proposed by
[ADR 0646](0646-f711-registration-periodic-sector-sliding-in-the-case-tree.md) (F-711) question Q3 / Q4, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, before any other work. ADR 0646 in full. ADR 0634 (F-704)
at its planar rows P1 to P10, PN1, PN2, PN2c and their results (the table of checks and addendum results). The F-729 and
F-711 entries of `docs/roadmap.json` (by a script). `docs/process/tolerances.md` in full.

Code, on 5099686e: `crates/rcfd-api/src/sim/sliding.rs` in full (the schema of `[mesh.sliding]`, `check`, `Pair`,
`new_sliding`, the classification D4 / D4s, `SlidingRun::step`, `step_sector`); `crates/rcfd-api/src/sim.rs` at `get_*`
(lines 73 to 98), `check_mesh_options` (425 to 490), `cylindrical_interface_mesh` and `cylindrical_interface_blocks` (493
to 594), the sector helpers (596 to 685), `build_untransformed_mesh` (741 to 900, the arms `box_2d`, `channel_2d`,
`channel_2d_interface`), the step's match arm of `[mesh.sliding]` (4428 to 4470) and the accessors (3029 to 3045);
`crates/rcfd-api/src/schema.rs` at the table `mesh` (66 to 200); `crates/rcfd-mesh/src/sliding_periodic.rs` lines 1 to
240 and 590 to 1060 (`Periodicity`, `join_non_conformal_periodic`'s planar chart, `PeriodicSlidingInterface::planar`,
`mesh_at`, `reduce`, `mesh_turned`, `PeriodicSlidingMesh`, `is_rotor_face`, `wrap_rotation`, `rotor_swept_volumes`, the
test pair PP); `crates/rcfd-fv/src/sliding_periodic.rs` lines 1 to 620 (`periodic_sliding_step`, `step_impl`: `reimage`
is `None` for a translation; `periodic_rotor_wall_conditions`, which refuses a planar pair);
`crates/rcfd-fv/src/pimple/moving.rs` at `step_sliding_periodic` (315 to 345); `crates/rcfd-mesh/src/gen.rs` at
`box_2d`, `box_2d_graded`, `box_2d_coords`, `rectilinear_2d` (255 to 390) and `warp`; `crates/rcfd-api/src/refine.rs`
lines 1 to 45; `crates/rcfd-api/src/mesh_preview.rs` at `other_generator_cells` and `run_mesh` (125 to 200, 700 to 712);
`crates/rcfd-api/src/feature_catalogue.rs` at the need of `sliding` (36 to 45); `crates/rcfd-api/src/mesh_transform.rs`
at `rotation` and `apply`; `crates/rcfd-core/src/settings.rs` at `content_hash` and `get`;
`apps/studio-web/scripts/write-capabilities.mjs` (head) and `tests/unit/capabilities.spec.ts` (what it compares).

The existing tests that pin the flow case schema, the case hashes, `[mesh.sliding]`, the rotor-stator generators or the
Studio inventory (rule 2), read at what they pin:

- `crates/rcfd-api/tests/sliding_case_f303.rs`: K0 / L0 (no table: no `/mesh/sliding`, `to_toml` without `sliding`; the
  defaults of an empty table), E1 (refusals: `annulus_3d` with the table, located at `mesh.generator`), the test texts.
- `crates/rcfd-api/tests/sliding_sector_case_f711.rs` (the set-ups, the tree and library loops, K3, E1s) and
  `crates/rcfd-cli/tests/sliding_sector_case_f711.rs` and `sliding_case_f303.rs` (C1, C2: `annulus_3d` refused by
  `rcfd validate` naming `mesh.sliding`).
- `crates/rcfd-api/tests/native_mesh_f1087.rs` R1: iterates the values of `mesh.generator` and requires **16** of them.
  A new value of the enumeration would fail it; this design adds none (Q1 below).
- `crates/rcfd-api/tests/case_hashes_w48u.rs` (with its record `tests/fixtures/case_hashes_6867e40.txt`): the settings
  hash, `to_toml` and `to_json_string` of every case file and docs TOML block; none holds `[mesh.sliding]` (searched).
  The settings data of a case holds the defaults of the fields of every table it writes, so new fields directly in
  `[mesh.sliding]` would change the text written for every case with that table; this design puts the new keys in an
  optional sub-table, absent unless written (as F-730's `[mesh.sliding.coincidences]`).
- `crates/rcfd-api/tests/case_schema_page.rs`: P1 (every table of the schema named on `docs/case-schema.md`), P2 (every
  dotted key there resolves). The new table `mesh.sliding.planar` is named on the page in this work.
- `crates/rcfd-api/tests/schema_defaults_f834.rs` (every leaf's default valid of its kind), `ui_metadata_adr0730.rs` (T3
  reports schema paths without an entry; not gated), `physics_schema.rs`, `rules_w19c.rs`, `case_facts_adr0737.rs`,
  `case_facts_estimate_adr0812.rs`, `case_facts_estimate_files_adr0844.rs` (fixed lists of generators, `box_2d` among the
  counted ones), `crates/rcfd-mcp/tests/list_features_f1026.rs` (the need of `sliding` contains "interface pair").
- `crates/rcfd-api/tests/f616_superelement_case_default_bits.rs` S1 is the digest of the **solid** case schema; it does
  not read the flow schema.
- The Studio inventory `apps/studio-web/capabilities/inventory.json` (rows `case:<path>` of every schema leaf, the
  `counts`) and `docs/studio-coverage.md`, checked by `tests/unit/capabilities.spec.ts` (`npm test`, not run here): two
  new leaves add two rows (S2).

The expected edits of goldens and existing tests: **none on the branch.** The Studio inventory and its report gain two
rows and two counts (an additive edit, measured on a scratch copy by S2, brought by the lead at the merge). No other
existing test is expected to change; D2 runs them unedited.

No published source is used. The method is ADR 0629's periodic join and step and ADR 0634's re-imaging, as built; the
two references of the checks (plane Couette flow and Couette flow between porous plates) are derived below from the
Navier-Stokes equations; no vendor code, text or install was used.

## What the code read shows

1. The library has every part of the planar loop: `PeriodicSlidingInterface::planar(rotor, rotor_patch, stator,
   stator_patch, period, tol)`, `mesh_turned(turned >= 0)` (image `k`, offset reduced to `[0, |period|)`),
   `periodic_sliding_step` (on a re-imaging step the rotor's swept volumes are taken from the old offset less one period;
   `reimage` is `None` for a translation: a translation turns no vector, ADR 0634 R2) and `step_sliding_periodic`. ADR
   0634 ran it on the pair PP (a slider of 20 x 8 cells over `y` in `[0.5, 1]` against a stator of 16 x 8 over `[0,
   0.5]`, period 1 in `x`) over three periods: a through-flow (P1 to P7) and a uniform flow (P8: `8.71e-15`, `8.24e-13`).
2. The tree path (`sim/sliding.rs`) accepts two generators, the full annulus and the sector. `check` refuses every other
   generator with a fixed message, refuses `[mesh.sliding.coincidences]` off the sector, and a negative angular
   velocity on the sector. `periodic_rotor_wall_conditions` refuses a planar pair, and its refusal is checked by
   ADR 0646 W4p; it is not changed here.
3. `box_2d` with `periodic_x = true` is the periodic channel of the tree: patches `xmin` / `xmax` (a translational cyclic
   pair), `ymin`, `ymax` (walls) and `frontAndBack` (empty), one cell of thickness `lx / nx` in `z`. Its cells are those of
   `box_2d_coords` on uniform lines.
4. The classification D4 of `new_sliding` takes every patch with a rotor face; on a 2D pair the patch `frontAndBack`
   (kind `Empty`) holds rotor faces and would be read as a wall. The planar path must skip it.
5. `mesh.generator` is an enumeration of 16 values, pinned by `native_mesh_f1087` R1 (read above).

## Design (derived; additive)

**G1p. The periodic channel rotor-stator pair.** With `[mesh.sliding]` on `mesh.generator = "box_2d"` the periodic
channel `[0, lx] x [0, ly]` (`periodic_x = true`, required) is cut at `y = ly / 2` into a **slider** (the upper half, `nx`
x `ny / 2` cells, `ny` even, cell zone `rotor`, the first cells) and a **stator** (the lower half, `stator_nx` x `ny / 2`
cells, `stator_nx = 0` meaning `nx`), both of the period `lx` in `x` and of the thickness `lx / nx` of `box_2d`, built as
`box_2d_coords` on the uniform lines of `gen::axis_coords` (the slider's `y` lines `ly / 2 + ` those of the stator), each
with its cyclic pair `xmin` / `xmax`, and joined by `PeriodicSlidingInterface::planar(slider, "ymin", stator, "ymax", [lx,
0, 0], 1e-8)`. The joined mesh keeps the names of `box_2d` (`xmin`, `xmax` merged, `ymin` = the stator's bottom, `ymax` =
the slider's top, `frontAndBack`) and adds the wrap pair `sliding_wrap_a` / `sliding_wrap_b`. ADR 0112's pre-flight (`<= 70
deg` on the direct interface faces) applies at the start and on every step, located at `mesh.ny`. Without
`[mesh.sliding]` a `box_2d` case is not touched (read 5: a new generator value would fail an existing test; Q1).

**G2p. The keys.** A new optional sub-table `[mesh.sliding.planar]` (absent unless written, so no existing case's data
changes): `slide_velocity` (m/s, `>= 0`, default 0: the slider's velocity along `+x`, the offset after the time `t` is
`slide_velocity t`) and `stator_nx` (integer, default 0 = `mesh.nx`). The keys `rotor_walls` of `[mesh.sliding]` keep their
meaning (`"rotating"`: the slider's no-slip walls move with it; `"rest"`). Static checks (`check`, `rcfd validate`), only
when `[mesh.sliding]` is written: with `box_2d`, `mesh.periodic_x = true`, `mesh.periodic_y = false`, `mesh.grading = 1`,
`mesh.wall_layers = 0`, `mesh.ny` even, `mesh.sliding.angular_velocity = 0`, no `[mesh.sliding.coincidences]`, each a
located error at its key; with any other generator, `[mesh.sliding.planar]` written is a located error at
`mesh.sliding.planar`. The existing refusal of another generator gains `box_2d` as accepted; its message text is
unchanged, and the coincidence refusal is unchanged for every generator but `box_2d` (which gets its own message).

**P1p. The loop** (ADR 0634's turned loop with a translation): before step `n + 1`, with the solver at the time `t`,
`turned = slide_velocity (t + dt)`; `new = mesh_turned(turned)` with the zone; the pre-flight; `st =
periodic_sliding_step(&s.geom, &cur, &new, &s.phi, &s.u.values, dt)`; the wall conditions (P2p) when the slider has walls;
`s.step_sliding_periodic(dt, st, dpdn)`; `cur = new`. A new arm `Pair::Planar` and a new function `step_planar`; the arms
of the annulus and the sector are not changed. Monitors: `sliding_offset` (the turned offset, in place of
`sliding_angle`), `sliding_interface_flux` (the direct faces and the rotor copies of the wrap pairs), `sliding_gcl`,
`sliding_non_orthogonality`, `sliding_image`. `Simulation::sliding_interface_faces` and `sliding_wrap_pairs` answer for
the planar pair. The record of a step gains a field `planar` (false on the other two paths, whose pushes are the same calls).

**P2p. The wall conditions of the slider in its image** (new library function
`rcfd_fv::sliding_periodic::planar_slider_wall_conditions(u, step, old_geom, new, patches, speed_w, dt)`, beside
`periodic_rotor_wall_conditions`, which is not changed). Derivation: a wall translating rigidly at `w e` (`e` the unit
period vector) has the velocity `w e` at every point. The slider at the turned offset `r + k P` is shown at the reduced
offset `r`, moved back by `k P`; a field periodic under the translation by `P e` takes at the shown point the value of the
laboratory field at the image point, `v(x) = v(x + k P e)`, and the rigid velocity is the same vector there, so the
slider's wall value in its image is `w e`. On a re-imaging step the old value needs no transformation: the period map's
linear part is the identity (ADR 0634 R2 transforms vectors by the linear part; `reimage` is `None`). Per face, as ADR
0637 D4: `u_b = (w e)_t + n_f m_f / abs(S_f)` with `w = speed_w` on a slider face (`new.is_rotor_face`) and `0` on a stator
face of the same patch, and `dp/dn = -n . (u_b,new - u_b,old) / dt`. A face translating in its own plane sweeps `S . d = 0`
(ADR 0634 P10), so on the slider's top wall `u_b = w e` to rounding. A sector pair is refused (its walls are
`periodic_rotor_wall_conditions`'s).

**D4p. The classification on the planar pair:** as ADR 0637 D4, skipping `Cyclic` patches (ADR 0646 D4s) and, on the
planar pair only, `Empty` patches (read 4). Every uniform vector is periodic under a translation, so a non-zero fixed value
on a patch with slider faces is kept as written (no axial rule). The refusals of ADR 0637 D5 apply unchanged.

**D6p. What a case without the planar pair runs.** A case without `[mesh.sliding]` never reaches the new code. A case with
`[mesh.sliding]` on the two annulus generators reaches the same calls: the only edits on its path are one more generator
compared with in `check` (false for it), the new refusal of `[mesh.sliding.planar]` (absent), the coincidence condition
gaining `generator != "box_2d"` (true for it), the classification's `Empty` skip gated by the planar pair, the monitor
name chosen by `planar` (false) and the field `planar: false` of its record.

## The references (derived)

- **CW, plane Couette flow.** Between a wall at rest at `y = 0` and a wall moving at `V` along `x` at `y = ly`, steady and
  independent of `x`: continuity gives `dv/dy = 0`, so `v = 0` (both walls impermeable); the `x` momentum equation reduces
  to `nu u'' = dp/dx` and the `y` equation to `dp/dy = 0`; with `dp/dx = 0` (periodic, no driving), `u = V y / ly`, `p`
  uniform. A linear field is interpolated exactly to every face of this mesh (the interface faces lie at `y = ly / 2`,
  midway between the two layers of cell centres, which have the same height `ly / ny`), so the face values, the Gauss
  gradients and the two-point diffusion fluxes are exact and `u = V y / ly` is the discrete steady solution; the
  one-dimensional finite-volume model of `arith.py` (central convection, two-point diffusion, half-cell wall gradient)
  gives it to `5.6e-16 V`.
- **TF, Couette flow between porous plates (the through-flow).** The same walls with a uniform normal velocity `v0` in
  through `y = 0` and out through `y = ly`: continuity with `du/dx = 0` gives `v = v0`; the `x` equation `v0 u' = nu u''`
  gives `u = A + B exp(v0 y / nu)`; with `u(0) = 0`, `u(ly) = V`: `u = V (exp(Re y / ly) - 1) / (exp(Re) - 1)`, `Re = v0 ly /
  nu`; the `y` equation gives `p` uniform. The flow crosses the sliding interface at every point of it. This closed form is
  exact for the continuum only: the model of `arith2.py` gives the discrete steady field within `1.37e-4 V` of it at `Re =
  0.25` (largest in the outflow wall cell, first order there), and an implicit Euler run of 420 steps from the closed form
  stays within `1.35e-4 V` (at `Re = 1`: `7.5e-4 V`, too near the row's `1e-3`, so `Re = 0.25` is taken). The closed form
  differs from the plain Couette profile by `3.1e-2 V` at `Re = 0.25`.

## Set-ups

Mesh **PC**: `[mesh] generator = "box_2d"`, `nx = 20`, `ny = 16`, `lx = 1`, `ly = 1`, `periodic_x = true`;
`[mesh.sliding.planar] slide_velocity = 1`, `stator_nx = 16` (the pair PP of ADR 0629 / 0634: slider 160 cells, stator 128,
288 in all, thickness 0.05). Solver as ADR 0646 TS: `piso`, central, 6 non-orthogonal correctors, Euler,
`momentum_rel_tol = 1e-13`, `pressure_rel_tol = 1e-13`, `pressure_abs_tol = 1e-16`, 5000 iterations each, **`dt = 0.00493`**
(ADR 0634's planar step), `[physics] nu = 0.1`, 420 steps (2.07 periods).

Arithmetic (`arith.py`): the re-imaging steps are **203** and **406** (`203 dt = 1.00079`, `406 dt = 2.00158`); slider
nodes at `i / 20 + d` meet stator nodes at `j / 16` when `d` is a multiple of `1 / 80`; over 420 steps the offset comes no
closer than `1.0e-5` (step 393) to one, so every step has `20 + 16 = 36` interface pieces (direct faces and wrap pairs) and
at least one wrap pair; at offset 0 the nodes meet at 0, 1/4, 1/2, 3/4: 32 direct faces and no wrap pair. The largest
angle between a piece's centre-to-centre vector and its normal is `41.98 deg` over the steps (`34.99` at offset 0). Mesh
Courant number `V dt / (lx / nx) = 0.099`.

- **US** (a3): `[initial] velocity = [0.3, 0.5, 0]`; `ymin`, `ymax` `velocity = "fixed"`, `velocity_value = [0.3, 0.5,
  0]` (`ymax` holds slider faces: a non-zero value kept as written); `rotor_walls` default; 420 steps.
- **CW** (a2): `[initial] velocity_expression_x = "1 [m/s] * y / 1 [m]"`, `velocity_expression_y = "0 [m/s]"`; `ymin`,
  `ymax` `velocity = "fixed"` (value 0: `ymax` is the slider's wall); `rotor_walls = "rotating"`; 420 steps. **CWN**: CW
  with `rotor_walls = "rest"`.
- **TF** (a4): `V = 1`, `v0 = 0.025`, `nu = 0.1` (`Re = 0.25`); `[initial] velocity_expression_x = "1 [m/s] *
  (exp(0.25 * y / 1 [m]) - 1) / (exp(0.25) - 1)"`, `velocity_expression_y = "0.025 [m/s]"`; `ymin` fixed `[0, 0.025,
  0]`, `ymax` fixed `[1, 0.025, 0]` (the slider's top at its speed with the outflow, as written); 420 steps.
- **FL1**, **FL2** (the tree loop against the library loop): CW and TF with the perturbation of the stream function
  `psi = C sin(2 pi x) y^2 (1 - y)^2`, `C = 0.5` m^2/s, added to the initial field (`u' = C sin(2 pi x) 2 y (1 - y) (1 - 2 y)`,
  `v' = -2 pi C cos(2 pi x) y^2 (1 - y)^2`; zero on both walls, divergence-free), so that the field varies along the slide.
  Each with a library loop **FL1L** / **FL2L**: the solver of a Simulation of the same text (`pimple_solver_mut`, never
  stepped by the tree) advanced 420 steps by ADR 0634's turned loop written in the test with the library calls
  (`PeriodicSlidingInterface::planar` of the test's own `box_2d_coords` blocks, `mesh_turned` with the zone,
  `periodic_sliding_step`, `planar_slider_wall_conditions(.., ["ymax", "ymin"], 1, dt)` for FL1, none for FL2,
  `step_sliding_periodic`), `turned = 1 (t + dt)`.
- **CL** (the CLI): FL1 written to a temporary case file with `end_time = 1.1` and the reports `volume_average` of `ux` and
  `uy`, run by `rcfd run <case> --out <dir> --quiet`; the same text in process.
- **WP** (wall conditions, unit): the library pair of PC; a step without re-imaging from the offset `0.0123` to `0.0173`
  and a re-imaging step from `1 - 0.0025` to `1 + 0.0025` (`dt = 0.005`), the old state from `u = (x, -y, 0)` with the old
  boundary values `[1, 0, 0]` on `ymax` and `0` on `ymin` set on the old geometry.

## Checks

All in release, in the worktree, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=8`. "Every step" is
the largest value over the steps; each such measure is also printed over the two re-imaging steps alone, under the same
limit. Tests: `crates/rcfd-api/tests/sliding_planar_case_f729.rs` (ADR 1035, F-729): `k_the_pair_and_the_keys` (K1p, L0p,
K0p), `w_wall_conditions_of_the_slider_in_its_image` (W1p to W4p), `u_uniform_flow_over_two_periods` (U1p, U2p, C3p, X0p,
X1p), `cw_couette_flow_with_the_slider_wall` (CW1, CWN, C3p), `tf_through_flow_against_the_closed_form` (TF1, TF2, TFL,
C3p), `l_tree_loop_is_the_library_loop` (L1p, L2p), `e_refusals_are_located` (E1p, E2p);
`crates/rcfd-cli/tests/sliding_planar_case_f729.rs` (ADR 1035, F-729): `c1_planar_sliding_case_file_through_the_binary`
(C1p), `c2_validate_locates_the_negative_slide_velocity` (C2p).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1p | a1 | CL through `rcfd run`: exit 0; the last `sliding_offset` and `sliding_image` of `monitors.csv` against the in-process run, the offset `>= 1` and the image 1; the last `ux_mean`, `uy_mean` against the in-process run | exit 0; offset and image differences `<= 1e-12`; report differences `<= 1e-12` m/s absolute | the acceptance (a case file runs beyond one period); the tolerance table, same discrete problem by two routes (`1e-12` where only rounding separates them); ADR 0646 C1 | 0 (one binary, deterministic) | above 1e3 | code verification |
| C2p | a1 | `rcfd validate` of CL with `slide_velocity = -1` | exit 3, the message naming `mesh.sliding.planar.slide_velocity` | ADR 0646 C2 (located errors) | as stated | 1 | code verification |
| C3p | a1 | US, CW and TF: the steps at which `sliding_image` rises; the final `sliding_offset` | exactly `{203, 406}`; `>= 2` | the acceptance (beyond one period); arithmetic of the step | `{203, 406}`; 2.0706 | 1 | code verification |
| K1p | a1 | the tree's planar Simulation of US before its first step: 288 cells, zone `rotor` = cells 0 to 159; patch sizes `xmin` 16, `xmax` 16 (cyclic), `ymin` 16, `ymax` 20, `frontAndBack` 576, `sliding_wrap_a` 0, `sliding_wrap_b` 0; 32 direct interface faces, no wrap pair; the pre-flight | as stated; worst interface non-orthogonality `<= 70 deg` | the arithmetic above; ADR 0112 (the pre-flight's `70 deg`) | as stated; 35.0 deg | 2.0 | code verification |
| L0p | a1 | the same mesh against the library pair's `mesh_turned(0)` with the zone `rotor` | `content_hash` equal | the tolerance table, bit-identity | equal | 1 | code verification |
| L1p | a1, a2 | FL1 tree against FL1L after 420 steps: `max_c abs(u_tree - u_lib) / V`, `max_f abs(phi_tree - phi_lib) / (V max abs(S_f))` | `<= 1e-12` each | the tolerance table, same discrete problem by two routes; ADR 0646 L1s | 0 | above 1e3 | code verification |
| L2p | a1, a4 | FL2 tree against FL2L, as L1p | `<= 1e-12` each | as L1p | 0 | above 1e3 | code verification |
| W1p | a2 | WP, the step without re-imaging: `planar_slider_wall_conditions` on `["ymax", "ymin"]`, `speed_w = 1`: every `ymax` face value against `[1, 0, 0]`; every `dpdn` of both patches | values `<= 1e-12` absolute; `dpdn` `<= 1e-9` absolute | the tolerance table, closed form exact for the discrete problem (`1e-9`; rounding of `m_f / abs(S_f)` only); ADR 0646 W1p | `1e-15`; `1e-13` | above 1e3 | code verification |
| W2p | a2 | WP, the re-imaging step (image 0 to 1): as W1p, and the step's `reimage` is `None` | as W1p | as W1p; ADR 0634 R2 | as W1p | above 1e3 | code verification |
| W3p | a2 | WP, both steps: every `ymin` (stator) face gets `[0, 0, 0]` | exact | ADR 0637 D4 (stator faces at rest) | exact | 1 | code verification |
| W4p | a2 | the function with a sector pair, and with a mesh that is not the step's | `Err` each | ADR 0646 W4p | `Err` | 1 | code verification |
| CW1 | a2 | CW, every step `max_c abs(u_c - (V y_c / ly, 0, 0)) / V` and `max_c abs(p_c - pbar) / V^2` (`pbar` the volume mean) | `<= 1e-9` each | the tolerance table, agreement with a closed form exact for the discrete problem (`1e-6` to `1e-9`) | `1e-12` | 1e3 | code verification |
| CWN | a2 (control of CW1) | CWN, CW1's velocity measure | `>= 1e-2` | the tolerance table (a negative control states its limit the other way, from the row of its check) | 0.96 (first step 0.18) | 96 | code verification |
| U1p | a3 | US, every step `max_c abs(u_c - U) / abs(U)` and `max_c abs(p_c - pbar) / abs(U)^2` | `<= 1e-10` each | the acceptance of F-729 | `1e-12` (ADR 0634 P8: `8.7e-15`, `8.2e-13`) | 100 | code verification |
| U2p | a3 | US, every step `sliding_gcl`, `continuity` and `abs(sliding_interface_flux + Q_in) / Q_in` (`Q_in` the inflow through `ymin`) | `<= 1e-12`, `<= 1e-9`, `<= 1e-10` | ADR 0634 P9 (its limits); the tolerance table, linear solver residual | `1.2e-14`, `7e-15`, `6e-15` (ADR 0634 P9) | 80 | code verification |
| X0p | a1 (set-up) | US, CW, TF: every step `sliding_non_orthogonality` | `<= 70 deg` | ADR 0112 | 42.0 deg | 1.7 | code verification |
| X1p | a1 (set-up) | US: every step the direct faces plus the wrap pairs number 36, with at least one wrap pair | as stated | the arithmetic above | as stated | 1 | code verification |
| TF1 | a4 | TF, every step `max_c abs(u_c - (u_TF(y_c), v0, 0)) / V` | `<= 1e-3` | the tolerance table, agreement with a closed form exact only for the continuum (`1e-3`) | `1.35e-4` | 7.4 | code verification |
| TF2 | a4 | TF, every step `continuity`, `sliding_gcl`, `abs(sliding_interface_flux + Q_in) / Q_in` | `<= 1e-9`, `<= 1e-12`, `<= 1e-10` | as U2p | as U2p | 80 | code verification |
| TFL | a4 (control of TF1) | TF, last step, `max_c abs(u_c - (V y_c / ly, v0, 0)) / V` (the plain Couette profile) | `>= 1e-2` | the tolerance table (a negative control, from the row of TF1) | `3.1e-2` | 3.1 | code verification |
| K0p | a5 | (i) a `box_2d` case without the table: no `/mesh/sliding` in the data, no `sliding` in `to_toml`; (ii) ADR 0646's sector case FS (with `[mesh.sliding]`, without `[mesh.sliding.planar]`): no `/mesh/sliding/planar` in the data, no `planar` in `to_toml` | as stated | rule 3 | as stated | 1 | unchanged default output |
| E1p | a1 | `Simulation::new` (after parse and semantic checks) of US with, one at a time: `periodic_x = false`; `ny = 15`; `periodic_y = true`; `grading = 2`; `wall_layers = 2`; `angular_velocity = 1`; `[mesh.sliding.coincidences] coupled = true`; `turbulence.model = "k_epsilon"`; and of ADR 0646's sector case FS with `[mesh.sliding.planar] slide_velocity = 1` | `Err` each, the message naming the key (or `mesh.sliding`) | ADR 0637 E1, ADR 0646 E1s (located errors) | as stated | 1 | code verification |
| E2p | a1 | US: `supports_restart()` | false | ADR 0637 E2 | false | 1 | code verification |
| D1 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` (shared files `sim.rs`, `sim/sliding.rs`) | pass, unedited | rule 3 | pass | 1 | unchanged default output |
| D2 | a5 | the named existing suites, unedited (commands 3 to 5 below) | 0 failed | rule 2, rule 3 | 0 failed | 1 | unchanged default output |
| S2 | a5 | the Studio inventory and its report regenerated (`node apps/studio-web/scripts/write-capabilities.mjs`) on a `git archive` copy of the head with the head's binaries, against the same on a copy of the base with the base's binaries | the diff only adds: the rows `case:mesh.sliding.planar.slide_velocity` (number) and `case:mesh.sliding.planar.stator_nx` (integer), the count `case_key` and the totals each `+2`; no line removed or changed otherwise | rule 3 (additive golden edit) | as stated | 1 | unchanged default output |
| S3 | a5 | `git diff --stat 5099686e <head>` | only the files of "Files" below | the brief (files owned) | as stated | 1 | unchanged default output |
| P1 | a5 | every committed `*.mutation.patch` of `crates/rcfd-api/tests` applies to the head (`git apply --check`) | all apply | rule 16 | all apply | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The registered run, made once, after the commits of the code, the tests, the page and the mutation patch:

0. `cargo clippy -p rcfd-api -p rcfd-fv -p rcfd-cli --release --all-targets -- -D warnings` and `python
   scripts/fmt_check.py rcfd-api rcfd-fv rcfd-cli` (rule 7; not checks of the table)
1. `cargo test -p rcfd-api --release --test sliding_planar_case_f729 -- --test-threads=2 --nocapture`
2. `cargo test -p rcfd-cli --release --test sliding_planar_case_f729 -- --nocapture`
3. `cargo test -p rcfd-api --release --lib` and `cargo test -p rcfd-fv --release --lib`
4. `cargo test -p rcfd-api --release --test baseline_hashes --test sliding_case_f303 --test sliding_coincidence_f710
   --test sliding_sector_case_f711 --test sliding_sector_coincidence_f730 --test symmetry_uniform_f712 --test
   case_hashes_w48u --test w48v_case_hashes --test case_schema_page --test schema_defaults_f834 --test ui_metadata_adr0730
   --test native_mesh_f1087 --test rules_w19c --test dynamic_mesh --test physics_schema`
5. `cargo test -p rcfd-fv --release --test sliding_periodic_f304 --test sliding_reimaging_f704` and `cargo test -p
   rcfd-cli --release --test sliding_case_f303 --test sliding_sector_case_f711`
6. S2 in the scratch folder (`cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` in each copy, then the
   script with `RCFD_BIN` the copy's `rcfd`; `git diff --no-index` of the two outputs); S3; P1.

After the addendum: `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
--start 1148 docs/roadmap/proposals/1035-F-729.json` and `python scripts/process_report.py --check`. Each is made once on
a given tree; an output already shown is not made again. No new test is expected above two minutes (288 cells, 420 steps;
the longest test, L, runs four simulations); none is ignored.

Files: `crates/rcfd-api/src/sim/sliding.rs` (G1p, G2p, P1p, D4p), `crates/rcfd-api/src/sim.rs` (the monitor name of the
step's match arm), `crates/rcfd-fv/src/sliding_periodic.rs` (the new function of P2p, nothing existing edited), the two
new test files and `crates/rcfd-api/tests/sliding_planar_case_f729.mutation.patch`, `docs/case-schema.md` and
`docs/dynamic-mesh.md` (the sliding paragraphs), this ADR, `docs/roadmap/proposals/1035-F-729.json`.

## Negative controls and planned mutations

Controls: CWN (the slider's wall at rest: CW1's measure sees the wall speed of the slider) and TFL (TF1's measure
distinguishes the through-flow's profile from the plain Couette profile, so TF1 does not hold by a measure that cannot see
the through-flow). The library loops of L1p and L2p are written in the test from the library calls, not taken from the
tree.

Mutations, each applied alone by an exact text replacement to one `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run and after
each restore; each mutant compiled before its run (a mutant that does not compile is not a run and is reported as such);
then `cargo test -p rcfd-api --release --target-dir <scratch>/target-mut --test sliding_planar_case_f729 --no-fail-fast
-- --test-threads=2 --nocapture` once. "Caught" means a test named fails.

| Id | Mutation | Reach | Must be caught by |
|---|---|---|---|
| MU1 (committed) | `planar_slider_wall_conditions`: the slider faces get the speed 0 (`if rotor { speed_w } else { 0.0 }` made `0.0`) | the slider's walls of a planar run with `rotor_walls = "rotating"` | CW1 (and W1p) |
| MU2 | the same function gives every face of the listed patches the slider's speed | the stator faces of the listed patches | W3p, CW1 |
| MU3 | `step_planar` keeps the old image (`new.image` set to `cur.image` before the step) | the re-imaging steps of every planar run | L1p, L2p, C3p |
| MU4 | `step_planar` does not keep the new mesh (`cur` not replaced) | every planar step from the second | U (the run refused), L1p |
| MU5 | the pair's stator built with `nx` in place of `stator_nx` | the planar pair with `stator_nx != nx` | K1p |
| MU6 | `step_planar` takes `turned = slide_velocity t` (without `+ dt`) | every planar step | L1p, L2p, C3p |
| MU7 | the classification does not skip `Empty` patches on the planar pair | `frontAndBack` read as a slider wall | CW (`Simulation::new` refused or CW1 missed) |

MU1 is committed as `crates/rcfd-api/tests/sliding_planar_case_f729.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release --target-dir target/mutation -p rcfd-api --test sliding_planar_case_f729
cw_couette_flow_with_the_slider_wall`. That test exists and is not ignored. Before the mutation runs the patch is checked
to apply to the head and the mutant to compile.

## Size

Size (agent): done; 0; 0; 2; 330000

(Expected done: every part of the loop is in the library and ran on this pair in ADR 0634; new are the pair's building
from the case, the keys, the dispatch and the wall function. No further registration; no heavy run (288 cells). Two
questions expected (Q1, Q2 below). Bytes read: the brief's 57782, the code and tests named above, parts of ADR 0634 and of
`process_report.py`, about 330000.)

## Decision rule

- **done** for F-729: C1p, C2p, C3p, K1p, L0p, L1p, L2p (a1); W1p to W4p, CW1 (a2); U1p, U2p (a3); TF1, TF2 (a4); K0p,
  D1, D2, S2, S3 (a5); E1p, E2p and P1 met in the one registered run, with no amendment of this registration; the set-up
  checks X0p, X1p held; the controls CWN and TFL held; each of MU1 to MU7 caught by a test it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 as a `*_known_miss`
  record with its limit, which needs an amendment), a row met only after an amendment, a row not run, a control not held,
  or a mutation not caught.
- **todo**: the tree cannot run the planar case past one period, or a default byte changed (D1, D2, K0p).

## What is not covered

- The pair is a 2D channel cut at `y = ly / 2` into two uniform halves (no grading, no inflation layers, `ny` even), the
  slide along `+x` only (forward, `slide_velocity >= 0`, ADR 0634's limit of `mesh_turned`); a slider below the stator, a
  3D channel, a slide along `z` are not offered.
- Node coincidences: the planar loop calls the base step; `[mesh.sliding.coincidences]` is refused on the planar pair (the
  base step keeps a uniform flow at coincidences, ADR 0640; the set-ups avoid them, X1p). A question of scope.
- The mesh preview, refine x2 and the case facts read a `box_2d` case by `nx` and `ny`: refine x2 does not double
  `stator_nx`, and the cell estimate of a `box_2d` case with the planar pair counts `nx ny` cells, not `(nx + stator_nx) ny
  / 2` (`mesh.preview` builds the run's mesh through `run_mesh`). The feature catalogue's need of `sliding` names the two
  annulus generators only. Changing them changes tool output of a default case: Q2.
- The Studio inventory is not regenerated on the branch (S2 measures it; the lead brings it at the merge).
- Everything F-303 refuses (ADR 0637 D5) and its limits.

## Open questions taken on the standing instruction

- **Q1. How the periodic channel rotor-stator generator reaches the tree.** (a) `[mesh.sliding]` on `box_2d` with
  `periodic_x = true` cuts the periodic channel into the slider and the stator, the new keys in the optional sub-table
  `[mesh.sliding.planar]` (taken: the brief keeps the schema edit to `[mesh.sliding]`; `native_mesh_f1087` R1 pins the
  16 values of `mesh.generator`, so a new value would fail an existing test; the sub-table leaves every existing case's
  data and text unchanged); (b) a new value of `mesh.generator` (an edit of `native_mesh_f1087` R1, an existing test, and a
  changed row of the Studio inventory: the maintainer's word); (c) the keys directly in `[mesh.sliding]` (every case with
  the table would write two more keys). Taken (a) on the maintainer's standing instruction of 2026-11-11 (take the
  recommendation).

## For the lead: roadmap entries

Written in the addendum after the run.

## Addendum 1: results (2026-12-05)

The registered run was made once, at the head `e306e60c` (`e306e60cb558c536a3e2b6314b0b7f03c958d95f`: the registration
`fc1d1552`, the code, tests and pages `d9d8bd3a`, the mutation patch `e306e60c`), with no amendment. Every command of
"Checks" exited 0. Before it, the two new test files were only compiled (`--no-run`); after the compile, and before any
run, the set-up US was made to leave `rotor_walls` unwritten (its default, as registered) and E1p's `angular_velocity`
case was written into `[mesh.sliding]` by that change.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1p | exit 0; differences `<= 1e-12`; offset `>= 1`, image 1 | exit 0; differences of offset, image, `ux_mean`, `uy_mean` 0, 0, 0, 0 (224 steps); offset 1.1, image 1 | met |
| C2p | exit 3 naming `mesh.sliding.planar.slide_velocity` | exit 3, `line 15: mesh.sliding.planar.slide_velocity: -1 outside [Some(0.0), None]` | met |
| C3p | `{203, 406}`; offset `>= 2` | US, CW, TF each `[203, 406]`, final offset 2.0706, image 2 | met |
| K1p | as stated; `<= 70 deg` | 288 cells, zone rotor 0 to 159, `xmin` 16, `xmax` 16 (cyclic), `ymin` 16, `ymax` 20, `frontAndBack` 576, wraps 0 / 0, 32 direct faces, no wrap pair; 34.99 deg | met |
| L0p | `content_hash` equal | `0x00561e835531ed78` both | met |
| L1p | `<= 1e-12` each | velocity 0, flux 0 (image 2) | met |
| L2p | `<= 1e-12` each | velocity 0, flux 0 (image 2) | met |
| W1p | `<= 1e-12`; `<= 1e-9` | 7.40e-15; 1.48e-12 | met |
| W2p | as W1p; `reimage` None | 7.40e-15; 1.48e-12; None (image 0 to 1) | met |
| W3p | exact | 0 of 16 faces not zero, both steps | met |
| W4p | `Err` each | `Err` each | met |
| CW1 | `<= 1e-9` each | velocity 9.77e-15 (re-imaging steps 5.92e-15); pressure 0 | met |
| CWN | `>= 1e-2` | 0.9605 | met (control held) |
| U1p | `<= 1e-10` each | velocity 1.17e-14 (re-imaging 6.22e-15); pressure 0 | met |
| U2p | `<= 1e-12`, `<= 1e-9`, `<= 1e-10` | GCL 1.17e-14 (re-imaging 9.15e-15); continuity 3.14e-15; net interface flux 1.80e-15 | met |
| X0p | `<= 70 deg` | 41.98 deg (re-imaging 41.58) in US, CW, TF | met |
| X1p | 36 pieces, a wrap pair each step | 0 steps off 36; 0 steps without a wrap pair | met |
| TF1 | `<= 1e-3` | 1.348e-4 (re-imaging 1.347e-4) | met |
| TF2 | `<= 1e-9`, `<= 1e-12`, `<= 1e-10` | continuity 1.69e-14; GCL 1.17e-14; net interface flux 4.55e-14 | met |
| TFL | `>= 1e-2` | 3.127e-2 | met (control held) |
| K0p | as stated | both parts true | met |
| E1p | `Err` naming the key | 9 of 9 refused, each naming its key | met |
| E2p | false | false | met |
| D1 | pass, unedited | `baseline_hashes` 3 passed, 0 failed, 1 ignored | met |
| D2 | 0 failed | command 4: 15 files, 0 failed; command 5: 4 files, 0 failed; `--lib` rcfd-api 160 passed, rcfd-fv 116 passed | met |
| S2 | only the two rows and the counts `+2` | `inventory.json`: the two rows (number, integer), `case_key` 951 to 953, `total` 1386 to 1388, nothing else; `studio-coverage.md`: the same counts, and the `mesh` case-key count of the by-section line 105 to 107 | met (see deviation 3) |
| S3 | the listed files | 9 files at `e306e60c`, all listed (the proposal file is added in this commit) | met |
| P1 | all apply | 58 of 58 | met |

fmt (`scripts/fmt_check.py rcfd-api rcfd-fv rcfd-cli`) and clippy (`-D warnings`, the three crates, all targets): exit 0
each. The rcfd-api test file ran in 9.0 s and the rcfd-cli one in 4.3 s.

Mutations (each on the `git archive` copy of `e306e60c`, compiled, run once, restored clean):

| Id | Caught by (failed tests and checks) |
|---|---|
| MU1 (committed) | CW1 (0.9605), W1p and W2p (`ymax` values 1.0) |
| MU2 | W3p (16 of 16 stator faces moved), L1p (0.96); CW1 did not catch it (CW's walls list holds `ymax` only, which has no stator face) |
| MU3 | C3p (no re-imaging step in US, CW, TF), L1p (8.7e-7), L2p (8.8e-7) |
| MU4 | the US, CW and TF runs refused at step 2 (the old geometry is not that of the old mesh), L1p |
| MU5 | K1p (320 cells, 20 direct faces), L0p, X1p, L1p |
| MU6 | C3p (`[204, 407]`), L1p (6.2e-8), L2p (flux 1.6e-3) |
| MU7 | CW (`Simulation::new` refused: `frontAndBack` read as a slider wall), and every tree test |

Each mutation was caught by a test the registration names for it.

Deviations:

1. The mutation driver stopped once before MU4 was applied: its text anchor for MU4 matched the sector step as well (two
   places). The anchor was then made unique (the line before it, holding `planar_slider_wall_conditions`); the mutation is
   the one registered. MU4 had not run before; no mutant ran twice.
2. W4p's second set-up passes the sector pair's mesh as the mesh that is not the step's, so the function refuses it at its
   sector check before its mesh check; the mesh check itself is not exercised. E1p's turbulence case is refused by the
   existing check of k-epsilon with `piso` at parse, before the sliding refusal of a turbulence model. Both are met as
   registered.
3. S2: the report's by-section line is a count of case keys (the `mesh` section's); I read it as part of "the count
   `case_key`". The additive edit for the lead to bring at the merge: the two rows of `inventory.json` and the counts of
   `docs/studio-coverage.md` shown above.

Not run: `npm test` of `apps/studio-web` (rule 7: not touched on the branch).

Size (actual): done; 0; 0; 2; 420000

Decision by the registered rule: **done**. Every row met in the one registered run with no amendment, the controls held,
the defaults are bit-identical (D1, D2, K0p; S2 only adds) and each of MU1 to MU7 was caught by a test it must be caught by.

### Open questions for the maintainer

- **Q2. The mesh tools and the case facts for the planar pair.** The mesh preview, refine x2, the case facts' cell
  estimate and the feature catalogue's need of `sliding` read a `box_2d` case by `nx` and `ny` and name the two annulus
  generators. Options: (a) leave them as they are and say so on the case page (no output changes); (b) a follow-up item
  that teaches them the planar pair (refine doubles `stator_nx`, the estimate counts `(nx + stator_nx) ny / 2`, the
  catalogue names `box_2d`), which changes the output of these tools for cases with the planar pair only. Recommendation:
  (b), registered as a new item, since only cases that ask for the pair would change.
- **Q3. Node coincidences on the planar pair.** `[mesh.sliding.coincidences]` is refused on the planar pair; the base step
  keeps a uniform flow at coincidences (ADR 0640). Options: (a) keep the refusal; (b) a follow-up that couples the parts
  of the planar interface graph as ADR 0654 does on the sector. Recommendation: (a), until a planar case needs it.

### For the lead: roadmap entries

> Status of F-729: done.

> Note: ADR 1035, 2026-12-05, done: [mesh.sliding] on box_2d with periodic_x = true and the optional [mesh.sliding.planar] (slide_velocity, stator_nx) runs a planar slider against a stator of the same period beyond one period through PeriodicSlidingInterface::mesh_turned, with the slider's walls in its image (planar_slider_wall_conditions); a uniform flow held to 1.2e-14, plane Couette to 9.8e-15 and the porous-plate through-flow to 1.35e-4 of its closed form over 2.07 periods, the tree equal to the library loop, rcfd run equal to the in-process run; baseline_hashes and the named suites unchanged, the Studio inventory gains two rows; MU1 to MU7 caught (MU1 committed).
