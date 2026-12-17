# ADR 1155: F-1203 registration: a swirl report over a named cell zone and a radial through-flow on the sliding annulus

Status: **REGISTERED 2026-12-16, written before any code of F-1203 and before any run of its checks.** What was done before
this text: reading (below), and the download of the base gate run's artifacts (run 49646095945) to the scratch folder,
with a script that lists their failed tests. No code is written in the worktree and no check of this registration was run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1203-swirl-check-in-case-tree.md` ([the brief](briefs/f1203-swirl-check-in-case-tree.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1203-swirl-check-in-case-tree`,
at the brief's commit 4ef80ad17, the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f1203-swirl-check-in-case-tree-scratch`.

Size (agent): done; 0; 0; 2; 200000

## The item

The acceptance of F-1203 (read from `docs/roadmap.json` by a script; deps F-250, F-303; status todo), unchanged:

> Every limit not stated here is registered in the ADR before the run. A report swirl_max over a named cell zone, and a radial through-flow case on the annulus rotor-stator generator (inlet on the rotor's inner wall), give through the tree the swirl of ADR 1123's SW within 1e-12 relative of the library run, at most 1e-2 U_in, and at least 1e-1 U_in with the rotor mesh flux dropped; a case without the report keeps its bits and its case hash.

Clauses: **c1** a report `swirl_max` over a named cell zone; **c2** a radial through-flow case on the annulus rotor-stator
generator with its inlet on the rotor's inner wall; **c3** through the tree, the swirl of ADR 1123's SW within `1e-12`
relative of the library run; **c4** that swirl at most `1e-2 U_in`; **c5** at least `1e-1 U_in` with the rotor mesh flux
dropped; **c6** a case without the report keeps its bits and its case hash. The brief gives this work the whole item.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The F-1203, F-250, F-303 and F-1199
entries of `docs/roadmap.json` (by a script). [ADR 1123](1123-f250-registration-planar-sliding-and-a-swirl-check-that-sees-the-rotor-mesh-flux.md)
in full with its amendment and addendum: D1 to D4 (the function `swirl_max`, why the swirl sees the rotor mesh flux, the
bound of the correct run), the set-ups SW, SWN and FC, the checks W0 to W3, M1, M2, X0, the mutations and the results (SW
`6.175e-4`, SWN `2.185e-1`, rotor and stator parts). In the code at B: `crates/rcfd-fv/src/sliding_check.rs` (whole),
`crates/rcfd-fv/tests/sliding_flux_check_f250.rs` (whole: SW's loop, its inlet, `drop_rotor_flux`), `crates/rcfd-api/src/sim/sliding.rs`
(whole: the schema of `[mesh.sliding]`, `check`, `new_sliding`, the walls of D4, `SlidingRun::step`),
`crates/rcfd-api/tests/sliding_case_f303.rs` (whole: the tree's set-up TP, `run_tree`, `library_loop`, L1 and L2, E1),
in `crates/rcfd-api/src/sim.rs` the report kinds and `ReportDef::from_case` (lines 1022 to 1173), the patch check of the
reports (1946 to 1974), `eval_report` (5057 to 5254), the sliding branch of the step (4459 to 4500), `sliding_blocks`
(674), `Engine::Transient` (2251); the report schema in `crates/rcfd-api/src/schema.rs` (1288 to 1480) and the boundary schema
(507 to 620); `report_dimension` and `report_symbols` of `crates/rcfd-api/src/exprs.rs`; `Schema::optional`,
`content_hash` and `hash_view` of `crates/rcfd-core/src/settings.rs`; `PimpleSolver::new` and `reinitialise` of
`crates/rcfd-fv/src/pimple.rs`; `Mesh::cell_zone` and `Zone`; `cylinder_ogrid`'s patches; the tests
`crates/rcfd-api/tests/case_hashes_w48u.rs` (whole), `case_schema_page.rs` (whole), `ui_metadata_adr0730.rs` (the
asserts); the rows `case:reports.*` and `case:mesh.sliding.*` of `apps/studio-web/capabilities/inventory.json`; the
sliding and report paragraphs of [the case-schema page](../case-schema.md); [the tolerance table](../process/tolerances.md);
`.github/workflows/gate.yml` (outline); `scripts/process_report.py` (the registration lint); the proposal
`docs/roadmap/proposals/1138-F-1189.json` (form 1). Bytes read: about 200 000.

What the reading shows, before any code:

1. **The tree has no radial inlet.** On a patch that holds rotor faces, `[mesh.sliding]` keeps `fixed` (uniform),
   `symmetry` and `zero_gradient` and refuses expression boundary values (`new_sliding`, D4 of ADR 0637). A fixed uniform
   value cannot be `U_in r_hat`, and a value set once would turn wrong as the rotor turns: SW sets the inlet values at the
   new face centres of every step (`inlet(&st.geom)` after `sliding_step`). So c2 needs an opt-in inlet, refreshed in the
   tree's step at the same place.
2. **SW's start includes the inlet.** SW builds `PimpleSolver::new` with the inlet already on the velocity, so the start
   flux holds the inflow. The tree builds its solver in `Simulation::from_geometry` with the patch's case value;
   `PimpleSolver::reinitialise(u, p, None, 0)` rebuilds the flux from the velocity and its conditions "as `new` does".
3. **A new report field would change the bits of every case with reports.** A present object's data holds all its fields
   with their defaults, and `Case::to_toml` writes them; `case_hashes_w48u` compares the written bytes of every case file
   of the repository with its record. An optional object (`Schema::optional`, ADR 0155) stays out of the data until a value
   inside it is set, so neither the written bytes nor the hash of a case change. The zone of the report and the inlet are
   therefore optional tables, and the report kind is a new value of the existing enumeration `reports.*.type` (a value the
   data of no existing case holds).
4. **The tree's pair is not ADR 1123's mesh.** ADR 1123's SW runs on `cylinder_ogrid` blocks (patches `cylinder`,
   `farfield`, `frontAndBack` empty); the generator `annulus_3d_cylindrical_interface` builds `annulus_3d` blocks of the
   same counts and radii (144 x 8 on `1 <= r <= 1.5`, 120 x 8 on `1.5 <= r <= 2`, patches `inner`, `outer`, `zmin`,
   `zmax`, cell zone `rotor`). "The library run" of c3 is therefore SW's loop on the tree's own set-up (below), as ADR
   0637's L1 compared the tree with the library loop; ADR 1123's numbers are printed beside it for comparison, with no limit.
5. **The base run.** Task 4 of the brief names run 49646095945 at c7260ba40 (the latest completed scheduled gate of main,
   49802544622, is at the same commit). Its failed tests, by the script `failed.py` in the scratch folder over its four
   `test.log` files: `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
   `z3c_solid_files_accepted_and_no_violation` (in two binaries): three names.

## Design (derived)

**D1. The report (c1).** A new value `swirl_max` of `reports.<n>.type` and a new optional table `[reports.<n>.swirl]` with
one key `zone` (string, default `""`). The value is `rcfd_fv::sliding_check::swirl_max` (ADR 1123 D1) of the current
velocity over the cells of the cell zone `zone` of the current mesh (`""`: every cell), about the axis `direction` through
`origin` (the report's existing keys, as for a moment); its dimension is a velocity (`report_dimension`). A zone the mesh
lacks is refused at `Simulation::new` with the path `reports.<n>.swirl.zone`, as a missing patch is. New items:
`ReportKind::SwirlMax` and the field `ReportDef::zone`.

**D2. The radial inlet (c2).** A new optional table `[mesh.sliding.radial_inlet]` with one key `velocity` (m/s, default
0): on the full annulus `annulus_3d_cylindrical_interface` the patch `inner` (the rotor's inner wall `r = r_in`, rotor faces
only) is an inlet of velocity `velocity r_hat(x_f)`, `r_hat` the unit vector of `(x_f, y_f, 0)` at the face centre `x_f`;
it is set before the solver's start (D3) and again at the new face centres in every step, after `sliding_step` and before
`step_sliding`, as SW does. `boundaries.inner.velocity` must be `fixed` (its value is replaced); `inner` is then not a
rotor wall. The table on the sector or the planar pair is refused at `mesh.sliding.radial_inlet`; a condition other than
`fixed` on `inner` is refused at `boundaries.inner.velocity`. With `velocity = 1` the values are SW's `xhat(cf)` bit for bit
(the scaling by 1 is exact).

**D3. The start.** With the table, `new_sliding` sets the inlet on the solver's velocity and calls
`PimpleSolver::reinitialise(u, p, None, 0.0)` (read 2), so the start flux holds the inflow as SW's `new` does.

**D4. Why the tree's swirl equals the library's (c3).** The tree's step is ADR 0216's loop SL (ADR 0637 L1, met); with D2
it sets the inlet at SW's place with SW's values, so the tree run and the library loop on the same solver perform the same
floating-point operations; the report calls the same function on the same arrays. Only rounding could separate them, and
none is expected: estimate `0`, taken as `1e-16` for the margin.

**D5. The size of the swirl (c4, c5).** ADR 1123 D2 and D3 hold on the tree's pair: the correct swirl is bounded by the
velocity error of SW, and the dropped rotor mesh flux adds the swirl `Omega U_in r_i / r` that the projection keeps. The
pair has the same cell counts and radii; the planes `zmin`, `zmax` are symmetry planes of a one-cell-thick slab in place of
empty faces, which for an in-plane flow give the same in-plane equations up to the treatment of the plane faces.
Estimates: ADR 1123's measured `6.175e-4` (SW) and `2.185e-1` (SWN).

## Set-ups

**TS** (the tree's SW): `mesh.generator = "annulus_3d_cylindrical_interface"`, `nx = 144`, `ny = 8`, `nz = 1`,
`nx_right = 120`, `ny_right = 8`, `nz_right = 1`, `r_in = 1`, `r_interface = 1.5`, `r_out = 2`, `lz = 0.1`;
`[mesh.sliding] angular_velocity = 1`; `[mesh.sliding.radial_inlet] velocity = 1` (`U_in = 1`); `physics.nu = 0.1`;
initial velocity `U_in (r_i / r) x_hat` by the expressions `x / (x^2 + y^2)`, `y / (x^2 + y^2)` (with units), `p = 0`;
`inner` velocity `fixed`; `outer` velocity `zero_gradient`, pressure `fixed` 0; `zmin`, `zmax` symmetry; solver `piso`,
`central`, six non-orthogonal correctors, `momentum_rel_tol = pressure_rel_tol = 1e-13`, `pressure_abs_tol = 1e-16`,
5000 iterations each (ADR 0637's TP settings), `dt = 0.005`, `end_time = 1`, run 100 steps one `step()` at a time (0.5
rad, 9.5 stator pitches). Two reports, both `type = "swirl_max"`, `direction = [0, 0, 1]`, `origin = [0, 0, 0]`:
`swirl_all` (no table: every cell) and `swirl_rotor` (`[reports.swirl_rotor.swirl] zone = "rotor"`).

**SL** (the library run): a second simulation built from TS's text and never stepped by the tree; its solver
(`pimple_solver_mut`) is stepped 100 times by ADR 1123's loop: `theta = Omega (time + dt)`, the pair of
`library_pair()` (`annulus_3d` blocks as ADR 0637 reads the generator) at `theta` with the zone `rotor`, `sliding_step`,
the inlet `xhat(cf)` on `inner` at the step's geometry, `step_sliding(dt, st, [])`. Its swirl is
`rcfd_fv::sliding_check::swirl_max` of its velocity and cell centres, called directly, over every cell and over the
rotor's cells.

**SN** (the dropped rotor mesh flux): SL with, after every `sliding_step`, the mesh flux of every rotor face set to zero
and the interface closure solved again (`drop_rotor_flux`, as ADR 1123's SWN). Its swirl "through the tree": the
simulation's geometry is set to its solver's (`geom`, a public field) and its reports are evaluated by `report_values()`.

**TR** (rigid rotation, no step): TS with the initial velocity `Omega a x x` (`-y`, `x`, `Omega = 1`); the reports at
`t = 0`.

**TD** (the run without the reports): TS without its two `[reports.*]` tables, 10 steps, against TS 10 steps.

## Checks (rule 14)

All in release, in the new file `crates/rcfd-api/tests/sliding_swirl_report_f1203.rs` (header `ADR 1155`, `F-1203`)
unless the row says otherwise. `W` is a swirl divided by `U_in` after the last step; "every step" is the largest value
over the steps. Relative differences are `abs(a - b) / abs(b)`, `b` the library's.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R1 | c1, c2, c3 | TS against SL: `swirl_all` and `swirl_rotor` of the tree against `swirl_max` of SL over every cell and over the rotor cells, relative | `<= 1e-12` each | the acceptance of F-1203 | `1e-16` (D4) | 1e4 | code verification |
| R2 | c3 (the loop) | TS against SL: the largest velocity difference over `U_in`, the largest face flux difference over `U_in` times the largest face area (ADR 0637 L1's measures) | `<= 1e-12` each | ADR 0637 L1; tolerance table, "same discrete problem by two routes", `1e-12` where only rounding separates | `1e-16` (D4) | 1e4 | code verification |
| W1 | c4 | TS: `swirl_all` and `swirl_rotor` | `<= 1e-2` each | the acceptance of F-1203 | `6.175e-4` (ADR 1123 W1, D5) | 16 | code verification |
| W2 | c5 | SN: `swirl_all` and `swirl_rotor` through the tree's reports | `>= 1e-1` each | the acceptance of F-1203 | `2.185e-1` (ADR 1123 W2, D5) | 2.2 (estimate over the limit) | code verification |
| R3 | c5 (through the tree) | SN: the tree's reports against `swirl_max` called directly on SN's solver, relative | `<= 1e-12` each | tolerance table, "same discrete problem by two routes", `1e-12` | `1e-16` | 1e4 | code verification |
| Z0 | c1 (the zone) | TR: `swirl_rotor` against `Omega max r_c` over the rotor cells, `swirl_all` against `Omega max r_c` over every cell (`r_c` the centre's distance from the axis), relative | `<= 1e-12` each | tolerance table, as ADR 1123 W0b (the swirl of a rigid rotation is `Omega r` exactly) | `1e-16` | 1e4 | code verification |
| M1 | c2 (companion) | TS, every step: `abs(Q_I - Q_in) / Q_in`, `Q_I` the monitor `sliding_interface_flux`, `Q_in = -sum phi` over `inner` | `<= 1e-10` | the acceptance of F-250, as ADR 1123 M1 | `3.0e-15` (ADR 1123 M1) | 3e4 | code verification |
| M2 | c2 (companion) | TS, every step: the monitors `continuity` and `sliding_gcl` | `<= 1e-9`, `<= 1e-12` | ADR 0101, as ADR 1123 M2 and ADR 0637 M1 | `4e-14`, `1.2e-14` (ADR 1123 M2) | 2.5e4, 83 | code verification |
| X0 | set-up | TS: the monitor `sliding_angle` at the end against the stator pitch `2 pi / 120`; every step `sliding_non_orthogonality` | `>= 1` pitch; `<= 70 deg` | the acceptance of F-250 (one full cell pitch); ADR 0112 | 9.5 pitches; 49 deg (ADR 1123 X0) | 9.5; 1.4 | code verification |
| E1 | c1, c2 | refusals by `Simulation::new`, each a diagnostic with the named path: the inlet table on `annulus_3d_sector_cylindrical_interface` (`mesh.sliding.radial_inlet`); `inner` velocity `zero_gradient` with the table (`boundaries.inner.velocity`); a swirl report with `zone = "stator"`, a zone the mesh lacks (`reports.<n>.swirl.zone`) | each refused at its path | rule 3 (new behaviour opt-in, refusals located as ADR 0637 E1) | as stated | 1 | code verification |
| K1 | c1, c2, c6 | TS's text reads `mesh.sliding.radial_inlet.velocity = 1` and `reports.swirl_rotor.swirl.zone = "rotor"`; TD's text without `[mesh.sliding.radial_inlet]`: its settings JSON and `to_toml` hold neither `radial_inlet` nor `swirl` | as stated | ADR 0155 (an optional table stays out of the data) | as stated | 1 | unchanged default output |
| D3 | c6 | TD against TS, 10 steps: velocity and face flux equal bit for bit | equal | rule 3; tolerance table, "bit-identity of default output" | equal | 1 | unchanged default output |
| I1 | the Studio inventory | the rows `case:reports.*.<key>` of `apps/studio-web/capabilities/inventory.json` against the schema's leaves below `reports.*`: equal, up to the row `case:reports.*.swirl.zone` (present or absent) and the value `swirl_max` of the row `case:reports.*.type` (present or absent); the row `case:mesh.sliding.radial_inlet.velocity` present or absent; so the check holds before and after the maintainer's re-recording | as stated | the brief ("your inventory check must hold before and after it") | as stated | 1 | unchanged default output |
| D1 | c6 | in the registered gate run's test log, every test of `baseline_hashes` is `ok` (or ignored at B by its attribute) | ok | rule 3 | ok | 1 | unchanged default output |
| D2 | c6 | in the same log, `h1_case_files_are_unchanged_against_the_base_record` (`case_hashes_w48u`: the settings hash and the written bytes of every case file of the repository against its record) is `ok` | ok | rule 3; the acceptance of F-1203 (bits and case hash) | ok | 1 | unchanged default output |
| D4 | c6 | `git diff --stat 4ef80ad17..<head>` over files that exist at B: only `crates/rcfd-api/src/schema.rs`, `crates/rcfd-api/src/sim.rs`, `crates/rcfd-api/src/sim/sliding.rs`, `crates/rcfd-api/src/exprs.rs`, `docs/case-schema.md` | exactly those | rule 3; the brief's owned files | as stated | 1 | unchanged default output |
| G1 | the run | the registered gate run (below): every test of the new file `ok` in its test logs, and its failed tests a subset of base run 49646095945's three | as stated | the brief | as stated | 1 | code verification |

Printed, no limit: TS's start against `U_in (r_i / r) x_hat` at the cell centres (largest difference); ADR 1123's
numbers beside TS's and SN's; the swirl over the stator cells (every cell less the zone) of TS and SN; ADR 0216's measure
`max abs(u - U_in r_i / r)` of TS and SN; M1 of SN.

### The registered run (G1)

One full gate on GitHub, made once, on the final head: `git push origin HEAD:refs/heads/gate/f1203-swirl-check-in-case-tree`,
`gh workflow run gate.yml --ref gate/f1203-swirl-check-in-case-tree -f os=windows-latest -f shards=4`, waited for in the
background. The base is run 49646095945 at c7260ba40; its failed tests are listed in read 5. Rule: met when every test of
`sliding_swirl_report_f1203` is in the run's test logs as `ok`, and the set of failed tests (by `failed.py` on both runs'
`test.log` files) holds no test that is not failed in the base run; a failed test outside the base's is this work's miss
until shown otherwise, with the evidence. The branch is deleted from origin after the run is read. Local checks before the
push, with `CARGO_BUILD_JOBS=2` and the target dir `E:/projects/cfd/w49i-work/target-f1203`: `cargo check -p rcfd-api`,
`cargo fmt -p rcfd-api --check`, `cargo clippy -p rcfd-api --all-targets -- -D warnings`, the new test file (once,
release), the mutations, `python scripts/roadmap_proposals.py check --start 1204` and `python scripts/process_report.py
--check`. The checks run once locally in that run of the new file, before the gate; the gate's run is the registered one,
and a local miss is recorded as a miss and not run again.

### Negative controls and mutations (rule 16)

The negative control is SN (W2, R3). Mutations, each alone on the final code: a patch in the scratch folder, applied with
`git apply`, the named test run once, reverted with `git apply -R`, the tree checked by `git status --short`:

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| MF1 | the tree's step does not set the radial inlet again (the values of the start stay on the turned faces) | R2, R1 (`sw_swirl_through_the_tree_equals_the_library_and_sees_the_rotor_mesh_flux`) |
| MF2 | the swirl report ignores its zone (every cell) | Z0 (`z0_e1_k1_the_report_the_inlet_and_their_refusals`) |
| MF3 | `rcfd_mesh::sliding::SlidingMesh::rotor_swept_volumes` returns zeros (ADR 1123 MW1) | W1 (`sw_swirl_through_the_tree_equals_the_library_and_sees_the_rotor_mesh_flux`) |
| MF4 | the check of the report's zone at `Simulation::new` is left out | E1 (`z0_e1_k1_the_report_the_inlet_and_their_refusals`) |

MF1 is committed as `crates/rcfd-api/tests/sliding_swirl_report_f1203.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test sliding_swirl_report_f1203 sw_swirl_through_the_tree_equals_the_library_and_sees_the_rotor_mesh_flux`.

## Golden files and hash tables

None is edited. `baseline_hashes.rs`, the case and mesh hash tables and the schema, CLI-help and tools-list goldens hold no
report kind or sliding key (searched for `vector_flux`, the last report kind: only the Studio inventory, the schema code,
the docs and two report tests name it). The Studio inventory `apps/studio-web/capabilities/inventory.json` (generated from
the engine, checked by `npm test` in `apps/studio-web`, which the gate does not run) would gain the rows
`case:mesh.sliding.radial_inlet.velocity` (number) and `case:reports.*.swirl.zone` (string), and the row
`case:reports.*.type` would gain the value `swirl_max` at the end of its enumeration, with the counts `case_key` 961 to
963 and `total` 1397 to 1399. That edit is not made here: it waits for the maintainer's word at the merge (question 1);
I1 holds before and after it.

## Decision rule

**Done** if R1, R2, W1, W2, R3, Z0, M1, M2, X0, E1, K1, D3, I1, D1, D2, D4 and G1 hold in the registered run with no
amendment and each of MF1 to MF4 is caught; **partial** otherwise. F-1203 is done only when its whole acceptance is met;
the Studio line of the report (its report list) and the inventory's re-recording are outside the acceptance.

## Not covered

- Studio: no line in its report list and no edit of its inventory (question 1).
- The library run is SW's loop on the tree's set-up (read 4); ADR 1123's SW on `cylinder_ogrid` is not run again here.
- A radial inlet on the sector or the planar pair, or on another patch than `inner`; a swirl report about a moving axis.
- The CLI needs nothing more: it writes every report of a case.

## Open questions for the maintainer

- **Q1. The Studio inventory.** The new keys change `apps/studio-web/capabilities/inventory.json` as listed above (two rows
  added, one enumeration lengthened, two counts). Options: (a) the lead re-records it at the merge (`npm run
  capabilities`) with the maintainer's word; (b) leave it until a Studio item adds the report to its report list.
  Recommendation (a): `npm test` in `apps/studio-web` fails on the difference until then.
- **Q2. The radial inlet as a key of `[mesh.sliding]`.** c2 needs an inlet the tree did not have (read 1). Taken on the
  maintainer's standing instruction of 2026-11-11 (take the recommendation): an optional table
  `[mesh.sliding.radial_inlet]` on the patch `inner` of the full annulus (D2). Options for later: (a) keep it; (b) allow
  position-dependent boundary expressions on rotor patches, evaluated at the turned face centres each step, a wider change.
  Recommendation (a).

## Amendment 1: the registered local run's two misses (2026-12-16, written before any corrected run)

The new test file ran once locally in release on ef7aba40d (`run1.log` in the scratch folder, 12.6 s). Two tests failed:

- **W2 missed.** SN's swirl through the tree is `5.7896e-2 U_in` over every cell and over the rotor (limit `>= 1e-1`), against
  ADR 1123's `2.185e-1` on its own set-up. The limit stays. Every other row of that test was met: R1 `0` and `0`, R2 `0`
  and `0`, W1 `1.6381e-3` (limit `1e-2`), R3 `0`, M1 `9.72e-15`, M2 continuity `5.22e-13`, GCL `1.35e-14`, X0 9.55
  pitches and `49.19 deg`. The tree's set-up is not ADR 1123's SW: its correct run has the radial error `4.335e-2` (SW
  `6.186e-3`) and the swirl `1.638e-3` (SW `6.175e-4`), and the separation SN over TS is 35 where ADR 1123 measured 354.
  By rule 2 the registered test is kept, unchanged in body, as the ignored record
  `sw_known_miss_the_dropped_rotor_mesh_flux_below_its_threshold`, and a new test
  `sw_swirl_through_the_tree_equals_the_library` asserts the rows R1, R2, W1, R3, M1, M2 and X0 with their registered
  limits on the same set-ups; it prints W2 and does not assert it. The diagnosis (DG below) runs once after this
  amendment is committed.
- **E1 set-up defect.** The refusal of the inlet table on the sector generator is given, at the registered path
  `mesh.sliding.radial_inlet`, by `Case::parse_toml` (the semantic checks run when the case is read), and the test wrote
  such messages as `parse <path>: ...`, so its test `starts_with("<path>:")` did not see the path. The other two refusals
  and Z0, K1 were met (Z0 `1.51e-16`, `1.13e-16`). The corrected test `z0_e1_k1_the_report_the_inlet_and_their_refusals_corrected`
  matches the path of each diagnostic whichever function gives it, with the same three cases; the registered test stays as
  the ignored record `z0_e1_k1_known_miss_a_parse_refusal_not_matched`.

**DG (diagnosis of W2, printed, no limit).** Which difference between the tree's set-up and ADR 1123's lowers the separation:
DG1, ADR 1123's SW and SWN on its own pair (`cylinder_ogrid`, `frontAndBack` empty) with the tree solver's settings
(`PimpleSettings` taken from TS's solver); DG2, the same with ADR 1123's settings (PS6), as a control that reproduces ADR
1123's numbers. If DG1 gives TS's numbers, the settings are the cause; if DG1 gives ADR 1123's, the pair or its plane
conditions are. The difference of the two `PimpleSettings` is printed. DG runs in a temporary test file that is removed
after the run (it is not part of the work).

The mutations: MF1 and MF3 are caught by the new active test (R1, R2, W1), and the committed patch names it:
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test sliding_swirl_report_f1203 sw_swirl_through_the_tree_equals_the_library`.
MF2 and MF4 are caught by the corrected Z0/E1 test. The decision is partial by the registered rule (W2 missed, an
amendment exists).

## Addendum 1: results (2026-12-16)

Order of work (`git log --reverse --stat 4ef80ad17..HEAD`): the registration alone (d9555d06c); the code and the tests
(ef7aba40d); the registered local run of the new file (once, release, 12.6 s: W2 missed, E1 set-up defect); amendment 1
alone (ef438db0e); the known-miss records and the corrected tests (eec696a8e); the corrected run (once, 12.8 s); DG; the
mutations; the committed mutation MF1 (73f4e8290); the proposal (87d536bb0); the registered gate run on 87d536bb0.

### Checks

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R1 | `<= 1e-12` each | `0`, `0` (tree `1.638088e-3` both, library the same) | met |
| R2 | `<= 1e-12` each | velocity `0`, flux `0` | met |
| W1 | `<= 1e-2` each | `1.6381e-3`, `1.6381e-3` | met |
| W2 | `>= 1e-1` each | `5.7896e-2`, `5.7896e-2` | **missed** (known-miss record `sw_known_miss_the_dropped_rotor_mesh_flux_below_its_threshold`) |
| R3 | `<= 1e-12` each | `0`, `0` | met |
| Z0 | `<= 1e-12` each | rotor `1.51e-16`, every cell `1.13e-16` | met |
| M1 | `<= 1e-10` | `9.72e-15` | met |
| M2 | `<= 1e-9`, `<= 1e-12` | continuity `5.22e-13`, GCL `1.35e-14` | met |
| X0 | `>= 1` pitch, `<= 70 deg` | 9.55 pitches, `49.19 deg` | met |
| E1 | each refused at its path | registered run: the sector case not matched (set-up defect, amendment 1); corrected run: all three at their paths | missed as registered, met corrected |
| K1 | as stated | the keys read; without the tables neither key in the JSON or `to_toml` | met |
| D3 | equal | equal bit for bit after 10 steps | met |
| I1 | as stated | 15 schema leaves, 14 inventory rows; only `case:reports.*.swirl.zone` and the enum value `swirl_max` absent | met |
| D1 | ok | `baseline_hashes`: 3 ok, `rotating_channel_matches_pre_adr0005_hash` ignored by its attribute at B | met |
| D2 | ok | `h1_case_files_are_unchanged_against_the_base_record ... ok` | met |
| D4 | exactly those files | `git diff --name-status 4ef80ad17..HEAD`: the five registered files modified, the rest added | met |
| G1 | new tests ok; failed tests within the base's | the new file: four tests ok, the two records ignored; one failed test, `ls_cli_sv301_comes_from_the_settled_step` (`rcfd-cli/w49j_warnings`), not failed in base 49646095945 | see below |

**G1.** Run 49893952911 on 87d536bb0 (4 shards): shards 2, 3, 4 passed; shard 1 failed in `tests` with the one test above
(`rcfd check` of `example-projects/wind-tunnel/cases/cylinder-re100.toml` gave exit 1). By the rule it is this work's miss
until shown otherwise. The evidence that it is not: the run's own failure attribution re-ran it in the same job and it
passed ("re-run ok (flaky)", `attribution.md` of the shard), and the case it checks has no `[mesh.sliding]` and no
`swirl_max` report, the only paths the change reaches. Every test of the sliding tree (`sliding_case_f303`), ADR 1123's
`sliding_flux_check_f250` and `case_schema_page` passed. I read G1 as met on that evidence; by the letter of the rule it is
a failure outside the base's (question 3). The branch `gate/f1203-swirl-check-in-case-tree` was deleted from origin after
the run was read.

Printed, no limit: TS's start against `U_in (r_i / r) x_hat` `3.3e-16`; SL's radial error `4.335e-2` (ADR 1123 `6.186e-3`);
the stator swirl `1.019e-3` (TS) and `2.664e-2` (SN); SN's radial error `5.790e-2`.

### Diagnosis of W2

DG1 (ADR 1123's SW and SWN with the tree solver's settings; they differ from PS6 in `alpha_u` 0.9, `amg_pressure` true and
the momentum `tol_abs` 1e-14) gives `6.1754e-4` and `2.1847e-1`, DG2 (PS6) the same: the settings are not the cause. DG3
(PS6 with `frontAndBack` given a symmetry condition) gives the same numbers again; that the condition on an empty patch acts
at all was not checked, so the plane condition is excluded only as far as DG3 goes. Left: the blocks
(`annulus_3d` against `cylinder_ogrid`) and the planes of a one-cell slab. MF3 (zero swept volumes) gives TS exactly SN's
`5.7896e-2`, so SN drops what the swept volumes give; the swirl that the dropped flux makes is smaller on this pair, and
the correct run's radial error is seven times larger. Not diagnosed further here (rule 13: a follow-up under F-1203).

### Mutations

| Id | Caught by |
| --- | --- |
| MF1 inlet not set again | `sw_swirl_through_the_tree_equals_the_library`: R1 `2.15e2`, R2 velocity `3.71e-1`, W1 `3.53e-1` |
| MF2 zone ignored | `z0_e1_k1_..._corrected`: Z0 rotor `3.40e-1` |
| MF3 swept volumes zero | `sw_swirl_through_the_tree_equals_the_library`: W1 `5.79e-2` |
| MF4 zone check left out | `z0_e1_k1_..._corrected`: E1 "no error" |

Each applied with `git apply`, its test run once (exit 101), reverted; `git status --short` empty after each. MF1 is
committed as `crates/rcfd-api/tests/sliding_swirl_report_f1203.mutation.patch`.

### Local checks

`cargo check -p rcfd-api`: clean. `cargo fmt -p rcfd-api --check` fails on Windows with "The filename or extension is too
long (os error 206)" (the crate's file list); `rustfmt --edition 2021 --check` on every changed file: clean. `cargo clippy
-p rcfd-api --all-targets -- -D warnings`: exit 0. `python scripts/roadmap_proposals.py check --start 1204
docs/roadmap/proposals/1155-F-1203.json`: "todo -> partial; gap set". `python scripts/process_report.py --check`: one
failure, the generated `docs/adr/index.md` not current (left to the lead, rule 9). Not run locally: any existing test.

Size (actual): partial; 1; 0; 3; 230000.

### Decision

**Partial** by the registered rule: W2 missed and amendment 1 exists. c1, c2, c3, c4 and c6 are met; c5 is not.

### Open questions for the maintainer

- Q1 and Q2 as registered.
- **Q3. G1's one failure outside the base.** `ls_cli_sv301_comes_from_the_settled_step` failed once and passed on the
  attribution's re-run. Options: (a) take it as flaky, G1 met; (b) count it as a miss of G1. Recommendation (a); the
  decision is partial either way.

### For the lead: roadmap entries

> Status: partial (W2 missed: the dropped rotor mesh flux gives 5.79e-2 U_in against the limit 1e-1 on the tree's pair).

> ADR 1155, 2026-12-16, partial: the report swirl_max over a named cell zone ([reports.<n>.swirl] zone) and the radial inlet [mesh.sliding.radial_inlet] on the rotor's inner wall run ADR 1123's radial through-flow through the tree equal to the library loop bit for bit (swirl 1.64e-3 U_in, limit 1e-2), but with the rotor mesh flux dropped the swirl is 5.79e-2 U_in against the limit 1e-1 (known miss; ADR 1123 measured 2.19e-1 on its cylinder_ogrid pair); four of four mutations caught.

> Gap: W2 missed: with the rotor mesh flux dropped the tree's radial through-flow (annulus_3d pair) has the swirl 5.79e-2 U_in against the limit 1e-1, and its correct run 1.64e-3 against ADR 1123's 6.2e-4 on cylinder_ogrid; the solver settings and the plane condition are excluded (ADR 1155 DG1 to DG3), the blocks are not. Studio's report list and the capability inventory (ADR 1155 Q1) remain.

## Addendum 2: the merge of main d027a269d and the radial inlet inside the join of F-1065 (2026-12-17)

Main moved after the gate run of addendum 1: F-1065 ([ADR 1232](1232-f1065-registration-motion-source-to-mesh-technique.md))
took the stepping of the annulus and the sector out of `crates/rcfd-api/src/sim/sliding.rs` into
`rcfd_fv::motion_mesh` (`SlidingJoin`, `step_explicit`, `Prescribed`, `SlidingPair`); F-1199
([ADR 1154](1154-f1199-registration-sliding-pressure-keys.md)) added `[mesh.sliding.pressure]`, its turning walls set
through `SlidingJoin::with_turning_walls`; F-1092 (ADR 1231) and F-1066 (ADR 1233) built on the same join. The merge of
origin/main d027a269d into this work (7cedb8bbf) conflicted in `sim/sliding.rs` alone, in six hunks. Main's structure is
kept; nothing of the earlier stepping code is brought back.

**What met, and the resolution.**

- Imports, the type `SlidingRun` and the body of `SlidingRun::step`: main's. This work's field
  `SlidingRun::radial_inlet` and its lines in the old annulus step are gone with that step.
- The schema of `[mesh.sliding]`: both sides, `radial_inlet` beside main's `interface` and `pressure`. The constants
  `RADIAL_INLET`, `INLET_PATCH` and the reader `radial_inlet(case)` stay in `sim/sliding.rs` beside main's functions.
- `check`: both refusals, this work's first. The wall loop of `new_sliding` (the inlet patch is no rotor wall; `inner`
  must be `fixed`) merged without a conflict.
- **The inlet's values** (D2): the function `set_radial_inlet` moved to `rcfd_fv::motion_mesh` with the same operations
  (`scale(unit([x_f, y_f, 0]), velocity)`, a per-face fixed value), now public and with the patch as an argument.
- **The start** (D3): unchanged in `new_sliding`, before `pressure_keys` and the join are built: the inlet on the solver's
  velocity, then `PimpleSolver::reinitialise`.
- **Every step** (D2): the join takes the inlet through a new additive builder,
  `SlidingJoin::with_radial_inlet(Option<(String, f64)>)` (patch, velocity), as F-1199's turning walls were moved in ADR
  1232's addendum 3. `SlidingJoin::step_data` sets it in the annulus arm on the step's new geometry, after `sliding_step`
  and before the rotor walls' conditions and the turning walls: the place and the order of the step that was replaced.
  With `None` the join is unchanged; the sector arm has no inlet (it is refused, as registered).

Public signatures added: `rcfd_fv::motion_mesh::set_radial_inlet` and `SlidingJoin::with_radial_inlet`; none changed.
Row D4's list of changed files gains `crates/rcfd-fv/src/motion_mesh.rs` by this move.

**One refusal added.** Main reads a named interface pair of a mesh file (F-1031, ADR 1114) as the generator
`annulus_3d_cylindrical_interface` in `check`, so the registered refusal of the table "on another generator" would not
fire on it; a named pair has its own patch names and its own axis, and D2's `r_hat` is about `+z` through the origin on
the patch `inner`. The registered scope is the generator's full annulus only (D2; "Not covered"), so the table on a named
pair is refused at `mesh.sliding.radial_inlet` with the same message. Taken on the maintainer's standing instruction of
2026-11-11 (take the recommendation); the other option is to accept it with the pair's axis, a wider change. No test of
this work's file is added for it (the file is an existing test now).

**The committed mutation.** MF1's patch named lines of the step that main removed, so it could not apply. It was made
again as the same mutation at the same place of the new structure (the join's step does not set the inlet again; the
patch is now of `crates/rcfd-fv/src/motion_mesh.rs`), with the same `# expect-fail:` line (b43ddd547). No test and no
limit is changed.

**The inventory.** Regenerated with `npm run capabilities` on the merged release binary and committed alone (2094d967a)
under the maintainer's standing approval of 2026-12-17 for additive rows and appended enum values: against main
d027a269d the rows `case:mesh.sliding.radial_inlet.velocity` and `case:reports.*.swirl.zone` added, `swirl_max` appended
to the enum of `case:reports.*.type`, the counts `case_key` 978 to 980 and `total` 1414 to 1416, and the counts of
`docs/studio-coverage.md` that follow (`mesh` 132 to 133, `reports` 14 to 15); nothing removed or changed. A second run
leaves both files unchanged. This answers Q1 with option (a).

### Results after the merge (local, release, unedited tests)

| Check | Result |
| --- | --- |
| `sliding_swirl_report_f1203` | 4 ok, the 2 records ignored; the numbers of addendum 1 again: R1 `0`, `0`; R2 `0`, `0`; W1 `1.6381e-3`; W2 `5.7896e-2` (printed, the known miss); R3 `0`; Z0 `1.51e-16`, `1.13e-16`; M1 `9.72e-15`; M2 `5.22e-13`, `1.35e-14`; X0 9.55 pitches, `49.19 deg`; E1, K1, D3 met; I1 ok before and after the inventory commit |
| MF1 on the new structure | caught by `sw_swirl_through_the_tree_equals_the_library` (exit 101): R1 `2.15e2`, R2 velocity `3.707e-1`, W1 `3.5328e-1`, the numbers of addendum 1 |
| `motion_mesh_bits_f1065` (9), `motion_mesh_f1065` (4, 1 ignored), `solved_rotation_f1066` (13), `sliding_sector_named_interface_f1092` (7, 1 ignored), `sliding_case_f303` (7, 4 ignored), `case_hashes_w48u` (1), `case_schema_page` (2) | ok |
| `baseline_hashes` | 3 ok, 1 ignored by its attribute; not re-recorded |
| `mesh_interfaces_f1030`, `sliding_named_interface_f1031`, `sliding_pressure_keys_f1199` | before the inventory commit one test of each failed, each the inventory check of its file (`k2b_the_inventory_holds_the_five_keys`, `k2b_the_inventory_holds_the_new_key`, `i_inventory_rows_of_mesh_sliding`: the schema held a `mesh.sliding` key the inventory lacked); after it 10 ok (1 ignored), 8 ok (2 ignored), 7 ok (1 ignored) |
| `rustfmt --edition 2021 --check` on every tracked `.rs` file of rcfd-api and rcfd-fv | clean |
| `cargo clippy -p rcfd-api -p rcfd-fv --all-targets -- -D warnings` | exit 0 |
| `git apply --check` on the 333 tracked `*.mutation.patch` | all apply but the two that do not on main (`canvas-f1150.spec`, `overset_fingerprints_adr0748`) |
| `python scripts/process_report.py --check` | one failure, the generated `docs/adr/index.md` not current (left to the lead, rule 9) |

Not run: the added refusal on a named pair (no test); the whole suite (the hosted gate does). The decision of addendum 1
is unchanged: **partial** (W2 missed).

## Addendum 3: the hosted gate after the merge (2026-12-17)

Run 50064408289 (head 8ae22d545, the merge of d027a269d with addendum 2; four shards, windows-latest) concluded success:
`decide`, the four shards and `complete` passed. Over the four `test.log` files: 7176 tests ok, 0 failed, 1996 ignored.
The four tests of `sliding_swirl_report_f1203` are ok and its two records ignored, as registered; `baseline_hashes` is
ok; the three inventory checks that failed locally before the inventory commit (addendum 2) are ok. The gate branch is
deleted. The decision is unchanged: **partial** (W2 missed).

## Amendment 2: a test of the refusal on a named pair (2026-12-17, written before the test's code and before any run of it)

On the lead's message of 2026-12-17: the refusal that addendum 2 added (the table `[mesh.sliding.radial_inlet]` on a
named interface pair) gets one new test function in `crates/rcfd-api/tests/sliding_swirl_report_f1203.rs`. No existing
function, limit or assertion of the file is changed. It is checked locally only (no second gate).

**NP** (the set-up): TS's text with its `[mesh]` table replaced by `source = "file"`, `file = "f1203-named-pair.msh"`
(a file that is not read: the refusal is a static check of the case), `interface = "stage"` added to `[mesh.sliding]`,
and the entry `[mesh.interfaces.stage]` with `rotor_zone = "rotor"`, `rotor_patch = "rotor_side"`,
`stator_patch = "stator_side"`, `origin = [0, 0, 0]`, `axis = [0, 0, 1]` (the entry of ADR 1114's file F).
**NP0**: NP without the table `[mesh.sliding.radial_inlet]`.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| N1 | `n1_the_inlet_on_a_named_pair_is_refused`: `Case::parse_toml` of NP (or, if it reads, `Simulation::new`) gives a diagnostic whose path is `mesh.sliding.radial_inlet` and whose message starts with `[mesh.sliding.radial_inlet] is for mesh.generator = "annulus_3d_cylindrical_interface" only` (the existing message) | as stated | addendum 2 (the registered scope of D2: the generator's full annulus only); rule 3 (refusals located, as E1) | as stated | 1 | code verification |
| N2 (negative control) | the same test: NP0 gives no diagnostic at the path `mesh.sliding.radial_inlet` | as stated | shows N1 sees the table and not the named pair | as stated | 1 | code verification |

Mutation MN1, on a scratch patch, applied, the test run once, reverted: the refusal's condition without
`|| named.is_some()`; must be caught by N1. The run is made once; a miss is recorded as a miss.

## Addendum 4: results of amendment 2, the proposal's gap, and the merge of main 45e1d6801 (2026-12-17)

Order: amendment 2 (639bc1270); the test's code and its one run; MN1; the proposal's gap; the merge of origin/main
45e1d6801 (c86a6e023); the inventory (e381a017b). All local, release; no second gate (the lead's instruction).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| N1 | refused at `mesh.sliding.radial_inlet` with the existing message | one diagnostic, at that path, `[mesh.sliding.radial_inlet] is for mesh.generator = "annulus_3d_cylindrical_interface" only (the rotor's inner wall inner, ADR 1155); remove the table` (given by `Case::parse_toml`) | met |
| N2 | no diagnostic at that path without the table | one diagnostic, at `mesh.file` (the file that is not there) | met |

MN1 (the condition without `|| named.is_some()`): caught by `n1_the_inlet_on_a_named_pair_is_refused` (exit 101; N1
false, the case then only fails at `mesh.file`); reverted, `git status --short` empty.

**The proposal.** The gap of `docs/roadmap/proposals/1155-F-1203.json` no longer names the capability inventory (it is
regenerated); its last sentence is now "Studio's report list remains." Nothing else of the file is changed;
`python scripts/roadmap_proposals.py check --start 1204` gives "todo -> partial; gap set". The gap of addendum 1's quoted
paragraph is read with that correction.

**The merge of 45e1d6801.** One conflict, in the generated `docs/studio-coverage.md`; it and the inventory were taken
from main in the merge and regenerated in a commit of their own under the same standing approval: against 45e1d6801 the
two rows of addendum 2 added, `swirl_max` appended to the enum of `case:reports.*.type` (its other values and every other
row equal, checked by a script over the two JSON files), `case_key` 980 to 982, `total` 1416 to 1418, nothing removed.
No source file of this work conflicted.

After the merge, unedited but for the one added function: `sliding_swirl_report_f1203` 5 ok, 2 ignored;
`mesh_interfaces_f1030` 10 ok, 1 ignored; `sliding_named_interface_f1031` 8 ok, 2 ignored;
`sliding_pressure_keys_f1199` 7 ok, 1 ignored; `baseline_hashes` 3 ok, 1 ignored by its attribute.
`cargo clippy -p rcfd-api -p rcfd-fv --all-targets -- -D warnings`: exit 0.

The decision is unchanged: **partial** (W2 missed).
