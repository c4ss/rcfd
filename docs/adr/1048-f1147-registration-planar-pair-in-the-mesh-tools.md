# ADR 1048: F-1147 registration: the mesh preview, refine, case facts and feature catalogue know the planar pair

Status: **REGISTERED 2026-12-05, written before any code of F-1147 and before any run of its checks.** Before this text
nothing of F-1147 was written, compiled or run. The only commands run were the step-0 checks of the base, unchanged:
`python scripts/fmt_check.py rcfd-api` (exit 0) and `cargo clippy -p rcfd-api --release --all-targets -- -D warnings`
(exit 0). The counts below were worked by hand from the code read (shown with each set-up); no script and no solver ran.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1147-planar-pair-in-preview.md` ([the brief](briefs/f1147-planar-pair-in-preview.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1147-planar-pair-in-preview`,
at the brief's commit 57cceefd (`57cceefdb872f9f9cf1bafc674b495b5e6f685c4`), the base of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f1147-planar-pair-in-preview-scratch`.

## The item

The acceptance of F-1147 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The mesh preview, refine x2, the case facts' cell estimate and the feature catalogue (list_features) read a case with [mesh.sliding.planar] as the run does (the slider and stator blocks, their counts and the pair), each against the run's own mesh within a registered limit; every case without the planar pair gives the bytes it gave before; any golden edit only adds entries.

Clauses: **b1** the mesh preview reads a planar case as the run does, against the run's own mesh; **b2** refine x2 does;
**b3** the case facts' cell estimate does; **b4** the feature catalogue (`list_features`) does; **b5** every case without
the planar pair gives the bytes it gave before; **b6** any golden edit only adds entries.

The lead's decision of 2026-12-04 (in the brief): F-1147 is todo, from [ADR 1035](1035-f729-registration-planar-periodic-sliding-in-the-case-tree.md)
(F-729) question 2, option (b), on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always).

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, before any other work. ADR 1035 in full (the design G1p,
G2p, D4p, D6p, the set-up PC, its addendum and question 2). The F-1147 and F-729 entries of `docs/roadmap.json` (by a
script). `docs/process/tolerances.md` (the table). `scripts/process_report.py` at its checks of a registration.

Code, on 57cceefd: `crates/rcfd-api/src/sim/sliding.rs` lines 1 to 460 (the schema of `[mesh.sliding]` and
`[mesh.sliding.planar]`, `present`, `check`, `check_planar`, `planar_pair`, `planar_preflight`, `Pair`, `new_sliding` to
the classification); `crates/rcfd-api/src/sim.rs` lines 40 to 72 (the re-exports) and `build_mesh`;
`crates/rcfd-api/src/mesh_preview.rs` in full (`estimate`, `cell_estimate`, `other_generator_cells`, `run_mesh`,
`preview`); `crates/rcfd-api/src/refine.rs` in full; `crates/rcfd-api/src/facts.rs` lines 260 to 470 (`thickness`,
`bounds`, `case_facts`) and `to_json`; `crates/rcfd-api/src/feature_catalogue.rs` in full; the entry `sliding` of
`crates/rcfd-api/rules/feature_registry.json`; `crates/rcfd-api/src/service/case_tools.rs` lines 40 to 95 (`case.facts`,
`mesh.refine`); `crates/rcfd-api/src/dynmesh.rs` at `check` (it calls the sliding check, so `Case::semantic_errors` holds
it). The callers of `count_refinement`, `case_facts` and `cell_estimate` in `rcfd-cli` and `rcfd-workspace` were found by
search: each calls the `rcfd-api` function, so the change reaches them.

The existing tests of the mesh preview, refine, case facts, `list_features` and the feature registry, read at what they
pin (rule 2):

- `crates/rcfd-api/tests/mesh_preview_adr0732.rs` in full: M1 (every shipped case's preview is `Simulation::new`'s mesh;
  where `estimate` gives a count it equals that mesh's cells), M2 to M4, reuse. No shipped case holds `[mesh.sliding]`
  (searched: `cases/` has none).
- `crates/rcfd-api/tests/case_facts_estimate_adr0812.rs` in full: E1 (for the shipped cases and eleven generators,
  `estimate` equals `build_mesh`'s count), E2 to E6b; no case with `[mesh.sliding]`.
- `crates/rcfd-api/tests/case_facts_adr0737.rs` in full: C1, C2 (facts of a cavity), P1, C3 (each generator's refinement
  doubles exactly its `count_keys` and `cells_after` is `build_mesh`'s count of the refined case; no `[mesh.sliding]`),
  C3 refusals, C4.
- `crates/rcfd-api/tests/case_facts_estimate_files_adr0844.rs` (the generator list G1 to G11 and the two-route check) and
  `case_facts_estimate_cgrid_adr0846.rs` (the fan C-grid), at their cases: none holds `[mesh.sliding]`.
- `crates/rcfd-mcp/tests/case_facts_adr0737.rs` (the project tools `case_facts`, `refine_case_mesh` on a cavity),
  `crates/rcfd-cli/tests/check_refine_adr0737.rs` in full (a cavity), `crates/rcfd-api/tests/ui_byte_identity_adr0730.rs`
  and `crates/rcfd-cli/tests/ui_cli_adr0730.rs` at what they compare (the same build with and without `--ui`).
- `crates/rcfd-mcp/tests/list_features_f1026.rs` in full: L2 (the names), L3 (the need of `sliding` contains "interface
  pair"; the validation items are roadmap ids), L4 (paths and enumerations against the schema), N1, L5, L6 (pages under
  36000 bytes). None pins the need text beyond "interface pair".
- `crates/rcfd-api/tests/feature_registry_f1108.rs`, `_f1109.rs`, `_f1109_restore.rs`, `_f1110.rs`, `_f1112.rs`,
  `_f1113.rs`, `_f1140.rs`: searched for `sliding`, `MESH_NEEDS`, `catalogue` and digests; none reads the catalogue or the
  `sliding` entry. The registry is not changed here.
- The goldens: `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` holds the tool descriptions, not the outputs of
  `list_features`; the schema golden and the Studio inventory are not touched (no schema key is added).

The expected edits of goldens and existing tests: **none.** No existing test is expected to change; D2 runs them unedited.

No published source is used: the work counts the cells of a mesh the run already builds (ADR 1035 G1p), so every reference
value below is a count or a length worked from that construction.

## What the code read shows

1. The run builds the planar pair whenever `[mesh.sliding]` is written on `mesh.generator = "box_2d"` (`new_sliding`:
   `planar = generator == "box_2d"`), whether `[mesh.sliding.planar]` is written or not: a slider of `nx` x `ny / 2` cells
   (the first cells, zone `rotor`) and a stator of `ns` x `ny / 2` cells, `ns = stator_nx`, or `nx` when it is 0
   (`planar_pair`), joined at offset 0 (`mesh_turned(0)`). Its cells: `(nx + ns) ny / 2`.
2. `mesh.preview` already shows the run's mesh for every case with `[mesh.sliding]` (`run_mesh` takes
   `Simulation::new`'s mesh), but its cell estimate (`estimate`, used for the preview limit) counts a `box_2d` case as
   `nx ny`.
3. Refine x2 (`count_refinement`) doubles `mesh.nx` and `mesh.ny` only (`count_keys("box_2d")`), not `stator_nx`, and
   counts `cells` with `build_mesh` (the plain channel, `nx ny` cells).
4. `case_facts` refuses by `cell_estimate` (`estimate` for `box_2d`) and builds `build_mesh`: its `cells`, `bounds`,
   `h_min`, `h_max` and `two_d` are those of the plain channel, not of the run's mesh.
5. The catalogue's need of `sliding` (`MESH_NEEDS`) names the two annulus generators only; `check` accepts three.

## Design (additive; behind one predicate)

**P. The predicate.** A new function `sim::sliding::is_planar(case)`: `[mesh.sliding]` written (`present`), `mesh.source`
not `"file"`, and `mesh.generator = "box_2d"`: exactly the cases `new_sliding` builds the planar pair for (read 1). Every
change below acts only where it is true. Two more functions beside it: `planar_cells(case)`, `(nx + ns) * (ny / 2)` with
`ns` as read 1 (integer halving, as `planar_pair` does), and `planar_mesh(case)`, the run's mesh at offset 0 built as
`new_sliding` builds it (`check`, `planar_pair`, `mesh_turned(0)`, the zone `rotor`), without the solver. They are
re-exported from `sim` as `has_planar_sliding`, `planar_sliding_cells` and `planar_sliding_mesh`. Nothing existing in
`sim/sliding.rs` is changed; `sim.rs` gains one re-export line.

**E (b1, b3).** `mesh_preview::estimate`: after its mesh-file test, a planar case gives `planar_cells`. `cell_estimate`
calls `estimate`, so the case facts' refusal and the preview's limit read the run's count. `run_mesh` is not changed.

**R (b2).** `refine::count_refinement`: on a planar case, after the `count_keys` edits, the edit
`mesh.sliding.planar.stator_nx` doubled when it is written and not 0 (0 means `nx` and follows it, as a `_right` count
does), with the same maximum check; `cells` from `planar_mesh` in place of `build_mesh`. `cells_after` stays `4 cells`
(2D): `(2 nx + 2 ns) (2 ny) / 2 = 4 (nx + ns) ny / 2`.

**F (b3).** `facts::case_facts`: on a planar case the mesh is `planar_mesh` in place of `build_mesh` (its cells, bounds,
thicknesses and 2D flag are then the run's).

**C (b4).** The need of `sliding` in `MESH_NEEDS` names the third generator the run accepts: "an interface pair: the rotor
and stator blocks of the generator annulus_3d_cylindrical_interface or annulus_3d_sector_cylindrical_interface, or the
slider and stator halves of the generator box_2d with periodic_x = true (the planar pair, [mesh.sliding.planar]) (a mesh
file is refused today)". This is the one output that changes for a call that does not read a planar case: the `sliding`
entry of `list_features` (the catalogue reads no case). The registry is not changed (question Q1).

**What a case without the planar pair runs.** `is_planar` is false and every function takes its old path: the same calls in
the same order. The catalogue's other entries are not touched.

## Set-ups

The planar cases are ADR 1035's text form (its test `sliding_planar_case_f729.rs`, `BASE`): `[mesh] generator = "box_2d"`,
`lx = 1`, `ly = 1`, `periodic_x = true`; `[physics] nu = 0.1`; `[boundaries.ymin]` and `[boundaries.ymax]` `velocity =
"fixed"` (walls); its solver (`piso`, central, Euler, `dt = 0.00493`); with:

- **PA** (ADR 1035's PC): `nx = 20`, `ny = 16`, `[mesh.sliding]`, `[mesh.sliding.planar] slide_velocity = 1`, `stator_nx =
  16`. Run: slider 160, stator 128, **288** cells; the old rule `nx ny` = 320. Cell sizes: slider `dx = 0.05`, `dy =
  0.0625`, thickness `dz = lx / nx = 0.05`; stator `dx = 0.0625`. The facts' thickness of a cell is its volume over its
  largest face that is not empty (`facts::thickness`): the slider's largest face is an `x` face (`dy dz = 0.003125` against
  `dx dz = 0.0025`, its interface faces are pieces of the latter), so `h = dx = 0.05`; the stator's `x` and `y` faces are
  both `0.003125`, `h = 0.0625`: `h_min = 0.05`, `h_max = 0.0625` (the old rule's plain channel: `0.05`, `0.05`). Refined:
  edits `mesh.nx` 20 to 40, `mesh.ny` 16 to 32, `mesh.sliding.planar.stator_nx` 16 to 32; `(40 + 32) 16` = **1152** = `4 x
  288`.
- **PB**: `nx = 10`, `ny = 4`, `slide_velocity = 0.5`, `stator_nx = 7`. Run: 20 + 14 = **34** (old rule 40). Slider `dx =
  0.1`, `dy = 0.25`, `dz = 0.1`: `x` faces 0.025 against `y` faces 0.01, `h = 0.1`; stator `dx = 1/7`: `x` faces 0.025
  against `1/70`, `h = 1/7`: `h_min = 0.1`, `h_max = 1/7`. Refined: nx 10 to 20, ny 4 to 8, stator_nx 7 to 14; `(20 + 14) 4`
  = **136** = `4 x 34`. The pre-flight of the run (ADR 0112, 70 deg): centre-to-centre vectors across the interface are at
  most `atan(((0.1 + 1/7) / 2) / 0.25)` = 25.9 deg from the normal, and the same on the refined mesh (all lengths halve).
- **PC0**: `nx = 8`, `ny = 6`, `[mesh.sliding]` without `[mesh.sliding.planar]` (`stator_nx` 0, so `nx`): **48** cells
  (equal to `nx ny`); refined: nx, ny only, **192**.
- **PD**: `nx = 12`, `ny = 4`, `[mesh.sliding.planar] slide_velocity = 1`, `stator_nx = 0` written: **48**; refined: nx, ny
  only (the written 0 is not doubled), **192**; `h_min = h_max = 1/12`.

Cases without the planar pair (**NG**): `box_2d` `nx = 8`, `ny = 4` (no table; 32 cells); `box_2d` `nx = 8`, `ny = 5`,
`periodic_x = true` (no table; 40 cells: the planar rule would give `(8 + 8) 2` = 32); `annulus_3d_cylindrical_interface`
and `annulus_3d_sector_cylindrical_interface` (`nx = 8`, `ny = 4`, `r_in = 1`, `r_out = 3`, `r_interface = 2`, `nz = 2`,
the sector `sector_angle = 30`; ADR 0844's G6 settings) each with `[mesh.sliding]` (128 cells each by `build_mesh`, ADR
0844 G6; the planar rule would give 32).

**K0** (the defaults' outputs): the 11 shipped cases (`cases/**/*.toml`), ADR 0812's eleven generator cases (`gens()`),
ADR 0812's four other generators (`others()`), and the four NG cases. For each: `estimate`, `cell_estimate`,
`count_refinement(case, 2, None)` (its JSON or its refusal), the service's `case.facts` reply and its `mesh.preview` reply
without `path` and `reused` (a session of the case's settings), each printed on a line `K0 <case> <what> <json>`; then each
entry of `feature_catalogue::catalogue()` on a line `K0 catalogue <name> <json>`. The test file uses only functions that
exist at the base, so the same file compiles and runs on the base.

## Checks

All in release, in the worktree, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=8`. Tests:
`crates/rcfd-api/tests/planar_pair_tools_f1147.rs` (ADR 1048, F-1147): `pv_mesh_preview_is_the_run_mesh` (PV1, PV2, NC1),
`rf_refine_doubles_both_blocks` (RF1, RF2), `fc_case_facts_count_the_run_mesh` (FC1, FC2),
`ca_catalogue_names_the_generators_the_run_accepts` (CA1, CAN), `ng_cases_without_the_pair_keep_the_old_rule` (NG1);
`crates/rcfd-api/tests/planar_pair_defaults_f1147.rs` (ADR 1048, F-1147): `k0_outputs_of_cases_without_the_planar_pair`
(K0, read by S1). "The run's mesh" is `(*Simulation::new(&case)?.geom.mesh).clone()`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| PV1 | b1 | PA, PB, PC0, PD through the service (`session.create` from the text, `mesh.preview` into a temporary folder): the reply's `mesh_hash`, `cells`, `faces`, `points` and `patches` against the run's mesh; the stored mesh read back by `rcfd_tsstore::Reader` has the run mesh's `content_hash` | equal, each | the tolerance table, bit-identity | equal | 1 | code verification |
| PV2 | b1, b3 | PA, PB, PC0, PD: `estimate(case)` and `cell_estimate(case)` against the run mesh's cells (288, 34, 48, 48), and the run mesh's zone `rotor` against the slider's count `nx ny / 2` (160, 20, 24, 24) | equal, each | the acceptance (each against the run's own mesh); the counts worked above | equal | 1 | code verification |
| NC1 | b1 (control of PV2) | PA and PB: the old rule `nx ny` against the run mesh's cells | differs, each (320 against 288, 40 against 34) | the tolerance table (a negative control, from the row of PV2) | differs | 1 | code verification |
| RF1 | b2 | PA, PB, PC0, PD: `count_refinement(case, 2, None)`: `cells` against the run mesh's cells; the edits (paths, before, after) as listed in the set-ups; `cells_after` against the cells of the run mesh of the case with the edits set, and equal to `4 cells`; the refined run mesh's zone `rotor` `2 nx 2 ny / 2` | equal, each | the acceptance; the counts worked above | equal | 1 | code verification |
| RF2 | b2 | PA through the service: `mesh.refine {factor: 2, apply: true}`: the reply's `cells` 288, `cells_after` 1152 and its three edits; then `settings.get mesh.sliding.planar.stator_nx` 32 and a `mesh.preview` of the session with 1152 cells equal to the run mesh of the refined text | as stated | the acceptance; the counts worked above | as stated | 1 | code verification |
| FC1 | b3 | PA, PB, PC0, PD: `case_facts(case, NotDefault, None)`: `cells`, `bounds` and `two_d` against the run mesh (its cells, its point bounds, an empty patch with faces); `h_min`, `h_max` against the closed forms of the set-ups (PA 0.05, 0.0625; PB 0.1, 1/7; PD 1/12, 1/12) | equal; `h` relative difference `<= 1e-12` | the tolerance table, bit-identity; agreement with a closed form exact for the discrete problem (`1e-12`: rounding of a volume over an area only) | equal; `1e-16` | 1; 1e4 | code verification |
| FC2 | b3 | PA: `case_facts` with `max_cells` 288 gives the facts; with 287 `TooLarge { cells: 288, limit: 287 }` (refused by the count before a build) | as stated | the acceptance; ADR 0812 (the refusal is the one the build would give) | as stated | 1 | code verification |
| CA1 | b4 | `feature_catalogue::catalogue()`, the entry `sliding`: the values of the enumeration `mesh.generator` that its need names (as whole words) against the values for which a case `[mesh] generator = <g>` with `[mesh.sliding]` has no diagnostic at `mesh.generator` saying it is not available with `[mesh.sliding]` (`Case::semantic_errors`); the need names `periodic_x = true` and `[mesh.sliding.planar]` | the two sets equal, both `{annulus_3d_cylindrical_interface, annulus_3d_sector_cylindrical_interface, box_2d}`; both phrases present | the acceptance (the catalogue reads the case as the run does) | equal | 1 | code verification |
| CAN | b4 (control of CA1) | the base's need text (a constant in the test, copied from 57cceefd) put through CA1's comparison | the sets differ (`box_2d` not named) | the tolerance table (a negative control, from the row of CA1) | differs | 1 | code verification |
| NG1 | b5 | the four NG cases: `has_planar_sliding` false; `cell_estimate` against `build_mesh`'s count (32, 40, 128, 128); for the two `box_2d` cases also `case_facts` `cells` and `count_refinement` `cells` against `build_mesh`'s count and its edits only `mesh.nx`, `mesh.ny` | as stated | rule 3; the counts worked above | as stated | 1 | unchanged default output |
| S1 | b5 | K0 run once on the head (command 1) and once on a `git archive` copy of the base with the K0 test file copied in (a fresh target folder); the lines that start `K0 ` of the two outputs compared | the same number of lines; exactly one line differs, `K0 catalogue sliding`, and it is the base's line with the base's need text replaced by the head's | rule 3 (bit-identity of default output); the design C | that one line | 1 | unchanged default output |
| D1 | b5 | `cargo test -p rcfd-api --release --test baseline_hashes` (shared files `sim.rs`, `sim/sliding.rs`) | pass, unedited | rule 3 | pass | 1 | unchanged default output |
| D2 | b5 | the named existing test files, unedited (commands 3 and 4 below) and `cargo test -p rcfd-api --release --lib` | 0 failed | rule 2, rule 3 | 0 failed | 1 | unchanged default output |
| S2 | b6 | `git diff --stat 57cceefd <head>` | only the files of "Files" below; no golden, no existing test, no roadmap file | the brief (files owned); rule 3 | as stated | 1 | unchanged default output |
| P1 | b5 | every committed `*.mutation.patch` of `crates/rcfd-api/tests` applies to the head (`git apply --check`) | all apply | rule 16 | all apply | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The registered run, made once, after the commits of the code, the tests and the mutation patch:

0. `python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --release --all-targets -- -D warnings` (rule 7;
   not checks of the table)
1. `cargo test -p rcfd-api --release --test planar_pair_tools_f1147 --test planar_pair_defaults_f1147 -- --nocapture`
   (the head's K0 lines are kept from this output)
2. `cargo test -p rcfd-api --release --lib`
3. `cargo test -p rcfd-api --release --test baseline_hashes --test mesh_preview_adr0732 --test case_facts_adr0737 --test
   case_facts_estimate_adr0812 --test case_facts_estimate_files_adr0844 --test case_facts_estimate_cgrid_adr0846 --test
   sliding_planar_case_f729 --test sliding_case_f303 --test sliding_sector_case_f711 --test ui_byte_identity_adr0730`
4. `cargo test -p rcfd-mcp --release --test list_features_f1026 --test case_facts_adr0737` and `cargo test -p rcfd-cli
   --release --test check_refine_adr0737`
5. S1 on the base copy (`git archive 57cceefd` into the scratch folder, the K0 file copied in, `cargo test -p rcfd-api
   --release --target-dir <scratch>/target-base --test planar_pair_defaults_f1147 -- --nocapture`, the `K0 ` lines of both
   outputs compared by a script in the scratch folder); S2; P1.

After the addendum: `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
--start 1149 docs/roadmap/proposals/1048-F-1147.json` and `python scripts/process_report.py --check`. Each is made once on a
given tree; an output already shown is not made again. No new test is expected above two minutes (the largest mesh built
is 1152 cells; K0 previews 11 shipped cases as ADR 0732's M1 does); none is ignored.

Files: `crates/rcfd-api/src/sim/sliding.rs` (P: three new functions), `crates/rcfd-api/src/sim.rs` (one re-export line),
`crates/rcfd-api/src/mesh_preview.rs` (E), `crates/rcfd-api/src/refine.rs` (R), `crates/rcfd-api/src/facts.rs` (F),
`crates/rcfd-api/src/feature_catalogue.rs` (C), the two new test files and
`crates/rcfd-api/tests/planar_pair_tools_f1147.mutation.patch`, this ADR, `docs/roadmap/proposals/1048-F-1147.json`.

## Negative controls and planned mutations

Controls: NC1 (the old count differs from the run's on PA and PB, so PV2 and FC1 see the planar count) and CAN (CA1's
comparison names the base's catalogue as wrong). NG1 holds the predicate to the cases without the pair.

Mutations, each applied alone by an exact text replacement to one `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run and after
each restore, with a guard that the mutated text is present; each mutant compiled before its run (a mutant that does not
compile is not a run and is reported as such); then `cargo test -p rcfd-api --release --target-dir <scratch>/target-mut
--test planar_pair_tools_f1147 --no-fail-fast -- --nocapture` once. "Caught" means a test named fails.

| Id | Mutation | Reach | Must be caught by |
|---|---|---|---|
| MU1 (committed) | `estimate` gives the old rule on a planar case (the planar branch returns `nx ny`) | the preview limit and the facts' refusal of every planar case | PV2 (PA 320), FC2 |
| MU2 | `count_refinement` leaves out the `stator_nx` edit | refine of PA and PB | RF1 (PA's refined run 896 cells against `cells_after` 1152), RF2 |
| MU3 | `count_refinement` counts `cells` with `build_mesh` on a planar case | refine of every planar case | RF1 (PA 320 against 288), RF2 |
| MU4 | `case_facts` builds `build_mesh` on a planar case | the facts of every planar case | FC1 (PA cells 320, `h_max` 0.05) |
| MU5 | the need of `sliding` back to the base's text | `list_features` | CA1 |
| MU6 | `is_planar` without its generator test (true for any `[mesh.sliding]`) | the annulus cases with `[mesh.sliding]` | NG1 (`cell_estimate` 32 against 128) |
| MU7 | `is_planar` without its `[mesh.sliding]` test (true for any `box_2d`) | every `box_2d` case | NG1 (the `ny = 5` case: 32 against 40) |
| MU8 | `planar_cells` counts the stator with `nx` (ignores `stator_nx`) | the planar cases with `stator_nx` written | PV2 (PA 320, PB 40) |

MU1 is committed as `crates/rcfd-api/tests/planar_pair_tools_f1147.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release --target-dir target/mutation -p rcfd-api --test planar_pair_tools_f1147
pv_mesh_preview_is_the_run_mesh`. That test exists and is not ignored. Before the mutation runs the patch is checked to
apply to the head and the mutant to compile.

## Size

Size (agent): done; 0; 0; 1; 300000

(Expected done: the run's mesh is built by ADR 1035's code; new are a predicate, a count, a mesh function without the
solver and their four callers. No further registration; no heavy run (the largest mesh 1152 cells). One question expected
(Q1 below). Bytes read: the brief's reading list, the code and the tests named above, about 300000.)

## Decision rule

- **done** for F-1147: PV1, PV2 (b1); RF1, RF2 (b2); FC1, FC2 (b3); CA1 (b4); NG1, S1, D1, D2 (b5); S2 (b6) and P1 met in
  the one registered run, with no amendment of this registration; the controls NC1 and CAN held; each of MU1 to MU8 caught
  by a test it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 as a `*_known_miss`
  record with its limit, which needs an amendment), a row met only after an amendment, a row not run, a control not held,
  or a mutation not caught.
- **todo**: a default byte changed (NG1, S1, D1, D2 missed).

## What is not covered

- The facts' mesh of a planar case is the run's mesh at offset 0 without the run's pre-flight (ADR 0112's 70 deg on the
  interface faces): a case the run refuses at its start for that angle still gets facts, as a case refused for a boundary
  condition does today.
- The preview and refine of a planar case with `mesh.transform`: the run's planar mesh is not transformed (`new_sliding`
  refuses a rotation and builds the pair untransformed); the tools follow the run.
- The feature registry's entry `sliding` (its validation items F-303, F-711) is not changed: Q1.
- The message of `check` for a generator `[mesh.sliding]` refuses still names the two annulus generators only (ADR 1035
  kept it; it is an error text, not a tool of this item).

## Open questions taken on the standing instruction

None at registration. One question of scope is expected for the maintainer, written in the addendum: **Q1**, whether the
feature registry's entry `sliding` should name F-729 among its validation items (a change of the registry, read by the
F-1108 to F-1140 tests and by `list_features`' validation field), which this registration leaves out.

## For the lead: roadmap entries

Written in the addendum after the run.

## Amendment 1 (2026-12-05): a defective set-up, written before the corrected run

**What ran.** At the head `e09febe9` (`e09febe9bed4b3726af592037b95d793dca294ba`: the registration `006194d9`, the code
and tests `3427cf27`, the mutation patch `e09febe9`) command 1 of the registered run was made once. The test
`k0_outputs_of_cases_without_the_planar_pair` panicked after 0.03 s, before it printed a line: `Case::parse_toml` of the K0
case `ng:cylindrical_sliding` returned `Err([solver.algorithm: solver.algorithm = "simplec" is not available with
[mesh.sliding] ...])`. Cargo stopped at that failed test binary, so `planar_pair_tools_f1147` did not run: none of PV1 to
NG1 has run.

**The cause.** `Case::parse_toml` runs `Case::semantic_errors` (`case.rs`, `from_json_with`) and refuses a text it finds
fault with; the sliding check is among them, and a text with `[mesh.sliding]` and the default `solver.algorithm`
(`simplec`) is refused. Three set-ups parse such a text: K0's two `ng:` sliding cases, NG1's two annulus cases (the same
texts) and CA1's case per generator (`[mesh] generator = <g>` with `[mesh.sliding]`, refused for every generator). A
defect of the set-up, not of the code under test: the registration wrote the cases' tables, not the solver they need to be
read.

**The correction** (the limits, the expected values and the code under test unchanged):

- K0 and NG1: the texts of the two annulus cases with `[mesh.sliding]` gain `[solver] algorithm = "piso"`, `time_scheme =
  "euler"`. A probe made after the failure and before this amendment, with the registration commit's `rcfd validate` (no
  check of the table): with these lines the cylindrical case's text is refused only for boundary conditions, which
  `rcfd validate` checks after the parse; without them it is refused at the parse.
- CA1 (and CAN, which uses its accepted set): each generator's text gains the same two solver lines, and the diagnostics
  read are those of the parse when it refuses the text, else `Case::semantic_errors` of the parsed case. A generator is
  accepted when no diagnostic at `mesh.generator` says it is not available with `[mesh.sliding]`.
- The tests as registered stay as ignored records (rule 2): `k0_outputs_of_cases_without_the_planar_pair`,
  `ca_catalogue_names_the_generators_the_run_accepts`, `ng_cases_without_the_pair_keep_the_old_rule`. The corrected tests:
  `k0b_outputs_of_cases_without_the_planar_pair` (S1 reads its lines), `cab_catalogue_names_the_generators_the_run_accepts`
  (CA1, CAN), `ngb_cases_without_the_pair_keep_the_old_rule` (NG1). MU5 must be caught by `cab_`, MU6 and MU7 by `ngb_`.
- The corrected command 1: `cargo test -p rcfd-api --release --test planar_pair_tools_f1147 --test
  planar_pair_defaults_f1147 --no-fail-fast -- --nocapture`, made once after this amendment's commit; S1's base run runs
  `k0b_` (the corrected file, copied in). Commands 2 to 5 as registered.

By the decision rule, a row met only after an amendment makes the outcome **partial**: S1 (K0), CA1 and NG1 are such rows
whatever they measure.

## Addendum 1: results (2026-12-05)

The registered run was made at the head `d28535ab` (`d28535ab3891d2d532d5ba0c36379c7ff0e0c49c`: amendment 1's corrected
tests, after the registration `006194d9`, the code and tests `3427cf27`, the mutation patch `e09febe9` and amendment 1
`31483e0b`). Command 1 as registered ran once and stopped at the
defective set-up recorded in amendment 1; the corrected command 1 ran once after the amendment's commit; commands 2 to 5
ran once each. Command 0 (`python scripts/fmt_check.py rcfd-api`: exit 0, 336 files; `cargo clippy -p rcfd-api --release
--all-targets -- -D warnings`: exit 0) was made on the Rust files of the head before its commit and not again.

| Id | Limit | Measured | Met |
|---|---|---|---|
| PV1 | equal, each | PA 288 cells `00561e835531ed78`, PB 34 `aa7cdca42071f78e`, PC0 48 `9d38bf7430347867`, PD 48 `9234e9c8f4f2c062`: hash, counts, patches and the stored mesh equal the run's, no difference | met |
| PV2 | equal, each | `estimate` and `cell_estimate` 288, 34, 48, 48 = the run's cells; zone `rotor` 160, 20, 24, 24 | met |
| NC1 | differs | PA 320 against 288, PB 40 against 34 | met (control held) |
| RF1 | equal, each | cells 288, 34, 48, 48 = the run's; edits as registered (`stator_nx` 16 to 32 and 7 to 14 on PA and PB, none on PC0 and PD); `cells_after` 1152, 136, 192, 192 = the refined run's = `4 cells`; refined zone `rotor` 640, 80, 96, 96 | met |
| RF2 | as stated | cells 288, `cells_after` 1152, the three edits, applied; `stator_nx` then 32; the session's preview 1152 cells, equal to the refined text's run mesh | met |
| FC1 | equal; `h` `<= 1e-12` relative | cells, bounds, `two_d` equal on all four; `h_min`, `h_max` PA 0.05, 0.0625 (2.5e-15, 4.4e-16), PB 0.1, 1/7 (9.7e-16, 7.8e-16), PD 1/12 (3.3e-16, 5.0e-16) | met |
| FC2 | as stated | at 288 the facts (288 cells); at 287 `TooLarge { cells: 288, limit: 287 }` | met |
| CA1 | the sets equal; both phrases | 16 values of `mesh.generator`; named and accepted both `{annulus_3d_cylindrical_interface, annulus_3d_sector_cylindrical_interface, box_2d}`; both phrases present | met after amendment 1 (`cab_`) |
| CAN | the sets differ | the base's need names the two annulus generators only | met (control held) |
| NG1 | as stated | `has_planar_sliding` false on all four; `cell_estimate` 32, 40, 128, 128 = `build_mesh`'s; facts and refine cells 32 and 40, edits `mesh.nx`, `mesh.ny` | met after amendment 1 (`ngb_`) |
| S1 | one line differs, the need only | 181 `K0 ` lines on each side (29 cases, 41 catalogue entries); one line differs, `K0 catalogue sliding`, and it is the base's line with the need text replaced | met after amendment 1 (`k0b_`) |
| D1 | pass, unedited | `baseline_hashes` 3 passed, 0 failed, 1 ignored | met |
| D2 | 0 failed | `--lib` 160 passed; command 3: 10 files, 0 failed (`case_facts_estimate_adr0812` E2's timing held, 99.4 s for the file); command 4: `list_features_f1026` 7 passed, `check_refine_adr0737` 1 passed, `rcfd-mcp`'s `case_facts_adr0737` **1 failed** (`c2_dry_run_writes_nothing_and_its_set_is_the_runs`), 2 passed | **missed** |
| S2 | the listed files | 10 files at the head: the six source files, the two test files, the patch and this ADR (the proposal file is added in this addendum's commit); no golden, no existing test, no roadmap file | met |
| P1 | all apply | 60 of 60 | met |

**The miss of D2, diagnosed.** `c2_dry_run_writes_nothing_and_its_set_is_the_runs` panicked in its set-up, in
`crates/rcfd-mcp/tests/common/mod.rs` line 147 (`binaries()`), before any tool call: `rcfd-runner.exe missing: the project
run tools need it next to rcfd-mcp (cargo build -p rcfd-cli -p rcfd-runner)`. The target folder of this work is new and
`rcfd-runner` had not been built in it; the test needs that binary beside `rcfd-mcp`. Its cause is the build of the run,
not the code of this item (the panic is before `case_facts` or `start_run` is called). It was not run again. The other two
tests of the file (`case_facts_of_project_cases`, `refine_case_mesh_writes_through_edit_case`) passed.

Deviations:

1. Amendment 1 (a defective set-up of K0, CA1 and NG1; command 1 stopped at K0 before the tools file ran).
2. Commands 3 and 4 were run with `--no-fail-fast` (so that every named file ran whatever one gave); no test differs by it.
3. The mutation driver stopped once before MU5 was applied: its anchor for MU5 had a wrong escape (no match, nothing
   changed, the copy clean). The anchor was corrected and MU5 to MU8 ran then; no mutant ran twice.

Mutations (each on the `git archive` copy of `d28535ab`, guarded, compiled, run once, restored clean):

| Id | Caught by (failed tests and checks) |
|---|---|
| MU1 (committed) | `pv_` (PV2: PA 320, PB 40), `fc_` (FC2: refused at 288 with 320) |
| MU2 | `rf_` (RF1: PA's refined run 896 against 1152, PB 108 against 136; RF2) |
| MU3 | `rf_` (RF1: PA 320 against 288, PB 40 against 34; RF2) |
| MU4 | `fc_` (FC1: PA 320 cells, `h_max` 0.05; PB 40; FC2) |
| MU5 | `cab_` (CA1: `box_2d` not named) |
| MU6 | `ngb_` (NG1: the two annulus cases 32 against 128) |
| MU7 | `ngb_` (NG1: `box_2d` 8 x 5 gives 32 against 40; 8 x 4 named planar) |
| MU8 | `pv_` (PV2: PA 320, PB 40), `fc_` (FC2) |

Each mutation was caught by a test the registration (with amendment 1) names for it.

Files changed against 57cceefd: `crates/rcfd-api/src/sim.rs` (lines 61 and 63 to 65 added: the re-export),
`crates/rcfd-api/src/sim/sliding.rs` (lines 271 to 304 added: `is_planar`, `planar_cells`, `planar_mesh`; nothing existing
changed), `mesh_preview.rs`, `refine.rs`, `facts.rs`, `feature_catalogue.rs`, the two test files, the patch, this ADR and
the proposal file. Goldens: none touched, no additive edit needed (no schema key, tool or help line added).

Not run: `npm test` of `apps/studio-web` (not touched).

Size (actual): partial; 0; 0; 1; 330000

Decision by the registered rule: **partial**. Every row of the table met but D2, whose one failure is diagnosed as the run's
missing `rcfd-runner` binary; CA1, NG1 and S1 were met only after amendment 1; the controls held; each of MU1 to MU8 was
caught by a test it must be caught by. The defaults are bit-identical by D1, NG1 and S1.

### Open questions for the maintainer

- **Q1. The feature registry's entry `sliding`.** Its validation items are F-303 and F-711; `list_features` shows them.
  Options: (a) leave the registry as it is (this item changed the catalogue's need text only); (b) add F-729 to the items
  (a registry change, shown by `list_features`, read by the F-1108 to F-1140 registry tests). Recommendation: (b), as a
  one-line change in the lead's next registry item, since F-729 is done and the run accepts the planar pair.
- **Q2. The rerun that closes F-1147.** Options: (a) the lead takes D2 from the full run of the merge (where `rcfd-runner`
  is built) and the rows met after amendment 1 as they stand; (b) a follow-up registered under F-1147 (rule 13) runs the
  corrected checks unamended with the binaries built. Recommendation: (b), as the other unamended re-runs of the campaign.

### For the lead: roadmap entries

> Status of F-1147: partial.

> Note: ADR 1048, 2026-12-05, partial: on a case with the planar sliding pair ([mesh.sliding] on box_2d) the mesh preview's and the case facts' cell count, refine x2 (stator_nx doubled with nx and ny) and the case facts (cells, bounds, thicknesses) are the run's mesh's (288, 34, 48, 48 cells, refinements 4x exactly), and list_features' need of sliding names box_2d as the run accepts it; cases without the pair give the same bytes (181 lines at base and head, the catalogue's need the one change; baseline_hashes unchanged); met after amendment 1 (a set-up defect), and one named existing test missed for a binary not built; MU1 to MU8 caught.

> Gap: CA1, NG1 and S1 of ADR 1048 were met only after amendment 1 (Case::parse_toml refuses [mesh.sliding] with the default simplec), and in its registered run rcfd-mcp's case_facts_adr0737 c2 failed in its set-up because rcfd-runner was not built beside rcfd-mcp in the agent's target folder; an unamended run of the corrected checks with the binaries built would close the item.
