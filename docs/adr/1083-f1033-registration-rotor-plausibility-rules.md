# ADR 1083: F-1033 registration: plausibility rules for rotor set-ups, reported by validate_case

Status: **REGISTERED 2026-12-05, written before any code of F-1033 and before any run of its checks.** Before this text
nothing of this record was written in the repository and nothing of it was compiled or run: the files under "What was
read" were read, the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` was made at the base,
and `rcfd validate` of that build was run on the candidate seeds in the scratch folder (it does not call
`validate_case.rs`; it confirms that each seed reads, builds its mesh and sets up). Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1033-rotor-plausibility-rules.md` ([the brief](briefs/f1033-rotor-plausibility-rules.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1033-rotor-plausibility-rules`, fixed base 3565f134a (the lead's brief commit on main 974002582; every file comparison
of this record is against that base and the head, never `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f1033-rotor-plausibility-rules-scratch`, with its own `CARGO_TARGET_DIR` (`target`),
`CARGO_BUILD_JOBS=8` and `TMP`/`TEMP` in it.

Size (agent): done; 0; 0; 0; 260000

## The item

F-1033's acceptance, read from `docs/roadmap.json` by a script, split into clauses:

- **c1** Rules in the F-240 format, reported by validate_case.
- **c2** A mesh whose sidecar says `length_unit` unknown, or whose extent in the stated unit lies outside a range registered
  before the run, is an error for a case that uses it without an explicit `mesh.scale`; a mesh without a sidecar raises
  nothing.
- **c3** A rotating source or sliding interface whose axis and angular velocity sign are not set explicitly is a warning.
- **c4** An angular velocity whose tip speed is plausible read as rpm and implausible read as rad/s, by a range registered
  before the run, is a warning.
- **c5** A periodic sector with gravity or inflow off its axis is a warning.
- **c6** A transient rotor step turning more than a limit taken from a source read in the registration (ADR 0932 cites
  arXiv 2305.03840 for 5 degrees) is a warning.
- **c7** Each rule fires on a seeded case and the shipped examples fire no error rule.
- **c8** No turbine-specific key is added.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 1018 in full; ADR 0932 lines 140 to 270 (the scoping of
`turbine-plausibility-rules`, its risks and open questions); `docs/roadmap.json`'s entries F-240, F-1024, F-1029 to F-1033
(by a script). Code, at the base: `crates/rcfd-api/src/validate_case.rs` lines 1 to 100 (`Input`, `Report`, `diag`),
479 to 600 (`rotate`, `pairs`) and 600 to 840 (`coded`, `read_flow`, `flow`); `crates/rcfd-api/src/rules.rs` lines 1 to
600 (the F-240 engine: `RuleSet::parse`, `evaluate`, the `$mesh.` context, `each`, `first_of`, `{name}`);
`crates/rcfd-api/src/schema.rs` lines 270 to 305 (`mesh.file`, `mesh.scale`, `mesh.sliding`, `mesh.periodic_pairs`), 350
(`physics.gravity`), 505 to 520 (boundary `velocity`, `velocity_value`), 865 to 925 (`solver.algorithm`, `solver.dt`) and
2095 to 2140 (the `sources` table: `type`, `zone`, `box_min`, `box_max`, `cell_zone`, `rotation_origin`, `rotation_axis`,
`angular_velocity`); `crates/rcfd-api/src/sim/sliding.rs` lines 49 to 120 (the `[mesh.sliding]` schema: the rotor turns
about +z through the origin, no axis key); `crates/rcfd-api/src/periodic_pairs.rs` lines 26 to 70;
`crates/rcfd-api/src/sim.rs` lines 690 to 800 (`build_mesh`, the mesh file path `base_dir.join(mesh.file)`, `mesh.scale`);
`crates/rcfd-api/src/mesh_transform.rs` lines 250 to 300; `crates/rcfd-mesh/src/mesh.rs` (the public functions, `Zone`,
`PeriodicRotation`), and `crates/rcfd-mesh/src/gen.rs` lines 761 and 961 (the sector generators set a periodic rotation
about +z); `crates/rcfd-workspace/src/import_report.rs` lines 1 to 60 (`LENGTH_UNITS`, `SIDECAR_SUFFIX` `.import.json`) and
`crates/rcfd-workspace/src/meshes.rs` lines 500 to 560 (the sidecar `meshes/<name>.import.json`: `form`, `mesh`,
`length_unit`, ...); `crates/rcfd-core/src/units.rs` lines 160 to 200 (the factors of `m`, `in` and `rpm`);
`crates/rcfd-mcp/tests/validate_case_corrected_f1032.rs` lines 1 to 330, 520 to 810 (its harness and V3, V7 to V10:
V3 compares only codes that start with `SV` or `MT` with `rules::check_case`); the seed cases `c01` and `b05`;
`crates/rcfd-api/tests/errors_catalogue_adr0730.rs` lines 1 to 80 (numeric codes only); the example case
`example-projects/axial-fan/cases/fan01-passage-upwind.toml` and the list of the 13 example cases;
`docs/fan-project-breakdown.md` line 33; `docs/validation-data.md` lines 134, 210, 249, 267, 279, 292;
`docs/adr/0075-wave34d-rotating-machinery-data-and-mesh-study.md` lines 45 to 60; `docs/adr/0351-...` line 220;
`docs/process/tolerances.md`; `scripts/process_report.py` lines 525 to 570.

The published source, fetched and read (the PDF of arXiv:2305.03840, its text extracted with `pdftotext`, saved in the
scratch folder as `src2305/p.txt`): R. Ellis, J. Bowman, M. Allmark, S. Bhushan, D. Thompson, A. Mason-Jones,
T. O'Doherty, "Comparison of numerical software for predicting the performance of a horizontal axis tidal turbine",
arXiv:2305.03840 (2023). Section II-C.1 ("CFX"), pages 3 to 4: "The time step used for the unsteady simulation was
0.003 s and was based on the minimum cell size of 0.003 m applied to the tip of the blades and the inlet velocity of
1 m s-1. ANSYS also recommend that there should be less than 5° of rotation per time step. With a value of 0.003 s the
maximum rotation seen at the highest TSR value was less than 2.5°. A complete time step convergence study was not done
as part of this study." Section IV-B ("Numerical Comparison"): "The small time step used corresponds to a rotation of
1.5° per time step." The paper states the 5 degrees as a recommendation it attributes to the vendor of the code it
compares; it does not derive it, and its own runs stayed at 2.5 degrees and below without a step study. No vendor
document was read; the paper is the source of the number here (see D6 and open question 1).

## Design

**D1, where the rules live.** A new module `crates/rcfd-api/src/rotor_rules.rs` and a new rule file
`crates/rcfd-api/rules/rotor_rules.json` in the F-240 format (`"format": "rcfd-setup-rules"`, `"version": 1`), parsed by
`rules::RuleSet::parse` and evaluated by `RuleSet::evaluate`, both unchanged. The module computes the facts the rules need
(D2 to D6) into one JSON object and passes it to `evaluate` as the context the F-240 grammar reads under `$mesh.`; every
limit of this record is a value in the rule file, not in code. The rule ids are RP101 to RP105 (rotor plausibility); they
do not start with `SV` or `MT`, so ADR 1018's V3 comparison with `rules::check_case` sees none of them. Each diagnostic
takes `validate_case`'s form (ADR 1007 D9: `code`, `severity`, `check` = `rotor`, `path`, `region`, `message`,
`suggestion`, and `line` in a TOML case), with the measured numbers added to the message. Two lines outside the new
files: `pub mod rotor_rules;` in `crates/rcfd-api/src/lib.rs`, and one call at the end of `validate_case::flow`, before
its `Report`, that appends the module's diagnostics. Nothing else changes: `rcfd validate`, `rcfd check`, `rcfd run`,
`rules::check_case`, the F-240 rule set and its mesh context keep their bytes. The module reads the case text itself for
what the file writes (TOML or JSON, as `validate_case` reads it); "written" below means the key is present in the file.

**D2, RP101 (error, category mesh), the length unit (c2).** Only for `mesh.source = "file"`. The sidecar is the file
`<mesh.file>.import.json` beside the mesh (`SIDECAR_SUFFIX` of F-1024, ADR 0990), resolved as `build_mesh` resolves the
mesh (`base_dir.join(mesh.file)`, or the path itself when absolute) and passed through the caller's `confine` first; a
sidecar that is absent, refused, unreadable or not a JSON object with a string `length_unit` raises nothing. Facts:
`sidecar` true, `unit` the `length_unit`, `explicit_scale` whether the file writes `mesh.scale`, and, when the unit is
`m`, `cm`, `mm` or `in` and the mesh built, `extent_m`, the largest side of the axis-aligned bounding box of the built
mesh's points times the unit's factor (1, 1e-2, 1e-3, 0.0254: `rcfd_core::units`, units.rs lines 164 and 185 with the
SI prefixes c and m). Without an explicit scale the built mesh is the file's (scale 1); a `mesh.transform` turns it about
z, which changes the box's largest side by at most a factor of the square root of 2, small against the window. The rule
fires when `sidecar` and not `explicit_scale` and (the unit is not one of `m`, `cm`, `mm`, `in`, or `extent_m` is below
1e-3 m, or above 1e3 m); path `mesh.file`.

The window [1e-3 m, 1e3 m] is the range the acceptance hands to this registration. Reasoning: the repository's rotors run
from 120 mm (the fan of `docs/validation-data.md` line 279) and the 40 mm lower end of the computer-fan regime
(`docs/fan-project-breakdown.md` line 33) to the 1.22 m NASA rotor (tip radius 61.0 cm, `docs/validation-data.md` line
134), and ADR 0932's wind turbine is larger still with no size in the repository; a domain is a few rotor diameters. The
window is wide so that no correctly stated mesh of these is refused: it holds a 40 mm object by a factor of 40 and leaves
three decades above a 1.22 m rotor. It catches a file written in metres and stated as mm for any object under 1 m (the
fans), and a file in mm stated as m for any object over 1 km. It cannot catch a 120 mm fan written in mm and stated as m
(120 m lies inside); that error is left to `unknown` (see "Not covered").

**D3, RP102 (warning, category setup), axis and sign (c3).** A rotating source is `sources.<n>` with `type` `rotating_frame`
or `mrf`; its rule fires when the file does not write `sources.<n>.rotation_axis` (the default +z) or does not write
`sources.<n>.angular_velocity` (the sign then is the default's); path the first of these not written. A sliding interface
is a written `[mesh.sliding]` table without `[mesh.sliding.planar]` (the planar slider translates and has no rotation,
ADR 1035). Its axis is fixed to +z through the origin by the generator (`sim/sliding.rs` line 57) and has no key; the
acceptance adds none (c8). So for it the axis counts as set by the generator and the rule asks for
`mesh.sliding.angular_velocity` written; path `mesh.sliding.angular_velocity`. This reading is taken on the maintainer's
standing instruction of 2026-11-26 (take the recommendation): the alternative, a warning on every sliding case for a key
that cannot be written, would fire on every correct set-up.

**D4, RP103 (warning, category setup), rpm read as rad/s (c4).** For each rotor of D3 whose `angular_velocity` is written as
a plain number (a string with a unit, such as `"3000 rpm"`, states its unit and is not checked): `omega` the resolved
value in rad/s; `R` the largest distance from the rotation axis (origin and direction of the source, or +z through the
origin for the sliding rotor) of a node of the rotor's cells: zone `all` every cell, `box` the cells whose centres lie in
`[box_min, box_max]`, `cell_zone` the zone's cells, the sliding rotor the cell zone `rotor` of its generator; a `register`
zone, a missing zone or an unbuilt mesh gives no `R` and no check. Then `tip_rad` = abs(omega) R and `tip_rpm` =
abs(omega) (2 pi / 60) R (the `rpm` factor, units.rs line 192). The rule fires when `tip_rpm` lies in [5, 102] m/s and
`tip_rad` is above 102 m/s; path `<rotor>.angular_velocity`.

The band [5, 102] m/s, the range the acceptance hands to this registration: its upper end is the regime bound of ADR
0075 (criterion 1, line 52: "relative tip Mach number below 0.3", because the rotating-frame solver is incompressible)
with the speed of sound of air c = 340 m/s that the repository's acoustic records use (ADR 0351 line 220), 0.3 x 340 =
102 m/s; its lower end is the lowest tip speed of the computer-fan regime, 5 m/s (`docs/fan-project-breakdown.md`
line 33). The repository's recorded rotors lie inside (9.6 to 61 m/s, `docs/validation-data.md` lines 134, 210, 249, 267,
279, 292), and so does the shipped fan example: omega 155.61 rad/s and r_tip 0.2475 m give 38.5 m/s read as rad/s and
4.03 m/s read as rpm, so it does not fire. Since `tip_rad` = (60 / (2 pi)) `tip_rpm` = 9.549 `tip_rpm`, the rule fires
exactly for `tip_rpm` in (10.68, 102] m/s.

**D5, RP104 (warning, category setup), a sector with gravity or inflow off its axis (c5).** A periodic sector is a built
mesh with a cyclic patch that carries a periodic rotation (the sector generators, gen.rs lines 761 and 961, the fan
meshes, and `mesh.periodic_pairs` of type rotational); its axis `a` is that rotation's unit axis (the first such patch in
mesh order). The vectors checked: `physics.gravity`, and `boundaries.<b>.velocity_value` of every boundary whose
`velocity` is `fixed` or `freestream` and that writes no `velocity_expression_x`, `_y` or `_z` (a profile by expression is
not uniform and is not checked). A non-zero vector `v` is off the axis when the norm of v - (v . a) a exceeds 1e-6 times
the norm of v. First principles: a rotation about `a` by an angle that is not a multiple of 2 pi leaves a uniform vector
unchanged exactly when the vector is parallel to `a`, so the periodic condition of a sector holds for uniform gravity and
inflow only on the axis. The relative tolerance 1e-6 is that of ADR 1007 D4 (`PAIR_TOL`, validate_case.rs line 30),
far above rounding and far below any intended tilt (1e-6 rad is 5.7e-5 degrees). Facts per vector, keyed by its path:
`perp` the ratio above; the rule fires for `perp` above 1e-6; path the vector's own path.

**D6, RP105 (warning, category solver), degrees per step (c6).** For the sliding rotor of D3 (its mesh turns every step;
`[mesh.sliding]` is transient piso or pimple, `sim/sliding.rs` line 52): `deg_per_step` = abs(`mesh.sliding.angular_velocity`)
x `solver.dt` x 180 / pi, with `solver.dt` the resolved step (with an adaptive step it is the cap or the first step). The
rule fires when `deg_per_step` exceeds 5 degrees; path `solver.dt`. The limit 5 degrees is from Ellis et al. 2023,
arXiv:2305.03840, section II-C.1, pages 3 to 4, as quoted above, read in this registration; the paper attributes it to the
vendor of the code it used and runs at 2.5 degrees and below. A rotating source (`rotating_frame`, `mrf`) is not checked:
its mesh does not turn, and the passage quoted is about the sliding mesh's rotation per step.

**D7, messages and suggestions.** Each message names what fired and gives the numbers (unit and extent; the two tip
speeds; the off-axis ratio and the axis; degrees per step); each suggestion names the change (write `mesh.scale` or
re-import with `length_unit`; write `rotation_axis` and a signed `angular_velocity`; write the rate with its unit, e.g.
`"3000 rpm"`; put gravity and inflow on the sector's axis or use the full annulus; lower `solver.dt`).

## Checks

The new test file `crates/rcfd-mcp/tests/rotor_rules_f1033.rs` (header `ADR 1083`, `F-1033`) calls the tool through
`McpServer` with the project policy, as ADR 1018's file does, on a project made in the scratch folder of the test from
the seed folder `crates/rcfd-mcp/tests/rotor_rules_f1033/` (cases, and sidecars beside copies of the mesh
`crates/rcfd-io/tests/data/region_roles/rotor_stator_360` named `rs_unknown`, `rs_mm` and `rs_m`; the mesh itself with
no sidecar as `rotor_stator_360`). Every case is called once; each test prints its numbers and `met` or `MISSED` before
its one assertion. "Fires at P" means a diagnostic with the rule's code, its severity and path P is in the answer;
"does not fire" means no diagnostic with that code.

The seeds, each run through `rcfd validate` of the set-up build before this registration (output under "Seed check"):

| Seed | Set-up | Expected |
|---|---|---|
| L1 | `rs_unknown` (sidecar `length_unit` `unknown`), no `mesh.scale` | RP101 error at `mesh.file` |
| L2 | `rs_mm` (sidecar `mm`; the box's largest side 0.2942 in file units, 2.942e-4 m) | RP101 error at `mesh.file` |
| L3 | `rs_m` (sidecar `m`, 0.2942 m) | no RP101 |
| L4 | `rs_unknown` with `mesh.scale = 1.0` written | no RP101 |
| L5 | `rotor_stator_360`, no sidecar (ADR 1018's `c01` set-up) | no RP code at all |
| A1 | L5 with `rotating_frame` on cell zone `rotor`, `angular_velocity = 10.0`, no `rotation_axis` | RP102 at `sources.spin.rotation_axis` |
| A2 | as A1 with `rotation_axis = [0, 0, 1]` and no `angular_velocity` | RP102 at `sources.spin.angular_velocity` |
| A3 | `annulus_3d_cylindrical_interface` (r_in 0.05, r_interface 0.075, r_out 0.1), `[mesh.sliding]` with `rotor_walls` only, piso, euler, dt 0.005 | RP102 at `mesh.sliding.angular_velocity` |
| A0 | as A1 with both written | no RP102 |
| T1 | as A0 with `angular_velocity = 3000.0` (R 0.1 m: 300 m/s read as rad/s, 31.42 m/s read as rpm) | RP103 at `sources.spin.angular_velocity` |
| T2 | as T1 with `angular_velocity = "3000 rpm"` | no RP103 |
| T3 | as A0 with `angular_velocity = 314.0` (31.4 m/s and 3.29 m/s) | no RP103 |
| S1 | `annulus_3d_sector` (30 degrees, about +z), `gravity = [0, -9.81, 0]`, inflow on `zmin` `[0, 0, 1]` | RP104 at `physics.gravity` only |
| S2 | as S1 with `gravity = [0, 0, -9.81]` and inflow `[1, 0, 1]` (ratio 0.7071) | RP104 at `boundaries.zmin.velocity_value` only |
| S0 | as S1 with `gravity = [0, 0, -9.81]` and inflow `[0, 0, 1]` | no RP104 |
| D1 | as A3 with `angular_velocity = 10.0` and dt 0.01 (0.1 rad, 5.730 degrees) | RP105 at `solver.dt` |
| D0 | as D1 with dt 0.005 (2.865 degrees) | no RP105, no RP102 |

Arithmetic beforehand: rotor_stator_360's points (read from its `points` file by a script) span x and y in
[-0.14712, 0.14712] and z in [0, 0.05], so the box's largest side is 0.29424 in file units; its rotor block runs from
r = 0.05 to r = 0.1 (the interface; the stator to 0.15), so R = 0.1 m for the zone `rotor`. T1: 3000 x 0.1 = 300 m/s,
3000 x 0.104720 x 0.1 = 31.42 m/s. T3: 31.4 m/s and 3.288 m/s. A1, A0: omega 10 gives 1 m/s and 0.105 m/s (no RP103).
D1: 10 x 0.01 = 0.1 rad = 5.7296 degrees; D0: 2.8648 degrees; their tip speeds 0.75 m/s and 0.0785 m/s (no RP103).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c2 | L1 and L2 fire RP101 as error at `mesh.file`; L3, L4, L5 do not; L5 has no RP code (`r1_length_unit_unknown_or_out_of_range_is_an_error`) | 2 of 2 fire; 0 of 3 controls fire | the acceptance (c2, c7); the window of D2 | 2 of 2; 0 of 3 | 1 | code verification |
| R2 | c3 | A1, A2, A3 fire RP102 as warning at their paths; A0 and D0 do not (`r2_axis_and_sign_not_written_is_a_warning`) | 3 of 3 fire; 0 of 2 controls fire | the acceptance (c3, c7) | 3 of 3; 0 of 2 | 1 | code verification |
| R3 | c4 | T1 fires RP103 as warning at `sources.spin.angular_velocity`; T2, T3, A0 do not (`r3_rpm_read_as_rad_s_is_a_warning`) | 1 of 1 fires; 0 of 3 controls fire | the acceptance (c4, c7); the band of D4 from ADR 0075 line 52, ADR 0351 line 220, fan-project-breakdown.md line 33 | 1 of 1; 0 of 3 | 1 | code verification |
| R4 | c5 | S1 fires RP104 at `physics.gravity` and not at a velocity; S2 at `boundaries.zmin.velocity_value` and not at gravity; S0 does not (`r4_sector_with_gravity_or_inflow_off_axis_is_a_warning`) | 2 of 2 fire at their path only; 0 of 1 control fires | the acceptance (c5, c7); the tolerance of ADR 1007 D4 | 2 of 2; 0 of 1 | 1 | code verification |
| R5 | c6 | D1 fires RP105 as warning at `solver.dt`; D0 does not (`r5_degrees_per_step_over_the_limit_is_a_warning`) | 1 of 1 fires; 0 of 1 control fires | the acceptance (c6, c7); 5 degrees from arXiv:2305.03840 section II-C.1 | 1 of 1; 0 of 1 | 1 | code verification |
| R6 | c7 | the 13 shipped example cases through the tool: diagnostics with an RP code and severity error (`r6_shipped_examples_fire_no_error_rule`) | 0 | the acceptance (c7) | 0 | 1 | unchanged default output |
| U1 | c1 | the rule file parses by `RuleSet::parse` with ids RP101 to RP105 in order, RP101 an error and the others warnings; on a hand-made context RP101 fires for `extent_m` 2e3 and 5e-4 and not for 0.5 (`u1_rule_file_is_f240_and_the_window_holds`, unit test in `rotor_rules.rs`) | equal | the acceptance (c1); the window of D2 | equal | 1 | code verification |
| K1 | c8 | `rcfd schema` of the head's release build against the same of the base's set-up build (saved as `base-rcfd.exe` in the scratch folder) | equal bytes | the acceptance (c8); the tolerance table, row "Bit-identity of default output" (exact) | equal | 1 | unchanged default output |
| E1 | c1 | `cargo test -p rcfd-mcp --release --test validate_case_corrected_f1032 -- --test-threads=1` | 0 failed | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| E2 | c1 | `cargo test -p rcfd-mcp --release --test validate_case_f1032 -- --test-threads=1` | 0 failed; 4 ignored as at the base | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| E3 | c8 | `cargo test -p rcfd-mcp --release --test golden_every_tool_f1001` | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| DE | c1 | `cargo test --release --lib -p rcfd-api -p rcfd-mcp` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | c1 | `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| N1 | c1, c8 | at the head H: `git diff --name-only 3565f134a H` names only the owned files; `git diff 3565f134a H -- crates/rcfd-api/src/lib.rs crates/rcfd-api/src/validate_case.rs` adds one line each and removes none; `git diff 3565f134a H` of `crates/rcfd-api/src/schema.rs`, `crates/rcfd-api/rules/setup_rules.json`, `crates/rcfd-mcp/tests/golden` and `crates/rcfd-api/tests` is empty | as stated | rule 2; rule 3; the brief | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/rotor_rules.rs` (new); `crates/rcfd-api/rules/rotor_rules.json`
(new); one line in `crates/rcfd-api/src/lib.rs`; one line in `crates/rcfd-api/src/validate_case.rs`;
`crates/rcfd-mcp/tests/rotor_rules_f1033.rs` (new); `crates/rcfd-mcp/tests/rotor_rules_f1033/` (new);
`crates/rcfd-mcp/tests/rotor_rules_f1033.mutation.patch` (new); `docs/roadmap/proposals/1083-F-1033.json`. No golden,
hash table or existing test changes, so no additive golden edit is asked for.

**The registered run**, each command once, in the worktree with the environment above. Before it, on the code commit C:
`python scripts/fmt_check.py rcfd-api rcfd-mcp` and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`.

1. On C: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; then
   `cargo test -p rcfd-mcp --release --test rotor_rules_f1033 -- --test-threads=1 --nocapture` (R1 to R6); K1.
2. On C: `cargo test --release --lib -p rcfd-api -p rcfd-mcp` (DE, with U1); E1; E2; E3; B1.
3. The mutations, on a copy.
4. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1159 docs/roadmap/proposals/1083-F-1033.json`;
   `python scripts/process_report.py --check`; that every committed `*.mutation.patch` still applies (`git apply --check`,
   the one of canvas-f1150 failing at the base already).

## Negative controls and mutations (rule 16)

Negative controls: L3, L4, L5, A0, D0, T2, T3, S0 (in R1 to R5) and the 13 examples (R6).

Each mutation is run once on a new `git archive` copy of C under the scratch folder (`copy1083`, a path without the word
for test folders), with `--target-dir target/mutation`, the mutated text checked present by a guard before the build,
compiled first (`cargo test --no-run` of the new file; a mutation that does not compile is not a run), and then the named
catcher alone.

| Id | Mutation | Caught by |
|---|---|---|
| MU1 | D2: the sidecar suffix `.import.json` becomes `.json` | R1 (L1, L2 do not fire) |
| MU2 | D2: `explicit_scale` always false | R1 (L4 fires) |
| MU3 | D3: `rotation_axis` of a source counted as written always | R2 (A1 does not fire) |
| MU4 | D4: a rate written with its unit counted as a plain number | R3 (T2 fires) |
| MU5 | D4: the rpm factor 2 pi / 60 replaced by 1 | R3 (T1 does not fire) |
| MU6 | D5: the off-axis part taken as the on-axis part (v . a) a | R4 (S0 fires) |
| MU7 | D6: degrees per step computed in radians (the factor 180 / pi left out) | R5 (D1 does not fire) |
| MU8 | D1: the call in `validate_case::flow` removed | R1 |

MU7 is committed as `crates/rcfd-mcp/tests/rotor_rules_f1033.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test rotor_rules_f1033 r5_degrees_per_step_over_the_limit_is_a_warning`.

## Decision rule

Done for F-1033 if every check of this record (R1 to R6, U1, K1, E1 to E3, DE, B1, N1) is met in its registered run with
no amendment, the defaults are bit-identical (K1, E1 to E3, DE, B1, N1) and each mutation MU1 to MU8 is caught by its
named check; partial otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item
partial.

## Not covered

- The extent window cannot tell a mesh in mm stated as m from a large object (D2): a 120 mm fan so stated reads 120 m.
  Only `unknown` guards that, and only for meshes imported with a sidecar (ADR 0932, "Units").
- `rcfd validate`, `rcfd check` and `rcfd run` do not report the RP rules; the acceptance asks for validate_case only.
- Rotating walls (`wall_rotation_rate`), `dynamic_mesh` rotation, a transient rotating source's frame (D6) and a rotor
  on a `register` zone (D4) are not checked; nor inflow given by expressions (D5).
- A sector with more than one rotation axis is checked against the first.

## Seed check

The candidate seeds were run with `rcfd validate` of the set-up build in the scratch project `seedcheck` (cases in
`cases/`, meshes in `meshes/`):

Each of the 17 seeds (L1 to L5, A0 to A3, T1 to T3, S0 to S2, D0, D1) gave exit 0 and the one line "cases/<seed>.toml: ok" (for example "cases/t2.toml: ok", so `"3000 rpm"` reads; "cases/d1.toml: ok", so the sliding set-up builds and sets up). `rcfd schema` of the same build gave 378 968 bytes, saved as `schema-base.txt` for K1.

## Open questions for the maintainer

1. **The source of the 5 degrees (rule 4).** The paper read is not vendor documentation, but it states the limit as the
   vendor's recommendation and does not derive it. Options: (a) keep 5 degrees with the paper as its source, as ADR 0932
   and the acceptance name it, a warning only (recommended: the rule informs and refuses nothing, and the paper's own runs
   at 1.5 and 2.5 degrees support a limit of that order); (b) take the limit from a derivation such as a Courant number of
   the interface faces' motion, a follow-up item. Taken: (a), on the maintainer's standing instruction of 2026-11-26.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: 6c3a65584 this
registration, alone; a256ead4d the code (`rotor_rules.rs`, `rules/rotor_rules.json`, one line each in `lib.rs` and
`validate_case.rs`), the test file and its seed folder; 98bf6a57c the committed mutation (MU7); then the results commit
(this addendum and the proposal file). Before the code commit: `python scripts/fmt_check.py rcfd-api rcfd-mcp` clean
(after `rustfmt` of the two new Rust files) and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings` clean
(after one `clone` on a `Copy` type was replaced). The steps ran on a256ead4d, each command once (logs `step1-test.log`,
`step1.out`, `de.log`, `e1.log`, `e2.log`, `e3.log`, `b1.log`, `mutations1083.log` in the scratch folder).

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | 2 of 2 fire; 0 of 3 controls | 2 of 2 (L1 unknown; L2 mm, extent 2.94e-4 m) as error at `mesh.file`; L3, L4 no RP101; L5 no RP code | met |
| R2 | 3 of 3 fire; 0 of 2 controls | 3 of 3 at `sources.spin.rotation_axis`, `sources.spin.angular_velocity`, `mesh.sliding.angular_velocity`; A0, D0 none | met |
| R3 | 1 of 1 fires; 0 of 3 controls | T1 fires (R 0.1000 m: 300.0 m/s as rad/s, 31.42 m/s as rpm); T2, T3, A0 none | met |
| R4 | 2 of 2 at their path only; 0 of 1 control | S1 at `physics.gravity` (normal part 1.0000), S2 at `boundaries.zmin.velocity_value` (0.7071), axis +z of `theta_min`; S0 none | met |
| R5 | 1 of 1 fires; 0 of 1 control | D1 at `solver.dt`, 5.7296 degrees per step; D0 none | met |
| R6 | 0 | 13 example cases, no RP diagnostic of any severity | met |
| U1 | equal | ids RP101 to RP105; RP101 error, the others warnings; RP101 fires for 2e3 and 5e-4, not for 0.5 | met |
| K1 | equal bytes | `rcfd schema` 378 968 bytes at the base and at a256ead4d, `cmp` equal | met |
| E1 | 0 failed | 11 passed, 0 failed, 0 ignored | met |
| E2 | 0 failed; 4 ignored | 6 passed, 0 failed, 4 ignored | met |
| E3 | 0 failed | 1 passed, 0 failed | met |
| DE | 0 failed | `rcfd-api` lib 161 passed, 5 ignored; `rcfd-mcp` lib 18 passed, 1 ignored; 0 failed | met |
| B1 | 0 failed | 3 passed, 0 failed, 1 ignored | met |

N1, `docs_site`, the proposal check, `process_report --check` and the patch check run on the results commit, as step 4
registers; their output is in the report to the lead (the head is fixed only by this commit).

Mutations, each once on its own `git archive` copy of a256ead4d (`copy1083/MUn`) with `--target-dir target/mutation`,
the mutated text guarded present, each compiled first (`--no-run`, exit 0 for all eight), then its named catcher alone:
MU1 caught by R1 (0 of 2 fire); MU2 by R1 (L4 fires); MU3 by R2 (A1 does not fire); **MU4 not caught** by R3 (R3 met:
1 of 1 fires, 0 of 3 controls); MU5 by R3 (T1 does not fire); MU6 by R4 (S0 fires, S1 and S2 fire at both paths); MU7 by
R5 (D1 does not fire); MU8 by R1 (nothing fires). 7 of 8 caught.

Diagnosis of MU4: the registration expected T2 to fire under the mutation, but T2's rate `"3000 rpm"` resolves to
314.16 rad/s, which gives 31.4 m/s read as rad/s and 3.29 m/s read as rpm: neither reading lies in the firing range
(`tip_rpm` in (10.68, 102] m/s, D4), so RP103 is silent whether or not the unit is checked. The seed, not the library,
fails to separate the mutation. A seed that does is a rate written with a unit whose resolved value lies in the firing
range, for example `"3000 rad/s"` (300 m/s and 31.4 m/s); it is not added here, since a corrected check needs its own
registration (rule 2).

Deviations: none from the registered run. fmt and clippy were not run at the base before the work (the brief's step 0);
they were run before the code commit and are clean there. The messages give the RP101 extent to four decimals
(`0.0003 m` for 2.94e-4 m); a cosmetic matter, not a check.

Not run: nothing registered was left out.

Size (actual): partial; 1; 0; 1; 280000.

Decision by the registered rule: **partial**. Every check (R1 to R6, U1, K1, E1 to E3, DE, B1) was met in its registered
run with no amendment and the defaults are bit-identical, but MU4 was not caught by its named check.

### Open questions for the maintainer

1. **The source of the 5 degrees (rule 4)**, as registered above: taken (a), the paper as the source of a warning
   limit, on the standing instruction of 2026-11-26. Options (a) keep, recommended; (b) a derived limit in a follow-up.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1083, 2026-12-05, partial: five rotor plausibility rules RP101 to RP105 in the F-240 format (rules/rotor_rules.json) reported by validate_case (length_unit unknown or extent outside 1e-3 to 1e3 m without mesh.scale is an error; axis or sign not written, rpm read as rad/s by the tip band 5 to 102 m/s, a sector with gravity or inflow off its axis, a sliding step over 5 degrees from arXiv:2305.03840 are warnings); every clause met on 17 seeds and the 13 examples, no key added, defaults unchanged; 7 of 8 mutations caught, MU4 not, because seed T2 cannot separate it.

> Gap: Every clause of the acceptance is met in its registered run. Missing: mutation MU4 (a rate written with its unit treated as a plain number) was not caught: seed T2 ("3000 rpm", 314.16 rad/s) gives 31.4 and 3.29 m/s, outside the firing range whatever the unit test does. A corrected seed whose unit-bearing rate falls in the firing range (for example "3000 rad/s") needs a registration under rule 13 and an unamended run.

> Follow-ups: none as new items; the corrected seed is a follow-up under rule 13, registered under F-1033.
