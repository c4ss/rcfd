# ADR 0968: F-1140 registration: the per-patch refusals of the group 1 checking functions in the feature registry, as conditions of boundary_conditions taken from the checks the code makes today, with seeded agreement and a check of the turbulence roles

Status: **REGISTERED 2026-12-01, written before any code of F-1140 and before any run of its checks.** Before this text
nothing of F-1140 was written in the repository and nothing was run; the code was read (below). Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1140-registry-per-patch-refusals.md` ([the brief](briefs/f1140-registry-per-patch-refusals.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1140-registry-per-patch-refusals`, at the brief's commit 648874c9. Scratch folder
`E:/projects/cfd/w49i-work/f1140-registry-per-patch-refusals-scratch`. Parents: group 1 in
[ADR 0956](0956-f1109-registration-flow-model-requirements-and-conflicts-from-the-checks.md) (its "Not covered", first
item) and [ADR 0960](0960-f1109-registration-switch-restore-and-adr-0956-checks-again.md); question 1 of
[ADR 0963](0963-f1110-registration-zone-and-patch-feature-conditions-from-the-checks.md), answered by the lead on
2026-11-30 with option (a), whose form this registration follows.

Size (agent): done; 0; 0; 1; 380000

## The item

The acceptance of F-1140, as `docs/roadmap.json` holds it (read with a script at 648874c9) and as the brief quotes it,
equal:

> Every limit not stated here is registered in the ADR before the run. The per-patch refusals of the group 1 checking functions that ADR 0956 left uncovered and ADR 0963 question 1 handed on are in the registry, each taken from the check the code makes today and cited by file and function; on at least two seeded cases per condition the registry's rule fires exactly where the existing check refuses; refusals the condition grammar cannot express are listed as not covered. Every existing test, ignored record and committed patch stays unedited. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** the per-patch refusals that ADR 0956 left uncovered and ADR 0963 question 1 handed on are in the
registry, each taken from today's check and cited by file and function; **c2** on at least two seeded cases per
condition the registry's rule fires exactly where the existing check refuses; **c3** refusals the grammar cannot express
are listed as not covered; **c4** every existing test, ignored record and committed patch stays unedited; **c5** defaults
keep their bits, `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

ADR 0963 question 1, option (a), as the lead took it: "a further registration ... that adds them as conditions of
`boundary_conditions`, each a count over `boundaries` with its own keys in the `where`". The refusals it names: "the
turbulence roles and inlet specifications of `turb.rs`, the multiphase velocity and pressure kinds of `vof.rs`, the
characteristic conditions of `comp.rs`, the stagnation inlets of `vd.rs`, the potential patches of `electric.rs`, the
emissivities of `radiation.rs`, the film walls of `particles.rs`"; ADR 0956 adds "the multiphase ... inlet patch".

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0963 in full; ADR 0956 lines 1 to 190 and its "Not covered";
the headings and "Not covered" of ADR 0960. The acceptance of F-1140 in `docs/roadmap.json` (by a script). Code at
648874c9:

- `crates/rcfd-api/src/features.rs`: lines 1 to 320, 430 to 470, 540 to 1060 (`TOP_LEVEL_KEYS`, `merge_conditions`,
  `FeatureRegistry::parse`, `schema_problems`, `reference_problems`, `is_on`, `violations`, `eval`, `condition_paths`,
  `merge_group_conditions`); `crates/rcfd-api/rules/feature_registry.json`: its top-level keys and list lengths (by a
  script), lines 1 to 12, 170 to 173 and the entry of `boundary_conditions` (switch `boundaries`, off `empty`, group
  F-1110).
- `crates/rcfd-api/src/rules.rs` lines 1 to 60 and 440 to 600: a count's `where` binds `@` to the item's value only (its
  name is not reachable), `name_in` tests a value against the keys of a collection, `is_empty` and `non_empty` compare
  strings untrimmed, `vec_zero` and `vec_nonzero` read every component.
- The checking functions, read directly: `turb.rs` lines 26 to 300 (`enabled`, `is_rsm`, `is_sgs`, `is_sst`, `is_sa`,
  `model_key`, `velocity_is_zero`, `freestream_role`, `freestream_fallback`, `role`, `reference_speed`) and 300 to 632
  (`check`), 828 to 840 and 1026 to 1034 (mesh-time code); `bc_cat.rs` lines 105 to 140 (`role`, `nominal_speed`);
  `wall_motion.rs` lines 11 to 16 (`KINDS`, `is_wall_motion`); `comp.rs` lines 16 to 238 (`enabled`, `check`,
  `check_characteristic`); `vd.rs` lines 21 to 28 and 130 to 380 (`enabled`, `check`); `vof.rs` lines 20 to 35, 139 to 200,
  270 to 280, 380 to 400, 550 to 760 (`enabled`, `check`, `check_mixture_cavitation`, `check_extensions`);
  `electric.rs` lines 60 to 190 (`boundary_fields`, `check`); `sources.rs` lines 274 to 278 (`lorentz_potential`);
  `radiation.rs` lines 13 to 80 (`enabled`, `check`); `particles.rs` lines 820 to 880 (`check_film_gas`); `scalars.rs`
  lines 155 to 260.
- The schema of a boundary entry (`schema.rs` 500 to 790 and 861): `velocity` fixed (default), zero_gradient, symmetry,
  freestream, moving_wall, shear, partial_slip, marangoni; `pressure` zero_gradient (default), fixed, freestream;
  `turbulence` auto (default), wall, inlet, zero_gradient, freestream; `turbulence_spec` intensity_length (default),
  intensity_viscosity_ratio, values; `bc_kind` none (default) and eight kinds; `compressible_bc` auto (default) and the
  characteristic kinds; `inlet` none, stagnation; `temperature` zero_gradient, fixed, heat_flux, convection; `emissivity`
  1.0; `electric` insulated (default), potential, current (`electric.rs::boundary_fields`). `vof.rs` schemas: cavitation
  model none, schnerr_sauer; mass transfer model none, lee, hertz_knudsen. `sources.<n>.potential` none, solve.
- The six existing test files `crates/rcfd-api/tests/feature_registry_f1108.rs` to `feature_registry_f1113.rs`: their
  `edited` texts, the count assertions (by grep) and, of `feature_registry_f1110.rs`, lines 1 to 135 and 520 to 730
  (helpers, `registered_ids`, `condition`, `registry_fires`, `compare`, Z1, Z2); `feature_registry_f1109.rs` lines 960 to
  1040 (G1); `feature_registry_f1108.rs` lines 150 to 250 (A4, A5); the hunk headers of the six committed patches.

**The listing the counts come from.** `grep -c boundaries` over the files of the group 1 checking functions at 648874c9:
`turb.rs` 30, `radiation.rs` 5, `electric.rs` 4, `vof.rs` 11, `particles.rs` 3, `comp.rs` 8, `vd.rs` 7, `scalars.rs` 17,
`rheology.rs` 0, `chemistry.rs` 0, `phase_change.rs` 0, `properties.rs` 0. Each hit was read; the refusal sites among them
(an `out.push`, `bad` or `d` whose condition reads a `boundaries.<n>` key or counts `boundaries`) are the rows of D2 and the
items of "Not covered". The count of D2 is the output of a script over this file's D2 table (rows whose first cell starts
with `bp_`), quoted under D2.

**Arithmetic beforehand.** 38 conditions (D2) give 76 seeds for Y2. Y3 runs 5 turbulence roles by 4 velocity kinds by 3
velocity values by 5 bc variants by 3 models, 900 boundary entries. No published source is needed: the registry is data
about the code's own keys and checks, compared with the code's own output. No vendor document was read or used (rule 4).

## Design

**D1. What a per-patch condition is.** A refusal (a `Diagnostic`) that a group 1 checking function emits because of the
keys of a `boundaries` entry together with a setting outside that entry (a model's switch or key), or because of a count
of `boundaries` entries. Each is written as one F-240 condition of the feature `boundary_conditions` (ADR 0963 question 1,
option (a)): a conflict `{"all": [gate, {"count": "boundaries", "where": W, "op": "gt", "value": 0}]}` when the code
refuses each entry for which W holds while the gate holds; a requirement when the code refuses unless at least one entry
satisfies W. The gate is the model's switch as the code tests it (on, or off for the refusals the code makes while a model
is off). `enforced_by` is `<file>::<fn>` of the function that emits the diagnostic. `boundary_conditions` is on when
`boundaries` has an entry (its switch, F-1108), so the registry evaluates these conditions only then.

Attaching them to `boundary_conditions` (group F-1110) rather than to the model features (group F-1109) is also what
keeps `feature_registry_f1109.rs` G1 unedited and passing: it asserts that the group 1 features hold exactly 118 ids.

**D2. The conditions.** Model gates, each from the predicate the code uses: TURB = `turbulence.model` in k_epsilon,
k_omega_sst, spalart_allmaras, smagorinsky, wale, mixing_length, rsm, plugin (`turb.rs::enabled`); KS = model k_epsilon or
k_omega_sst (the models that reach the inlet specification checks: `ke` or `sst` of `turb.rs::check`); SST = model
k_omega_sst; KE = model k_epsilon; SGS = model smagorinsky or wale; RSM = model rsm, or model plugin with
`turbulence.plugin` rsm (`turb.rs::is_rsm` through `model_key`); CO = `solver.algorithm` compressible (`comp.rs::enabled`);
VD = `fluid.density` ideal_gas or real_gas (`vd.rs::enabled`); MP = `multiphase.enabled` (`vof.rs::enabled`); EL =
`electric.enabled`; RA = `radiation.model` rosseland or p1 (`radiation.rs::enabled`); LP = a `sources` entry of type
lorentz with `potential` solve (`sources.rs::lorentz_potential`).

Entry predicates (on the counted entry `@`), each from the code: AUTO = `@.turbulence` auto; BCN = `@.bc_kind` none; WM =
`@.velocity` moving_wall, shear, partial_slip or marangoni (`wall_motion.rs::KINDS`); NOEXPR = the three
`@.velocity_expression_x`, `_y`, `_z` empty; ZERO = `@.velocity_value` all zero and NOEXPR (`turb.rs::velocity_is_zero`);
FSA = AUTO, BCN, `@.velocity` freestream, `@.velocity_value` not all zero, and the model spalart_allmaras, k_omega_sst or
k_epsilon (`turb.rs::freestream_role`, its `auto` arm; WM cannot hold with velocity freestream); FS = `@.turbulence`
freestream, or FSA. The role (`turb.rs::role`): WALL = `@.turbulence` wall, or AUTO and BCN and (WM, or `@.velocity`
fixed and ZERO); INLET = `@.turbulence` inlet or freestream, or AUTO and (`@.bc_kind` mass_flow with `@.mass_flow_value`
above 0 or `@.mass_flow_source_patch` not empty, or `@.bc_kind` total_pressure_inlet) (`bc_cat.rs::role`), or AUTO and BCN
and `@.velocity` fixed and not ZERO, or FSA. SPEED0 = the inlet speed of `turb.rs::check` is 0: BCN and `@.velocity_value`
all zero, or `@.bc_kind` mass_flow with `@.mass_flow_value` 0, or `@.bc_kind` neither none nor mass_flow
(`bc_cat.rs::nominal_speed` without a mesh).

| Id | Source | Kind | Condition | Enforced by (line) | Diagnostic path |
|---|---|---|---|---|---|
| bp_tu_laminar_role | turbulence | conflicts | not TURB, and an entry with `turbulence` not auto | `turb.rs::check` (271) | `boundaries.<n>.turbulence` |
| bp_tu_freestream | turbulence | conflicts | TURB, and an entry with `turbulence` freestream and `velocity` not freestream | `turb.rs::check` (511) | `boundaries.<n>.turbulence` |
| bp_tu_rsm_wall | turbulence | conflicts | RSM, and a WALL entry | `turb.rs::check` (522) | `boundaries.<n>.turbulence` |
| bp_tu_wall_motion | turbulence | conflicts | TURB, and a WALL entry with WM, unless SST and `velocity` moving_wall | `turb.rs::check` (529) | `boundaries.<n>.velocity` |
| bp_tu_moving_wall | turbulence | conflicts | TURB and not SST, and a WALL entry with `velocity` fixed and not ZERO | `turb.rs::check` (539) | `boundaries.<n>.turbulence` |
| bp_tu_rsm_inlet | turbulence | conflicts | RSM, and an INLET entry | `turb.rs::check` (546) | `boundaries.<n>.turbulence` |
| bp_tu_values_k | turbulence | conflicts | KS, and an INLET entry with `turbulence_spec` values and `k_value` at or below 0 | `turb.rs::check` (565) | `boundaries.<n>.k_value` |
| bp_tu_values_omega | turbulence | conflicts | SST, and an INLET entry with `turbulence_spec` values and `omega_value` at or below 0 | `turb.rs::check` (565) | `boundaries.<n>.omega_value` |
| bp_tu_values_epsilon | turbulence | conflicts | KE, and an INLET entry with `turbulence_spec` values and `epsilon_value` at or below 0 | `turb.rs::check` (565) | `boundaries.<n>.epsilon_value` |
| bp_tu_zero_speed | turbulence | conflicts | KS, and an INLET entry with `turbulence_spec` not values, SPEED0 and NOEXPR | `turb.rs::check` (574) | `boundaries.<n>.turbulence_spec` |
| bp_tu_length | turbulence | conflicts | KS, and an INLET entry with `turbulence_spec` intensity_length, `turbulence_length` at or below 0 and not FS (`freestream_fallback`) | `turb.rs::check` (581) | `boundaries.<n>.turbulence_length` |
| bp_tu_walls | turbulence | requires | not TURB, or SGS with `turbulence.wall_damping` not van_driest, or RSM, or at least one WALL entry | `turb.rs::check` (597) | `turbulence.model` |
| bp_tu_k_derived | turbulence | conflicts | KE, SST or RSM, `turbulence.k_initial` at or below 0, the second initial value (`omega_initial` with SST, else `epsilon_initial`) at or below 0, `initial.velocity` all zero, and no INLET entry that is not SPEED0 (`reference_speed`) | `turb.rs::check` (502) | `turbulence.k_initial` |
| bp_co_bc_off | compressible | conflicts | not CO, and an entry with `compressible_bc` not auto | `comp.rs::check` (92) | `boundaries.<n>.compressible_bc` |
| bp_co_fixed_pressure | compressible | conflicts | CO, and an entry with `compressible_bc` fixed and `pressure_value` at or below 0 | `comp.rs::check` (149) | `boundaries.<n>.pressure_value` |
| bp_co_fixed_density | compressible | conflicts | CO, and an entry with `compressible_bc` fixed, `density_value` and `temperature_value` at or below 0 | `comp.rs::check` (155) | `boundaries.<n>.density_value` |
| bp_co_total_pressure | compressible | conflicts | CO, and an entry with `compressible_bc` total_inlet and `total_pressure_value` at or below 0 | `comp.rs::check_characteristic` (207) | `boundaries.<n>.total_pressure_value` |
| bp_co_char_pressure | compressible | conflicts | CO, and an entry with `compressible_bc` pressure_outlet, nonreflecting or farfield and `pressure_value` at or below 0 | `comp.rs::check_characteristic` (217, 219, 227) | `boundaries.<n>.pressure_value` |
| bp_co_char_temperature | compressible | conflicts | CO, and an entry with `compressible_bc` total_inlet or farfield and `temperature_value` at or below 0 | `comp.rs::check_characteristic` (208, 228) | `boundaries.<n>.temperature_value` |
| bp_co_reflection | compressible | conflicts | CO, and an entry with `compressible_bc` nonreflecting and `reflection_value` below 0 or above 1 | `comp.rs::check_characteristic` (222) | `boundaries.<n>.reflection_value` |
| bp_co_mach | compressible | conflicts | CO, and an entry with `compressible_bc` farfield and `mach_value` below 0 | `comp.rs::check_characteristic` (230) | `boundaries.<n>.mach_value` |
| bp_co_turbulence_role | compressible | conflicts | CO, and an entry with `turbulence` not auto | `comp.rs::check` (165) | `boundaries.<n>.turbulence` |
| bp_co_velocity_expression | compressible | conflicts | CO, and an entry with a `velocity_expression_x`, `_y` or `_z` not empty | `comp.rs::check` (173) | `boundaries.<n>.velocity_expression_<c>` |
| bp_vd_inlet_off | variable density | conflicts | not VD, and an entry with `inlet` not none | `vd.rs::check` (217) | `boundaries.<n>.inlet` |
| bp_vd_total_pressure_off | variable density | conflicts | not VD and not CO, and an entry with `total_pressure_value` not 0 | `vd.rs::check` (217) | `boundaries.<n>.total_pressure_value` |
| bp_vd_low_mach | variable density | conflicts | VD and `fluid.mode` low_mach, and an entry with `inlet` stagnation | `vd.rs::check` (335) | `boundaries.<n>.inlet` |
| bp_vd_stagnation_pressure | variable density | conflicts | VD, and an entry with `inlet` stagnation and `total_pressure_value` at or below 0 | `vd.rs::check` (341) | `boundaries.<n>.total_pressure_value` |
| bp_vd_stagnation_temperature | variable density | conflicts | VD, and an entry with `inlet` stagnation and `temperature_value` at or below 0 | `vd.rs::check` (347) | `boundaries.<n>.temperature_value` |
| bp_vd_heat_flux | variable density | conflicts | VD, and an entry with `temperature` heat_flux | `vd.rs::check` (354) | `boundaries.<n>.temperature` |
| bp_vd_turbulence_role | variable density | conflicts | VD, and an entry with `turbulence` not auto | `vd.rs::check` (360) | `boundaries.<n>.turbulence` |
| bp_mp_velocity | multiphase | conflicts | MP, and an entry with `velocity` neither fixed nor zero_gradient | `vof.rs::check` (388) | `boundaries.<n>.velocity` |
| bp_mp_pressure | multiphase | conflicts | MP, and an entry with `pressure` neither fixed nor zero_gradient | `vof.rs::check` (395) | `boundaries.<n>.pressure` |
| bp_mp_cavitation_patch | multiphase | requires | not MP, or `multiphase.cavitation.model` not schnerr_sauer, or at least one entry with `pressure` fixed | `vof.rs::check_mixture_cavitation` (606) | `multiphase.cavitation.model` |
| bp_mp_mass_transfer_patch | multiphase | requires | not MP, or `multiphase.mass_transfer.model` none, or at least one entry with `pressure` fixed | `vof.rs::check_extensions` (702) | `multiphase.mass_transfer.model` |
| bp_mp_wave_inlet | multiphase | conflicts | MP, `multiphase.waves.inlet_patch` not empty and not the name of a `boundaries` entry (`name_in`) | `vof.rs::check_extensions` (728) | `multiphase.waves.inlet_patch` |
| bp_el_off | electric | conflicts | not EL and not LP, and an entry with `electric` not insulated | `electric.rs::check` (101) | `boundaries.<n>.electric` |
| bp_el_potential | electric | requires | not EL, or at least one entry with `electric` potential | `electric.rs::check` (167) | `electric` |
| bp_ra_emissivity | radiation | conflicts | RA, and an entry with `emissivity` at or below 0 or above 1 | `radiation.rs::check` (73) | `boundaries.<n>.emissivity` |

The count, by `python` over this file (rows of the table above whose first cell starts with `bp_`), run on the draft:

    38 rows: turbulence 13, compressible 10, variable density 7, multiphase 5, electric 2, radiation 1

The compressible gate of `check_characteristic` is CO: `comp.rs::check` returns before its boundary loop unless CO
(line 89 to 96), and calls it at line 164 for each entry. The variable-density refusals while VD is off are made in the
`!enabled` block (line 209 to 221): `inlet` counts when not none; `total_pressure_value` when not 0 and the algorithm is not
compressible (the `unset` test of line 215). `bp_tu_walls` takes its diagnostic path from the code: `turbulence.model`, or
`turbulence.wall_damping` for an algebraic model with wall damping van_driest; its seeds use k_epsilon (path
`turbulence.model`).

**D3. Where the conditions are written.** A new optional top-level list `conditions_f1140` of the data file, inserted as
new lines after the `comment` line and before `"conditions_f1110": [`, each entry `{"id", "feature": "boundary_conditions",
"kind", "when", "enforced_by"}`; every existing line of the data file stays as it is, and the six committed patches keep
applying (their context lines are unchanged; `git apply` takes the shifted offset). In `features.rs`, two added lines and
no changed line: `"conditions_f1140",` in `TOP_LEVEL_KEYS` (after `"conditions_f1113",`), and
`merge_group_conditions(&doc, "conditions_f1140", "F-1110", &mut features)?;` after the call for `conditions_f1113` in
`FeatureRegistry::parse`. `merge_group_conditions` (ADR 0963 D3) already refuses an id used by any earlier condition and
an entry whose feature is not of the named group. The ids start with `bp_`, so no `edited` text of an existing test (each
asserts that its text occurs once in the data file) is repeated.

**D4. Tests.** A new file `crates/rcfd-api/tests/feature_registry_f1140.rs` (header `ADR 0968`, `F-1140`); helpers
copied from `feature_registry_f1110.rs` (a test file cannot import another's). Seeds are resolved settings and a `Case`
built from the same tree, as ADR 0956 D5, each with a boundary entry `b` (and, where named, a second); a violating and a
holding seed differ in the gate or in one key of the entry. "The existing check refuses": the enforcing function
(`turb::check`, `comp::check` for `check` and `check_characteristic`, `vd::check`, `vof::check` for `check`,
`check_mixture_cavitation` and `check_extensions`, `electric::check`, `radiation::check`), called on the seed's `Case`,
returns a diagnostic whose path is the condition's path for the seed's entry and whose message holds a fragment copied
from the code's message literal. "The registry's rule fires": a registry holding only `boundary_conditions` with only that
condition reports a violation. Holding seeds that test an exemption of the code are chosen on purpose:
`bp_tu_wall_motion` and `bp_tu_moving_wall` hold with k_omega_sst, `bp_tu_length` holds with a free-stream entry without a
length, `bp_el_off` holds with a lorentz source of potential solve, `bp_vd_total_pressure_off` holds with the compressible
algorithm.

Y3 checks the two role predicates themselves: for each of 900 boundary entries (`turbulence` auto, wall, inlet,
zero_gradient, freestream; `velocity` fixed, zero_gradient, freestream, moving_wall; `velocity_value` [0, 0, 0], [1, 0, 0],
or [0, 0, 0] with `velocity_expression_x` "1"; `bc_kind` none, mass_flow with `mass_flow_value` 0, mass_flow with 1,
total_pressure_inlet, outflow; model k_epsilon, spalart_allmaras, smagorinsky), the `where` of the count of `bp_tu_rsm_wall`
read from the built-in registry holds for the single entry exactly when `turb::role` gives `Role::Wall`, and the `where`
of `bp_tu_rsm_inlet` exactly when it gives `Role::Inlet` (each evaluated by `features::eval` as a count above 0).

## Checks

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1140 -- --test-threads=1 --nocapture` (Y1, Y2, Y3, N1p);
2. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
3. `cargo test -p rcfd-api --release --test feature_registry_f1109 --test feature_registry_f1109_restore -- --test-threads=1`
   (DE2);
4. `cargo test -p rcfd-api --release --test feature_registry_f1110 --test feature_registry_f1112 --test feature_registry_f1113 -- --test-threads=1`
   (DE3);
5. `cargo test -p rcfd-api --release --lib` (DE4);
6. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (H1);
7. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

| Id | Clause | Check (test; model it runs on) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Y1 | c1 | `conditions_f1140` holds exactly the 38 ids of D2, each merged into `boundary_conditions`, each with `enforced_by` a function (`<file>::<fn>`) of the group 1 files named in D2; ADR 0947's schema and reference problems are 0 for the whole registry (`y1_conditions_listed_merged_and_cited`; the built-in registry) | 38 ids, 38 merged, 0 problems | the acceptance (c1) | 38, 38, 0 | 1 | code verification |
| Y2 | c1, c2 | for each of the 38 conditions two seeds, one violating and one holding; on each, `boundary_conditions` is on and the registry's rule fires exactly when the enforcing function returns the condition's diagnostic (`y2_registry_fires_exactly_where_the_check_refuses`; 76 seeded settings) | 76 of 76 seeds agree, 2 per condition | the acceptance (c2: "at least two seeded cases per condition", "exactly where") | 76 of 76 | 1 | code verification |
| Y3 | c1, c2 | the role predicates WALL and INLET of D2, read from the registry, against `turb::role` on the 900 entries of D4 (`y3_role_predicates_agree_with_turb_role`) | 900 of 900 agree on both predicates | the acceptance (c1: "taken from the check the code makes today") | 900 of 900 | 1 | code verification |
| NC | c3 | the section "Not covered" of this registration lists every refusal site of the listing above that is not a row of D2, with its reason (read by the lead at the merge) | every site of the listing either a row of D2 or an item of "Not covered" | the acceptance (c3) | all | 1 | code verification |
| N1p | c1, c2 | negative controls: (a) `bp_vd_heat_flux` with its kind turned to `requires`: Y2's comparison disagrees on both its seeds; (b) a `conditions_f1140` entry naming the feature `turbulence` (group F-1109): a parse error naming it; (c) an entry with the id `tu_energy` of the `conditions` list: a parse error "duplicate id tu_energy"; (d) an entry with an unknown key `colour`: a parse error naming it (`n1_wrong_inputs_are_refused`) | 4 of 4 refused as stated | rule 16 | 4 of 4 | 1 | code verification |
| DE1 | c4, c5 | `feature_registry_f1108` unedited (run 2) | 6 passed, 0 failed, 1 ignored (its record) | ADR 0955's limits | 6 passed | 1 | code verification |
| DE2 | c4, c5 | `feature_registry_f1109` and `feature_registry_f1109_restore` unedited (run 3) | 5 passed, 0 failed, 2 ignored (its known-miss records) | ADR 0960's limits | 5 passed | 1 | code verification |
| DE3 | c4, c5 | `feature_registry_f1110`, `feature_registry_f1112` and `feature_registry_f1113` unedited (run 4) | 19 passed, 0 failed | the limits of ADRs 0963, 0965 and 0967 | 19 passed | 1 | code verification |
| DE4 | c5 | `cargo test -p rcfd-api --release --lib` (run 5) | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| H1 | c5 | `case_hashes_w48u`, `w48v_case_hashes` and `case_schema_page` unedited (run 6) | 0 failed | rule 3; the acceptance (c5) | 0 failed | 1 | unchanged default output |
| B1 | c5 | `baseline_hashes` unedited (run 7) | 0 failed | rule 3; the acceptance (c5); the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| P1 | c4 | `git apply --check` of the six committed patches and of the new one, and `git diff --stat 648874c9 -- crates/rcfd-api/tests` naming only the two new files | 7 of 7 apply; 2 files, both new | the acceptance (c4); rule 2 | 7 of 7; 2 | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins are
1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1141 docs/roadmap/proposals/0968-F-1140.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table or `baseline_hashes.rs` is touched; no
additive golden edit is needed. No solver file is changed. The edited existing files are the data file (lines added, none
changed) and `features.rs` (two lines added); nothing outside the tests reads the registry, so no case, mesh or call
changes. DE4, H1 and B1 check it.

## Negative controls and mutations (rule 16)

N1p holds the negative controls. Mutations, each run once on a `git archive` copy of the code commit in the scratch
folder made a git repository of its own, with `--target-dir target/mutation`, `git diff --stat` checked before each (one
file changed), run 1 made for each; the copy is deleted after the runs:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the data file: `bp_vd_heat_flux` counts `temperature` fixed instead of heat_flux | Y2 (both `bp_vd_heat_flux` seeds) |
| M2 | `features.rs`: the call that merges `conditions_f1140` removed | Y1, Y2 |
| M3 | the data file: `bp_tu_moving_wall` loses its "not SST" clause | Y2 (the holding seed, k_omega_sst) |
| M4 | the data file: `bp_mp_pressure` also allows freestream | Y2 (the violating seed, pressure freestream) |
| M5 | the data file: `bp_el_off` loses its "not LP" clause | Y2 (the holding seed, a lorentz source of potential solve) |
| M6 | the data file: the WALL predicate of `bp_tu_rsm_wall` loses its WM branch | Y3 (auto entries with a wall-motion kind and bc_kind none) |

M1 is committed as `crates/rcfd-api/tests/feature_registry_f1140.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test feature_registry_f1140 -- y2_registry_fires_exactly_where_the_check_refuses`,
a test that exists and runs (not ignored). Each mutated line is on the path of the check named: Y2's seeds evaluate the
mutated conditions, Y1 and Y2 read the merged list, Y3 reads the `where` of `bp_tu_rsm_wall`.

## Decision rule

Done for F-1140 if every clause holds in its registered run with no amendment (Y1, Y2, Y3, NC, N1p, DE1 to DE4, H1, B1
and P1 all met), the defaults are bit-identical (DE4, H1, B1, no golden or table touched) and each mutation M1 to M6 is
caught by a registered check that runs; partial otherwise. A mutation that does not compile is not a run and makes the
item partial.

## Not covered

Refusal sites of the listing that are not rows of D2, with the reason:

- The grammar cannot state them (a path built from a value: a count's `where` sees an entry's value, not its name):
  the wave-inlet patch's velocity (`vof.rs::check_extensions`, line 730: the entry named by
  `multiphase.waves.inlet_patch` must have velocity fixed); the film patches of the gas shear (`particles.rs::check_film_gas`,
  line 871: each patch named in the film's list must be a wall at rest); the `y_plus` report's patch
  (`turb.rs::check`, line 615: the patch a report names must be a WALL entry).
- The code trims, the grammar does not: an expression of only blanks counts as set in the rules of D2 (NOEXPR, ZERO and
  `bp_co_velocity_expression`) and as unset in `turb.rs::velocity_is_zero`, `turb.rs::check` and `comp.rs::check`. The
  seeds hold no blank-only expression; this narrowing is recorded, not covered.
- Refusals whose violating value the schema cannot hold: `flow_direction` of a total inlet with other than 3 components
  or of infinite length (`comp.rs::check_characteristic`, lines 211 and 213); an `electric_current` that is not finite
  (`electric.rs::check`, line 123).
- Refusals on a boundary entry's own keys only, which stay the settings checks of the entry: the potential and current
  pairs of `electric.rs::check` (lines 104 to 135, made whether or not the model is on); the scalars' and species'
  boundary tables of `scalars.rs::check` (lines 162 to 255, under `scalars.<n>.boundaries`, not `boundaries`).
- Refusals that need the mesh: the turbulence walls and inlet speeds of the mesh-time set-up (`turb.rs` lines 834 and
  1032), the periodic patches of `comp.rs` (message at line 358) and `vd.rs` (message at line 402), the characteristic states of
  `comp.rs::characteristic_bc`.
- With option (a), a requirement of D2 (`bp_tu_walls`, `bp_mp_cavitation_patch`, `bp_mp_mass_transfer_patch`,
  `bp_el_potential`) and `bp_mp_wave_inlet` are evaluated only while `boundaries` has an entry; a flow case without any
  boundary entry is refused for each mesh patch by `sim.rs::from_geometry` (ADR 0963 D5) and is not a seed here
  (question 1).

## Open questions for the maintainer

None of these is taken: it concerns the scope of the item (rule 6).

1. **The count requirements on a case without boundary entries.** (a) Leave them as conditions of `boundary_conditions`
   (recommended: such a case is refused anyway by `sim.rs::from_geometry`, and the alternative breaks G1 of
   `feature_registry_f1109.rs`); (b) a registration that adds copies to the model features, which needs an amendment of
   ADR 0956's count of 118 by a new test file of its own.

## Amendment 1 (2026-12-01): Y2's seed of bp_co_mach is not a case the schema holds

Written after run 1 and before any corrected run. Run 1 (on 04fb01a3) gave Y1, Y3 and N1p met and stopped Y2 with a panic:
the violating seed of `bp_co_mach` (`mach_value` -1) is refused by the schema ("invalid value at
'boundaries.b.mach_value': -1 outside [Some(0.0), None]"; `schema.rs` line 734, `.at_least(0.0)`). Before it, 20 of the 38
conditions were compared and their 40 seeds agreed. **Y2 is a miss** (limit 76 of 76; measured: not decided, 40 of 40
compared before the panic); the limit is not changed. The cause is a defect of the set-up: `bp_co_mach` is a refusal whose
violating value the schema cannot hold, which D1 and ADR 0956 D1 put under "Not covered"; it should not have been a row
of D2.

Corrections, by rule 2:

- `y2_registry_fires_exactly_where_the_check_refuses` stays in the file as the ignored record
  `y2_registry_fires_exactly_where_the_check_refuses_known_miss`, its body and limit unchanged, with the measured result in
  its ignore reason.
- **Y2a** (`y2a_registry_fires_on_the_seeds_the_schema_holds`, new): Y2's comparison on the seeds of the 37 conditions
  other than `bp_co_mach`, the seeds as in Y2. Limit 74 of 74, 2 per condition, 37 conditions. Source: the acceptance (c2).
  Kind code verification. Run once: `cargo test -p rcfd-api --release --test feature_registry_f1140 -- y2a --nocapture`.
- `bp_co_mach` moves to "Not covered" (the schema's lower bound 0 of `mach_value`). Its entry stays in
  `conditions_f1140` unchanged (Y1 counts 38 and was met as registered); it states the code's check and can only hold.
- The mutations M1, M3, M4 and M5 are caught, if at all, by Y2a in place of Y2; M2 by Y1 and Y2a; M6 by Y3. The committed
  patch is M1 with the `# expect-fail:` line naming `y2a_registry_fires_on_the_seeds_the_schema_holds`.

By the decision rule (no amendment), F-1140 is partial whatever Y2a gives.

## Addendum 1: results (2026-12-01)

Commits: registration a8b1ea52; data file, `features.rs` and the new test file 04fb01a3; amendment 1 69254cad; the
known-miss record and Y2a 433ac4dd; the committed mutation patch 9ce19e4b; this addendum and the proposal file in the
commit after. Runs 2 to 7 were made once on 04fb01a3 and run 1 once on 04fb01a3; Y2a once on 433ac4dd, as amendment 1
registers. All in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` found two lines of the new test file to wrap; it was
formatted with `rustfmt` and the check passed (exit 0). `cargo clippy -p rcfd-api --all-targets -- -D warnings`: clean
(exit 0). Both before the code commit; both again clean before 433ac4dd.

| Id | Limit | Measured | Met |
|---|---|---|---|
| Y1 | 38 ids, 38 merged, 0 problems | 38, 38, 0 | met |
| Y2 | 76 of 76 | not decided: the violating seed of `bp_co_mach` refused by the schema; 40 of 40 seeds (20 conditions) agreed before the panic | missed (amendment 1; kept as `y2_registry_fires_exactly_where_the_check_refuses_known_miss`) |
| Y2a | 74 of 74 over 37 conditions | 74 of 74 over 37 conditions | met (after an amendment) |
| Y3 | 900 of 900 | 900 of 900 | met |
| NC | every site of the listing a row of D2 or an item of "Not covered" | as written, with `bp_co_mach` moved to "Not covered" by amendment 1 | met (after an amendment) |
| N1p | 4 of 4 | 4 of 4: (a) both `bp_vd_heat_flux` seeds differ; (b) "feature 'turbulence' is of group F-1109, not F-1110"; (c) "duplicate id tu_energy"; (d) "unknown key 'colour'" | met |
| DE1 | 6 passed, 0 failed, 1 ignored | 6 passed, 0 failed, 1 ignored | met |
| DE2 | 5 passed, 0 failed, 2 ignored | `feature_registry_f1109` 3 passed, 2 ignored; `feature_registry_f1109_restore` 2 passed | met |
| DE3 | 19 passed, 0 failed | `feature_registry_f1110` 6, `feature_registry_f1112` 6, `feature_registry_f1113` 7 passed, 0 failed | met |
| DE4 | 0 failed | 160 passed, 0 failed, 4 ignored before this work | met |
| H1 | 0 failed | `case_hashes_w48u` 1 passed, `case_schema_page` 2 passed, `w48v_case_hashes` 0 passed (its one test ignored before this work), 0 failed | met |
| B1 | 0 failed | `baseline_hashes` 3 passed, 0 failed, 1 ignored before this work | met |
| P1 | 7 of 7 apply; 2 files, both new | 7 of 7 registry patches apply (and every other committed patch of the crate's tests); `git diff --stat 648874c9 -- crates/rcfd-api/tests`: the two new files | met |

**Mutations**, on a `git archive` copy of 433ac4dd made a git repository of its own, `--target-dir target/mutation`, the
whole new test file run for each; `git diff --stat` showed one file changed before each; each compiled; the copy was clean
after the runs and was deleted.

| Id | Caught by |
|---|---|
| M1 | Y2a (72 of 74: both `bp_vd_heat_flux` seeds) and N1p (3 of 4: control (a) no longer differs) |
| M2 | Y1, Y2a (0 of 74), Y3 (no condition to read) and N1p (1 of 4) |
| M3 | Y2a (73 of 74: the holding `bp_tu_moving_wall` seed, k_omega_sst) |
| M4 | Y2a (73 of 74: the violating `bp_mp_pressure` seed) |
| M5 | Y2a (73 of 74: the holding `bp_el_off` seed with the lorentz source) |
| M6 | Y3 (891 of 900) |

Six of six caught, each by a test that runs in the tip. M1 is committed as
`crates/rcfd-api/tests/feature_registry_f1140.mutation.patch`, its `# expect-fail:` line naming
`y2a_registry_fires_on_the_seeds_the_schema_holds`, which runs.

After the run: `cargo test -p rcfd-cli --release --test docs_site` 2 passed, 0 failed.

**Deviations.** Amendment 1 (Y2 missed on a seed the schema refuses; Y2a; `bp_co_mach` moved to "Not covered", its entry
left in the data file). No limit was changed, no registered run was repeated, and no existing test, ignored record,
committed patch, golden or table was edited.

**Not run.** Nothing registered was left out.

**Size (actual):** partial; 0; 0; 1; 400000.

**Decision by the registered rule: partial.** Y2 missed in its registered run and the item needed an amendment; every
other check met, Y2a met 74 of 74 after the amendment, the defaults are bit-identical (DE4, H1, B1) and M1 to M6 were each
caught. What is missing for done is a registered run of the seeded agreement with no amendment.

### Open questions for the maintainer

Question 1 (the count requirements on a case without boundary entries) stands as registered, not taken. Question 2 (new):
**the clean re-run.** (a) A follow-up under F-1140 (rule 13) that registers Y2a's comparison of the 37 conditions as its
check from the start and runs it unamended, with `bp_co_mach` removed from or kept in the data file as it decides
(recommended: as ADRs 0960 and 0967 did); (b) accept Y2a as it stands.

### For the lead: roadmap entries

> Status of F-1140: partial.

> ADR 0968, 2026-12-01, partial: 38 per-patch refusals of the group 1 checks (turbulence roles and inlet specifications, compressible characteristic states, variable-density stagnation inlets, multiphase kinds and patches, electric potential patches, radiation emissivities) in a new conditions_f1140 list of boundary_conditions, cited by file, function and line; the registered Y2 missed on a mach_value seed the schema refuses (bp_co_mach moved to not covered by amendment), the amended Y2a agreed 74 of 74 on the other 37, the role predicates 900 of 900, existing tests, hash tables and baseline_hashes unchanged, 6 of 6 mutations caught.

> Gap of F-1140: The seeded agreement of the per-patch conditions passed only after an amendment (ADR 0968: Y2 missed on a seed of bp_co_mach that the schema refuses; Y2a 74 of 74 on the other 37 conditions). A registered run of that check with no amendment is missing.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a); question 2, option (a), ADR 0969, ADR 0968's checks registered again with Y2a in amendment 1's form from the start (rule 13).

Merged at f4f2175b.
