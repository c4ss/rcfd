# ADR 1335: F-760 registration: the 25 test files read against the ADR that describes each

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/audit-gaps-1222.md` ([the brief](briefs/audit-gaps-1222.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `audit-gaps-1222`, base 7e7b98342, scratch folder
`E:/projects/cfd/w49i-work/audit-gaps-scratch`.

Size (agent): done; 0; 0; 0; 120000

## What is missing

F-760 asks: "Each of the 25 binaries listed in ADR 0679 addendum 1 is named in the ADR that registered or first described it, found by reading
the code and the git history, with no Rust file edited; the index shows at most 5 unmapped integration binaries with tests; a registered
sample of the new mappings is read." [ADR 0685](0685-f760-registration-adr-text-for-the-25-unmapped-integration-test-binaries.md) named 20 in
an existing ADR and five only in itself, because no ADR described them; of a sample of 8, `workflow_engine` was mapped to an ADR that does
not describe it. ADRs 0706 to 0710 ([ADR 0705](0705-f769-registration-adrs-for-the-five-feature-groups-that-no-adr-describes.md)) have since
been written for these six files and for the two `workflow.rs`.

The gap in the roadmap adds that the index must give the describing ADR as the primary one (F-793). The acceptance does not ask that;
the agent of this ADR wrote that gap and withdraws the condition. The primary is reported here, without a limit.

## The mapping that is read

The files of ADR 0685's first table keep the ADR of that table, except `rcfd-assistant/workflow_engine`, `rcfd-assistant/workflow` and
`rcfd-api/workflow`. Those three and the five of its second table take their group ADR: 0706 (`rcfd-assistant/physics_workflow`,
`rcfd-assistant/workflow_engine`, `rcfd-assistant/workflow`, `rcfd-api/workflow`), 0707 (`rcfd-turb/channel_wall_function`), 0708
(`rcfd-cli/physics_cases`), 0709 (`rcfd-api/mesh_params`), 0710 (`rcfd-core/table_expr`). That is 17 and 8 files.

**The criterion, fixed before the reading.** A mapping agrees if all three hold: (1) the ADR names the file by its path; (2) the ADR's text,
other than a sentence that only lists the file, states the feature that at least one `#[test]` of the file checks; (3) no ADR with a lower number
describes that feature more closely, looked for with `git grep` for the item number and the feature's words. The passage and one test are
written down for every file. An ADR that only names the item number fails (2). A note appended by ADR 0685 counts for (1) only.

Disclosed: ADR 0685's reading of 8 files and [ADR 0704](0704-f786-registration-a-second-reader-for-the-primary-adr-samples.md)'s summary were read
before this text, and the three weak ones ADR 0685 expected (`datapack`, `workflow`, `properties`) are known.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | mappings that agree by the criterion, all 25 read | 25 of 25 | the word "each" of the acceptance | 23 to 25 | none | code verification |
| A2 | unmapped integration binaries with tests that belong to the 25, in `scripts/adr_test_index.py` run once on this branch | 0 | stricter than the acceptance's 5 | 0 | exact | code verification |
| A3 | unmapped integration binaries with tests in the whole index | <= 5 | the acceptance | 0 to 5; the tree has grown since | 1 | code verification |
| A4 | Rust files changed by the commits of ADRs 0685, 0705 to 0710 and this one | 0 | the acceptance | 0 | exact | unchanged default output |
| R | the primary ADR the index gives the 25 | none (reported) | the gap | as in ADR 0705 B6 | n/a | code verification |

**Decision rule.** F-760 is done if A1 to A4 hold; otherwise it stays partial and the files that fail are named. No note is added to an ADR
to make a mapping agree after the reading.

**Not covered**: whether the limits in the files hold; the primary ADR (F-793); files added after ADR 0679.

## Addendum 1: results (2026-12-22)

Registration: 534863f34. The index was run once on it. The crate `rcfd-assistant` was removed at f59030480 (F-838), so six of the 25 files no longer
exist; they were read at the commit before it.

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | 25 of 25 | **25 of 25**, four of them weak (below) | yes |
| A2 | 0 | 0; 19 files are in the index, each of their 78 tests with the ADR below among its ADRs | yes |
| A3 | <= 5 | **0** with tests (2 of 1505 integration binaries are unmapped, both without tests) | yes |
| A4 | 0 | 0 in the 6 commits that touch ADRs 0685 and 0705 to 0710, and in this ADR's | yes |
| R | none | the describing ADR is the primary of 14 files; `rcfd-api/workflow` has 0123 and `channel_wall_function`, `physics_cases`, `mesh_params`, `table_expr` have 0685; six files are gone | reported |

**A1, the reading.** Every ADR names its file by path (checked by script).

| File | ADR | Passage outside the note of ADR 0685 | A test it covers |
|---|---|---|---|
| assistant/full_loop | 0004 | "Tools run in-process ... the gate is enforced below the UI" | `the_gate_is_enforced_below_the_ui` |
| assistant/keychain | 0004 | keys: environment, keychain, `keys.json`; "Writes are read back"; in-memory backend | `a_backend_that_forgets_writes_is_detected` |
| api/sources | 0008 | the `BodyForce` path and the Coriolis term of `rotating_frame` | `rotating_channel_has_a_parabolic_profile_and_geostrophic_pressure` |
| io/interchange | 0011 | the acceptance criteria for F-119 | `stl_ascii_round_trip_of_box_boundary` |
| post/gltf | 0011 | GLB structural validation (F-117) | `corrupted_files_are_rejected_by_the_check` |
| api/non_conformal_case | 0024 | C2, `channel_2d_interface` through the settings tree | `non_conformal_channel_runs_and_conserves_mass` |
| fv/non_conformal | 0024 | section C, C1, `join_non_conformal` of two blocks | `linear_temperature_field_is_reproduced_across_the_interface` |
| assistant/eval | 0025 | **weak**: one line, "F-094: eval harness C1-C8 all pass (its note)" | `eval_suite_meets_the_registered_criteria` |
| api/scalars, fv/species | 0027 | **weak**, both: "the species transport of the constant-density incompressible flow solver (F-053)", as context for the chemistry | `species_mixing_layer_...`, `mixing_layer_conserves_...` |
| api/runctl | 0031 | D5 and the contract of `supports_checkpoint` | `restored_checkpoint_reproduces_...` |
| post/interpolate, cli/interpolate | 0031 | the modes `gradient` and `conservative`; the `--interpolate-*` flags | `linear_field_is_reproduced_inside_the_hull`, `interpolated_start_...` |
| api/properties | 0036 | P1, "the F-053 test (`tests/properties.rs`, k = k0(1 + beta (T-300)))" | `conduction_with_temperature_dependent_conductivity_...` |
| cli/data | 0060 | section "Data pack", `cargo test -p rcfd-cli --test data` | `data_list_verify_and_provenance_work_offline` |
| io/datapack | 0060 | **weak**: the same section, "five datasets were added to `validation-data/manifest.json`" | `manifest_is_valid_and_covers_the_roadmap_datasets` |
| api/udf | 0088 | F-122's module mechanism, hooks and limit 1e-9; "the F-122 tests `tests/udf.rs`" | `constant_momentum_source_equals_body_force` |
| assistant/physics_workflow, assistant/workflow_engine, assistant/workflow, api/workflow | 0706 | "The feature" and a limits table per file | every test is a row |
| turb/channel_wall_function | 0707 | "The feature", "The channel" | both tests are rows |
| cli/physics_cases | 0708 | "The feature", C1 to C7 | every test is a row |
| api/mesh_params | 0709 | "The feature", M1 to M4 | every test is a row |
| core/table_expr | 0710 | "The feature", limits table | both tests are rows |

Criterion (3): lower ADRs that name the same items were looked at (F-031 in 0005, F-114 in 0008, F-125 in 0013 and 0020); each only uses or
names the item. The weak ones state the feature in a line or two and none of the file's limits. A reader who asks for a description of the
checks would refuse them; the criterion did not ask that.

**Not covered**: one reader, who also wrote the criterion; no test of the 25 files was run.

Size (agent), actual: done; 0; 0; 0; about 110000

**Decision by the rule: done.** A1 to A4 hold.

## For the lead: roadmap entries

Status proposed: F-760 done, gap removed. F-793 (the primary ADR) stays as it is. The proposal is `docs/roadmap/proposals/1335-F-760.json`.

> ADR 1335, 2026-12-22, done: all 25 files read against the ADR that describes them, 17 as ADR 0685 mapped them and 8 with ADRs 0706 to 0710: 25 of 25 agree by a criterion registered before the reading, four of them weakly (eval, scalars, species, datapack: the ADR states the feature in a line). The index shows 0 unmapped integration binaries with tests; no Rust file was edited. Six of the files left with rcfd-assistant (F-838) and were read from the history. The primary ADR of five files is still not the describing one (F-793); the acceptance does not ask it.
