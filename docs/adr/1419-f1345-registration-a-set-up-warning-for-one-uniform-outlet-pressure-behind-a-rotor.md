# ADR 1419: F-1345 registration: a set-up warning for one uniform pressure across the outlet of a rotor with swirl

Status: **REGISTERED 2026-12-23, written before any code of F-1345 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1345-outlet-pressure-warning.md` ([the brief](briefs/f1345-outlet-pressure-warning.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1345-outlet-pressure-warning`, base f199e2d08 (B). Scratch folder `E:/projects/cfd/w49i-work/f1345-scratch`.

Size (agent): done; 0; 0; 0; 150000

## Why

Behind a rotor the flow swirls, and its pressure must grow with the radius. An outlet with one pressure over all radii does not allow that. Two 120 mm fans show what it does:

- `ComputerFan::rom_reference()`: the run never settles; with `radial_equilibrium_outlet` it does ([ADR 1402](1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md)).
- `ComputerFan::default()`: the run settles in both cases, but the static rise is 7.73 Pa in place of 4.08 Pa (ADR 1412, branch `f1338-fan-radial-outlet`, run `default/M`). That is more than the 2.08 Pa from which a change matters there.

The brief names ADR 1407 for the first effect. ADR 1407 is about design tools; the measurement is in ADR 1402, and that number is used.

## The rule RP106

It joins the family of RP101 to RP105, a finding of `validate_case` with severity warning. Its data lie in a rule file of their own, `crates/rcfd-api/rules/rotor_outlet_rules.json`, because the existing unit test `u1` pins the list of `rotor_rules.json` to five rules. `rcfd check` and `rcfd run` do not show this family today, and that stays so.

It fires for a patch when **all** of these hold:

1. The case has a rotor with a rate other than 0: a source `rotating_frame` or `mrf`, or `mesh.sliding`. A rotor whose rate comes from a `motion` is skipped, as RP102 and RP103 skip it.
2. The patch holds one static pressure: `velocity = "zero_gradient"` with `pressure = "fixed"` and no `bc_kind`, or `bc_kind` one of `pressure_outlet` (with `pressure_average = "none"`), `opening`, `target_mass_flow_outlet`.
3. The patch is an annulus about the axis of the rotor: at least 99 % of its area faces along the axis; its inner radius is above 1 % of the outer; and its area is 0.75 to 1.05 of that of the ring, or of the sector for a rotationally periodic mesh. (0.75 lets a ring of few flat cells pass; a square with a hole has 0.64 at most.)
4. **Swirl can matter there.** Air that turns as fast as the rotor, the most that a fan can give it, needs a pressure difference of `rho w^2 (r2^2 - r1^2) / 2` across the ring. If that is below 3 % of the dynamic pressure `rho U^2 / 2` of the mean flow through the patch, the rule is silent. `U` comes from the patches with `velocity = "fixed"` and a constant velocity. If it cannot be formed so, the rule does not use this condition. Source of 3 %: the share from which a change matters in ADR 1412.
5. The advice can be followed: with `radial_equilibrium_outlet` written on the patch, the settings give no error on that patch that they did not give before. So it is silent for compressible, variable-density and `coupled` runs, which refuse this outlet.

**Text.** Path `boundaries.<patch>.pressure` or `.bc_kind`. Message: the patch, the rotor, that the static pressure rise **may** be wrong and the run **may** not settle, and the two measured effects with their ADRs. Suggestion: the keys of the outlet with their values for this case, among them `radial_frame_rate` if a `rotating_frame` covers the patch.

## The existing tests

Addendum 1 of ADR 1412 lists 11 seed files on which a rule might fire, and says that a new finding in them may need an edit. Read again for this registration: their tests ask whether a named code is there or not, never for the whole list, and the one seed that must have no RP finding (`l5`) has no rotor. b05 and b06 name a cell zone that does not exist or is a patch. **So I expect that no existing test needs an edit**, also where the rule fires. T1 checks it. If one fails, it is not edited; its old and new text go to the lead as a patch.

## Checks

`crates/rcfd-api/tests/rotor_outlet_rule_f1345.rs` (F), through `validate_case::validate`.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| F1 the default and the small fan of ADR 1381 (their case with one outlet pressure): RP106 once, warning, at `boundaries.outlet.pressure`; the message holds the patch, `may`, 4.08, 7.73, ADR 1402 and ADR 1412; the suggestion `radial_equilibrium_outlet` | as said, 2 of 2 | acceptance | as said | exact | code verification |
| F2 the suggestion written into both cases: accepted, no RP106 | as said | acceptance | as said | exact | code verification |
| F3 silent: without a source; rate 0; ring too thin or rotor too slow for condition 4, just below the limit; a square outlet; an outlet around the axis (normal to the radius); `pressure_average = "area"`; `coupled` | 7 of 7 | acceptance; conditions 1 to 5 | 7 | exact | code verification (negative controls) |
| F4 fires: just above the limit of condition 4; `pressure_outlet`; `target_mass_flow_outlet`; an `mrf` zone; `mesh.sliding`; a constant velocity that cannot be read | 6 of 6 | conditions 1 to 4 | 6 | exact | code verification |
| C1 every tracked case file (TOML or JSON with a table `mesh`): findings with the rule against without it | RP106 is the only difference | acceptance | equal but for RP106 | exact | unchanged default output |
| C2 the files where RP106 fires, listed; those that are a false alarm, counted | stated | acceptance | 4 shipped fan cases and 6 seeds fire; 2 false alarms | none | code verification |
| C3 the case texts in the Rust sources: every file with a rotor and a uniform outlet, read; whether the rule would fire and whether that would be a false alarm | stated, listed | acceptance | about 80 files, 50 fire, 15 false | none | code verification |
| T1 the existing tests that call `validate_case` or read these seeds: `rotor_rules` unit tests, the `rcfd-mcp` tests `rotor_rules_f1033`, `validate_case_*`, `setup_graph_f1076`, and the `rcfd-api` tests that call `validate_case::validate` and have a rotor | pass unedited; or listed with a patch | acceptance | pass | exact | unchanged default output |
| H1 no result, hash or exit code: the branch changes no file outside `rotor_rules.rs`, the new rule file, the test, docs | as said | acceptance; the solver never calls this module | as said | exact | unchanged default output |

**A false alarm** (C2, C3) is a case on which the rule fires although (a) no blade or moving wall gives the air a swirl, or (b) the uniform pressure is the posed problem of a verification with a known answer. A fan case with a uniform outlet is not one, also when its result is good: the warning says "may".

**Mutations**, on a copy: MU1 condition 4 is left out, F3 must fail (committed); MU2 `opening` and `pressure_outlet` are not seen, F4 must fail; MU3 the annulus is not tested, F3 must fail.

## Decision rule

**Done** if F1 to F4, C1, T1 and H1 are met and C2 and C3 are stated. If T1 needs an edit: done with that edit waiting for the maintainer, and the branch does not land before the answer. **Partial** otherwise.

## Not covered

`rcfd check`, `rcfd run` and Studio's own checks, which do not show this family; a rotor whose rate comes from a motion; an outlet of another shape behind a rotor, such as a round pipe without a hub; swirl from vanes or from an inlet profile.

## Open questions

None.

## Amendment 1 (2026-12-23, before any check ran): the patch before a mixing plane

The upstream patch of a `mixing_plane` is written with `pressure = "fixed"`, but the plane sets its pressure band by band. It does not hold one pressure, so RP106 is silent for it when the plane is enabled. F3 gets this case as its eighth: 8 of 8. Found while the case texts for C3 were read.

## Amendment 2 (2026-12-23, after the first runs of F1 to F4, before C1 to T1)

F1, F2 and F4 were met on the first run. F3 stopped at its last case, before the rule was asked:

- `coupled` refuses a `rotating_frame`, so that control was no valid case. It now uses an `mrf` zone with `transient_coupled = true`, and first asserts that the same case with `simplec` gets the warning. The limit stays: silent.
- `initial.method = "potential"` refuses `radial_equilibrium_outlet` too. Condition 5 as written would leave a fan case silent only because of its start, against the acceptance. The rule now tries the outlet with the start `uniform` and says so in the suggestion. F4 gets this case; with `opening`, which the test also covers, that makes 8 of 8.

## Addendum 1 (2026-12-23): results

| id | Limit | Result | Met |
|---|---|---|---|
| F1 | 2 of 2 | both fans of ADR 1381, one warning each at `boundaries.outlet.pressure`, all named parts in the text | yes |
| F2 | accepted, no RP106 | both cases with the suggested keys are accepted and get no RP106 | yes |
| F3 | 8 of 8 silent (amendment 1) | 8 of 8 | yes |
| F4 | 8 of 8 fire (amendment 2) | 8 of 8 | yes |
| C1 | RP106 is the only difference | 147 files, with the rule and with B's module; no other difference | yes |
| C2 | stated | 10 of the 21 files with a rotor fire; 6 of them are false alarms (below) | stated |
| C3 | stated, listed | 77 files with case texts, 60 fire, 8 of them are false alarms (below) | stated |
| T1 | pass unedited, or listed with a patch | two tests need an edit (below); `solid_reads_motion_history_f1074` fails on B's module too | with a patch |
| H1 | as said | only `rotor_rules.rs`, the new rule file, the new test with its mutation patch, `docs/fan-flow.md`, `docs/mcp-tools.md`, ADR, brief and proposal | yes |

MU1 to MU3 were each caught by the expected test: MU1 by "just too slow", MU2 by `pressure_outlet`, MU3 by the square outlet.

### The existing tests: my expectation was wrong

I wrote that no existing test needs an edit, because I had looked at the seeds only. Two tests pin a digest over the whole reports of the 13 shipped examples, and one of these is the FAN-01 passage, which now gets RP106:

- `participation_checks_f1118`, test `e1_clean_cases_keep_their_reports`
- `validate_case_shell_default_bits_f1247`, test `b1_reports_of_clean_cases_keep_their_bytes`

**Does a narrower rule leave them alone? No, not an honest one.** By the measure of condition 4 FAN-01 swirls more than the default fan, so no threshold on it spares FAN-01 and keeps the default. And the warning is right there: [ADR 0078](0078-wave35c-fan01-deficit-diagnosis.md) ran FAN-01 with this outlet, and the static rise changed by 8.17 Pa (6.3 %), more than its band. A rule that spares this case would hide a true warning.

The patch below leaves RP106 out before the digest is formed. The recorded numbers stay, so both tests go on showing that nothing else in these reports changed. It was tried in this tree and taken back; it is not committed. **With it both tests pass; without it both fail, so the branch must not land before the maintainer has agreed.**

```diff
--- a/crates/rcfd-api/tests/participation_checks_f1118.rs
+++ b/crates/rcfd-api/tests/participation_checks_f1118.rs
@@ -925,9 +925,14 @@
 /// FNV-1a 64 over the reports.
 fn digest(reports: &[Report]) -> u64 {
     let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
+    // RP106 (ADR 1419) came after the recording: the shipped fan case has it, and nothing else may change
+    let old = |r: &Report| -> Vec<Value> {
+        let all = r.diagnostics.iter();
+        all.filter(|d| d["code"] != "RP106").cloned().collect()
+    };
     let all: Vec<Value> = reports
         .iter()
-        .map(|r| json!([r.kind, r.diagnostics, r.spec, r.setup_graph]))
+        .map(|r| json!([r.kind, old(r), r.spec, r.setup_graph]))
         .collect();
     let text = json!(all).to_string();
     assert!(!text.contains("rcfd-api"), "a path of this checkout in a report");
--- a/crates/rcfd-api/tests/validate_case_shell_default_bits_f1247.rs
+++ b/crates/rcfd-api/tests/validate_case_shell_default_bits_f1247.rs
@@ -2,7 +2,7 @@
 //! against digests recorded from the base commit 01fda03b0. This file names nothing the base commit does not have.
 
 use rcfd_api::validate_case::{validate, Input, Report};
-use serde_json::json;
+use serde_json::{json, Value};
 use std::path::{Path, PathBuf};
 
 /// Recorded from the base commit: triangles, layup, two sections, s00, the shipped examples together.
@@ -26,9 +26,14 @@
 }
 
 fn digest(reports: &[Report]) -> u64 {
+    // RP106 (ADR 1419) came after the recording: the shipped fan case has it, and nothing else may change
+    let old = |r: &Report| -> Vec<Value> {
+        let all = r.diagnostics.iter();
+        all.filter(|d| d["code"] != "RP106").cloned().collect()
+    };
     let all: Vec<_> = reports
         .iter()
-        .map(|r| json!([r.kind, r.diagnostics, r.spec, r.setup_graph]))
+        .map(|r| json!([r.kind, old(r), r.spec, r.setup_graph]))
         .collect();
     let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
     let text = json!(all).to_string();
```

`solid_reads_motion_history_f1074` (10 of 11 fail) has nothing to do with this item: with B's module it fails in the same way. Its set-up is refused by the check of ADR 1398, which lets a periodic rotor move over at most one period in a step.

### C2: the case files

147 tracked files have a table `mesh` and `boundaries` and are no solid case. 60 of them could not be read to the mesh, because the mesh is not in the repository or the text is broken on purpose; none of the 60 has a rotor. The meshes of the seeds were taken from `crates/rcfd-io/tests/data/region_roles`, as their tests do.

- **Fire, right (4):** `cases/axial_fan_cgrid/axial_fan_cgrid.toml`, `cases/axial_fan_sector/axial_fan_sector.toml`, `example-projects/axial-fan/cases/fan01-passage-upwind.toml` and its copy in `example-projects-linux`.
- **Fire, false alarm (6):** `a0`, `a1`, `t1`, `t2`, `t3`, `t4` of `crates/rcfd-mcp/tests/rotor_rules_f1033/`. They have a rotor zone but no blade and no moving wall. The rule cannot see that. I expected 2.

### C3: the case texts in Rust sources

81 files under `crates/` name a rotor and a pressure outlet. Four hold no case with both (`schema.rs`, `sim.rs`, `validate_case.rs`, `rotor_rules.rs`). The other 77 were read, not run through the rule.

- **Fire, right (52):** FAN-01 and the 120 mm fans: the 14 files `fan01_*`, the 10 files `f885_*`, `f870_fan01_design_point`, `f870_time_march_b1`, `f878_fan01_lda_profiles`, `f879_fan01_check_h`, `f882_fan01_rotor_loss`, `w35b_common`, `f1191_linux_flow_results`, `fan_cgrid_case`, `fan_convection_scheme_f1324`, `fan_cycle_f1326`, `fan_sector`, `first_fan_flow_f1312`, `rotating_foundation`, `wall_leak_w34a`, `build_mesh_axial_fan_f1096`. Rings whose walls turn: `exp_rot_pc`, `f286_default_bits`, `f286_transient_sst`, `f294_default_bits`, `f294_transient_keps_sa`, `f295_common`, `f300_transient_rans`, `f302_seam_diffusivity`, `f1317/mod`, `frame_motion_f1071`, and `turbulent_restart_f1314` (`rcfd-api` and `rcfd-cli`) with `turbulent_continue_f1314`.
- **Fire, false alarm (8):** uniform flow through a zone without a blade, or Taylor-Couette flow between open ends, each with a known answer: `mrf`, `mrf_cyclic_seams_w44c`, `rotor_interface`, `f126_interfaces_transient_coupled`, `mixing_plane_run`, `revolved_sector_w45b`, `seam_flux_w33a`, `setup_graph_f1076`.
- **Silent (17):** the outlet and the rotor are in different cases, the outlet is not a ring across the axis, or the rate comes from a motion: `approved_keys_f1306`, `consistent_corrector_keys_f366`, `cylindrical_interface_w43b`, `feature_registry_f1110`, `lag_follow_f1273`, `mesh_exclude_f1119`, `motion_diagnostics_f1077`, `motion_mesh_bits_f1065`, `outer_criterion_keys_f692`, `overset_case_f312`, `participation_checks_f1118`, `sliding_deforming_case_f1044`, `sliding_point_numbering_f1044`, `sliding_swirl_report_f1203`, `sources`, `transient_sources`, `list_features_f1075`.

All 14 false alarms are test cases of the repository: either nothing turns the air there, or the answer is known.

### Deviations

- Amendments 1 and 2. Amendment 2 came after the first runs of F1 to F4 and widens the rule by one case.
- The first run of C1 did not find the meshes of the seeds and showed 4 files. The test then took them from the folder above, and C1 and C2 were run again; the second run counts.
- The brief names ADR 1407 for the measured effect; ADR 1402 is the one that measured it. ADR 1412 is on the branch `f1338-fan-radial-outlet`, so that branch should land first or together, or the message cites a record that is not there.

### Decision

By the rule above: **done, with the edit of two tests waiting for the maintainer.** The branch does not land before the answer.

Actual size: done; 0; 0; 0; 210000

### For the lead: roadmap entries

Status: partial. By the rule of this ADR it is done once the maintainer has agreed to the patch; an ADR with amendments leaves that word to the lead.

> ADR 1419, 2026-12-23, partial: validate_case gives the warning RP106 when a ring-shaped outlet holds one static pressure behind a rotor with a known rate. It names the patch, the measured effect (static rise 4.08 against 7.73 Pa on the default 120 mm fan, ADR 1412; the small fan never settles, ADR 1402) and the keys of radial_equilibrium_outlet for the case. Silent for a rate of 0, an outlet that is no ring across the axis, too little swirl (below 3 percent of the dynamic pressure), the patch before a mixing plane and runs that refuse this outlet. 147 case files: 10 fire, 6 of them false alarms (test seeds without a blade); 77 case texts in tests: 60 fire, 8 false. A warning in validate_case only; no result, hash or exit code changes. Two tests that pin the reports of the shipped examples leave RP106 out of their digest.

Gap: Every limit is met. Two existing tests, which pin the reports of the shipped examples, fail until the maintainer agrees to the patch in ADR 1419 addendum 1. The ADR has two amendments, so done is the lead's to write.
