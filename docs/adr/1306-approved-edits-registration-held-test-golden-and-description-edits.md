# ADR 1306: registration: the held edits of existing tests, goldens and descriptions that the maintainer approved on 2026-12-22 (F-1070, F-1076, F-1111, F-1072, F-1075, F-1117, F-1247, F-1248, F-1067, F-565, F-1119)

Status: **REGISTERED 2026-12-22, written before any of these edits and before any run of their checks.** Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1306-approved-edits.md` ([the brief](briefs/f1306-approved-edits.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1306-approved-edits` at f205721b2, scratch folder
`E:/projects/cfd/w49i-work/f1306-approved-edits-scratch`.

Size (agent): partial; 0; 0; 1; 400000

(Partial because F-1111 keeps a held part, the coupled case. Every other item is expected done.)

## The approval

The maintainer wrote on 2026-12-22: "i approve all 22 decisions". The numbers below are those of that list, as the brief gives them.
Each is used no further than its text. Decision 5 (F-1034), decision 14 (the schema move) and the codes VC261 to VC265 of F-1118 are
not touched. An edit that needs more than its text is left out and reported with its diff.

## What was read

The brief, the rules, AGENTS.md; the addenda of ADRs 1258, 1261, 1266, 1269, 1272, 1274, 1275, 1276, 1277, 1278, 1281, 1283, 1298, 1299
and 1301, the check tables of 1260 and 1269; the roadmap entries of the eleven items and of F-1253. The code: `motions.rs`,
`motion_catalogue.rs`, `motion_coupling.rs`, the parts of `sim/sliding.rs`, `dynmesh.rs`, `frame_motion.rs`, `solid_case.rs`, `mixing_run.rs`,
`participation.rs` and `project.rs` that the edits touch; the tests named below. Nothing was run.

## The edits, one commit each

| Decision | Item | File and edit | What goes with it |
| --- | --- | --- | --- |
| 6 | F-1070 | `motions_connectors_f1069.rs`: three rows in `ROWS`: `motions.*.mass`, `motions.*.initial.position`, `motions.*.initial.velocity` (39 to 42) | E1 below: the three keys |
| 7 | F-1076 | `validate_case` description and its entry in `tools_list_project_f270.json`: one sentence on `setup_graph` | none |
| 8 | F-1111 | `feature_registry_f1230.rs`: `mixing_agreement` (K2) and the violations of K3 evaluate the one condition of `mixing_plane` that names `mixing_plane.transient_coupled` as a conflict, F-1230's own, and not all conditions | E2: the condition `mx_alg` |
| 9 | F-1072 | `runner_w47b.rs`, `s4a`: the four lines of ADR 1269, letter for letter | none |
| 10 | F-1075 | `list_features` description and golden: the sentence of ADR 1275, letter for letter, before "Filter by case" | none |
| 11 | F-1117, F-1247, F-1248 | `validate_case` description and golden: VC260 and the region roles, MG004, MG007; `inspect_mesh`: roles and solid cases; `docs/mcp-tools.md`: MG004, the only one it lacks | none |
| 12 | F-1067 | `motions_connectors_f1069.rs`: the refusal row "implicit coupling" goes (18 to 17), five rows in `ROWS`: `motions.*.coupling.` `first_factor`, `max_iterations`, `relaxation`, `tolerance`, `torque_scale` (42 to 47) | E3: the keys |
| 13 | F-565 | the `random_bar_force` digests of `solid_case_nl_transient_f1142.rs` (the report's; the files' stays) and `solid_nl_transient_f1144.rs` (command line and tool) | E4: the key `response` |
| 15 | F-1119 | `participation.rs`: the row `("excluded_zones", "excluded")` of `ROLE_FEATURES`, `(2, 1)` to `(3, 1)`; `excluded_zone_f1119.rs`: the `#[ignore]` of `h1_the_zone_has_the_role_excluded` goes | none |

**Decision 6 is more than a list.** The brief says "the rows of its new keys". The ten keys F-1070 built are under `dynamic_mesh` and
are not what `ROWS` guards. The question (ADR 1258, question 1, option (b)) was: allow an edit of `ROWS` "and add the drawn names", which are
`mass`, `initial.position` and `initial.velocity`. A row in `ROWS` without its key fails K2, so the keys are built here, and nothing of the drawn
`[motions.<name>.coupling]` for a dynamic mesh: `[dynamic_mesh.region_coupling]` does that already.

### E1. The state and the mass of a translation (decision 6)

- `mass` (kg, not negative): the DOF's inertia of a solved translation, in place of `inertia`, which keeps working. Both together, and `mass` on a
  rotation, are refused at `motions.<n>.mass`; on another kind as every key of a solved motion.
- `initial.position` (m): the distance along the unit axis from `origin` to the reference point at `t = 0`, where the mesh as given is. The DOF
  starts at `axis . origin + position`. `initial.velocity` (m/s): its rate at `t = 0`.
- An `initial` table on a translation is refused only where it sets `angle` or `angular_velocity`, still at `motions.<n>.initial` (the row "initial" of
  `region_motion_f1070.rs` stays as it is); `position` and `velocity` on a rotation are refused at their keys.
- The equation is `m x'' = F + connectors` from `(x0, v0)`, as `DofSpec::starting` of ADR 1258 has it. No solver line changes.

### E2. `mx_alg` (decision 8)

The condition as ADR 1266 wrote it, `requires`, enforced by `mixing_run.rs::check`: the algorithm is `simple` or `simplec`, or
`mixing_plane.transient_coupled` is true with `piso`, `pimple` or `coupled`. It stands in the entry of `mixing_plane` itself and not in the list
`conditions_f1111`, whose number (125) and seeds `feature_registry_f1111.rs` pins; an edit of that test is not approved.

### E3. The implicit coupling from a case file (decision 12)

`[motions.<n>.coupling]`: `scheme` gains the value `implicit`; `relaxation` = `aitken` (default), `least_squares` or `fixed`; `first_factor` (0.5, in
(0, 2)): the fixed factor, or the factor of a step's first update; `tolerance` (1e-8, positive); `torque_scale` (N m of the whole rotor, 0, not
negative); `max_iterations` (20, at least 1). They are the fields of `RotationCoupling`; Aitken's cap 2 and the column filter 1e-2 are those of
`cosim.rs`, and 0.5, 1e-8 and 20 those of ADR 1274's checks. A key written for `implicit` while `scheme` is `explicit` is refused, and so is `implicit` on a
motion that `[mesh.sliding]` does not name: a dynamic mesh has its own coupling table and a rotating frame has the explicit step only.

**Left to F-1253:** the solver key of the implicit periodic partner (ADR 0664), the warning for a sector pair without it, and so the
light rotor's decay on a sector from a case file, which misses without the partner (4.85e-2, limit 2.15e-2, ADR 1283).

### E4. `response` (decision 13)

`report.json` of `[random_vibration]` gets the list (`node`, `component`, `m0`, `rms`, `zero_crossing_rate`) under `response`, always. Until now it was put under
`outputs`, which `write_report_any` replaced by the map of files.

New keys are optional or left out of the text and the hash while they hold their default, so a case without them keeps both. The Studio inventory gains
rows and one appended enumeration value, under the maintainer's standing answer of 2026-12-17.

## Checks

"Older" means the limit stands in the ADR named and is not changed. New test files: `crates/rcfd-api/tests/approved_keys_f1306.rs` (A, C, D) and
`crates/rcfd-api/tests/mixing_plane_algorithm_f1306.rs` (B).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 (6) spring piston with `mass` against `inertia`; with `origin` 0 and `initial.position` X against `origin` X; 100 steps: flow, mesh, position, rate | 0 values differ | tolerances row 1 (one computation) | 0 | exact | code verification |
| A2 (6) `initial.velocity` against the same `six_dof` run with `velocity`, loose (200 steps) and strong (50 steps) | 0 differ | ADR 1258 P2, P3 (older) | 0 | exact | code verification |
| A2c the velocity one part in 1e6 larger | more than 0 differ | control of A2 | all | exact | code verification |
| A3 (6) refusals: `mass` with `inertia`; on a rotation; on a prescribed motion; negative; `position`, `velocity` on a rotation; `angle`, `angular_velocity` on a translation | 8 of 8 at the path and line stated above | the approval; ADR 1258 R2 | 8 | exact | code verification |
| B1 (8) `mx_alg` against `mixing_run::check` at `mixing_plane.enabled` on the 36 cases of ADR 1238 (six algorithms, two advances, key absent, false, true) | 36 of 36 agree; fires in 18 | ADR 1266 Z2 (older) | 36; 18 | exact | code verification |
| B2 (8) `feature_registry_f1230` with K2 and K3 edited | 36 of 36, on in 36, fires in 2; 72 of 72 and 0 violations; all tests pass | ADR 1238 (older) | as stated | exact | code verification |
| B3 (8) `feature_registry_f1111` unedited, and `f1108`, `f1109`, `f1110`, `f1112`, `f1113`, `f1140` | pass | ADR 1266 Z1 to N1, A3b, E1 (older) | pass | exact | unchanged default output |
| C1 (12) the light free rotor (`I = 0.01`) with the keys against `set_rotation_coupling` with the same numbers, annulus and sector, with `aitken`, `least_squares` and `fixed` (0.2), 10 steps: velocity, pressure, flux, every column of the history | 0 values differ | F-1253's acceptance ("bit for bit") | 0 | exact | code verification |
| C2 (12) against the explicit case | more than 0 differ; more than 1 iteration in each step | control of C1 | as stated | exact | code verification |
| C3 (12) `max_iterations = 1` against the explicit case; `fixed` with factor 1 and cap 5 | 0 differ; stops in step 1, "did not converge" | ADR 1274 B1, H2 (older) | as stated | exact | code verification |
| C4 (12) refusals: `tolerance` 0; `first_factor` 0 and 2; `torque_scale` -1; `max_iterations` 0; `tolerance` with `explicit`; `implicit` on the motion of a dynamic mesh, of a rotating frame, and of nothing | 9 of 9 at the key and line | the approval; ADR 1274 R4 | 9 | exact | code verification |
| C5 (6, 12) a case with an `initial` and a `coupling` table as they were possible before: its data | none of the 8 new keys | rule 3 | 0 | exact | unchanged default output |
| C6 (6, 12) `motions_connectors_f1069`, edited, with K2: the inventory's rows | pass; 0 removed, 8 added, 1 changed (the appended value) | the approval | as stated | exact | unchanged default output |
| D1 (13) the report of `random_bar_force.toml` without `response`: its digest against the one pinned before this ADR, `0x880c51064d8a2a52`; the digest of its files | equal; `0xcbf29ce484222325` | the approval ("nothing else changes") | equal | exact | unchanged default output |
| D2 (13) the command line's four outputs and the tool's two replies of ADR 1016 D1, base against head, with `response` taken out (scratch comparison) | equal | the approval | equal | exact | unchanged default output |
| D3 (13) `response` against the moments of the library result of the same run | 0 numbers differ | ADR 1278 A1 (older) | 0 | exact | code verification |
| D4 (13) the two edited files: all other digests | equal, unedited: 67 of 67 and 66 of 66 | ADR 1016 B1, D1 (older) | equal | exact | unchanged default output |
| G1 (7, 10, 11) the tools list: entries changed against the base | exactly `validate_case`, `inspect_mesh`, `list_features`, and in them only `description` | the approval | 3 | exact | unchanged default output |
| G2 the tests that read the tool list and the pages: `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `doc_counts_f1021`, `list_features_f1026`, `_f1114`, `_f1075`, `setup_graph_f1076`, `region_roles_f1117`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `validate_case_f1032`, `validate_case_corrected_f1032`, `validate_case_feature_rules_f1116` | pass, unedited | ADRs 1272, 1277, 1276 T1 (older) | pass | exact | unchanged default output |
| H1 (15) `excluded_zone_f1119` with the test no longer ignored; `--lib` of rcfd-api | pass | ADR 1281 H1 (older) | pass | exact | code verification |
| S1 (9) `s4a` as edited, 50 runs; 3 runs on a scratch copy with ADR 1269's 3 s sleep before the assertion | 0 of 53 fail | ADR 1269 E (older) | 0 | exact | code verification |
| S2 (9) one run of the rows of ADR 1260: `motion_outcomes_f1072`, `motion_history_f1072`, `motion_metrics_f1072` and its row X, `runner_w47b` whole | pass | ADR 1269 X2 (older) | pass | exact | unchanged default output |
| R1 the existing files on the changed code: `region_motion_f1070`, `solved_rotation_implicit_f1067`, `_sector_f1067`, `_sst_f1067`, `frame_motion_f1071`, `solid_case_random_f565`, `solid_case_part2_f435`, `mesh_exclude_f1119`, `mixing_plane_run`, `case_hashes_w48u`, `case_schema_page`, `solid_cli_f405`, `solid_tools_f405`, the files that build the examples of `docs/`, `docs_site` | pass, unedited | rule 7 | pass | exact | unchanged default output |
| BH `baseline_hashes` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q1 `rustfmt --edition 2021 --check` on the touched files; clippy of the touched crates, all targets, `-D warnings`; `git apply --check` on every tracked `*.mutation.patch`; the proposal check; `process_report.py --check` | clean; the last may name `docs/adr/index.md` only | rules 7, 9 | clean | exact | code verification |

**Mutations** (on the worktree, the file restored after each). MU1: the sliding run takes no coupling from the case: C1; committed as
`approved_keys_f1306.mutation.patch`. MU2: `least_squares` read as `aitken`: C1. MU3: `initial.velocity` not read: A2. MU4: `mx_alg` without `coupled`: B1. MU5:
`response` with `m0` in the place of `rms`: D3.

## Decision rule

Per item, by its own older rule: **F-1072** is done when S1 and S2 are met (ADR 1269: X2 met, and A no longer left standing once the test is edited).
**F-1111** stays partial when B1 to B3 are met: `mx_alg` is entered, the coupled case still waits for F-404's table (ADR 1266, question 2).
**F-1070, F-1075, F-1076, F-1117, F-1067, F-565, F-1119** are done and stay so; each gets a note when its rows are met. **F-1248** is done by ADR 1298 and
**F-1247** by ADR 1299 with decision 21, which the lead applies; here only the note on the description. F-1253 stays open for what E3
leaves. An edit whose row misses is taken out again and its item keeps the status it has. A miss is kept by rule 2.

## Not covered

The accuracy of a sub-iterated rotor from a case file beyond C1 (it is the library's, ADR 1283); restarts; the coupling of a dynamic mesh or a rotating frame
under `[motions.<n>.coupling]`; `s4c` of `runner_w47b.rs`, which has the weakness of `s4a` and is not in the approval.

## Amendment 1: `mx_alg` has no id in the file (written before the corrected run)

The first run of B1 to B3 failed as a whole: `FeatureRegistry::parse` refuses the key `id` in an entry of a feature ("unknown key 'id'"), so the
built-in registry did not load. Ids belong to the top-level lists, which other tests pin. The condition stands in the entry of `mixing_plane` without an
id, as F-1230's own conflict does; its text is unchanged. B1 selects the one requirement of the feature without an id. No limit changes. B1 to B3 are run
again on this text; the failed run is kept as the first one.

## Amendment 2: the last three texts of C4 (written before their corrected run)

In the first run C4 held for its first six rows and stopped at the seventh, `implicit` on the motion of a dynamic mesh: the refusal came at
`motions.piston.coupling.scheme` with its message, but at line 43, the header of the motion, and the test wanted line 48. The test wrote the table inline
(`coupling = { scheme = "implicit" }`), and the line finder of the loader does not look into an inline table two levels down. That is older behaviour of every
key and is not changed here. The three texts now write `[motions.<n>.coupling]` as a table, as the documentation does. The paths, the messages and the limit
(9 of 9) stay. C4 is run again whole; no other row of this file is.

## Amendment 3: decision 15 is taken out (written before the runs on the code without it)

With the row `("excluded_zones", "excluded")`, `(3, 1)` and H1 no longer ignored, H1 and the count passed, but `--lib` of rcfd-api failed in one test that the
approval does not name: `an_excluded_zone_that_the_mesh_lost_has_its_role` (`participation.rs`, ADR 1281) adds the same rule by hand, because the row was held.
With the row in the table the key is claimed twice: paths `["solids.s.cell_zone", "mesh.exclude.zones", "mesh.exclude.zones"]` where the test wants the last one once.
Decision 15 so needs the edit of one more existing test. By the brief and by the decision rule the edit is left out: its commit is reverted, F-1119 keeps its status
and its held row, and the diff that is needed is in addendum 1. ADR 1281 ran that test on the code without the row only.

`--lib` of rcfd-api is also in row S2 (F-1072). Its one failure is this one, which no edit of F-1072 touches; S2's `--lib` files, and every check of the table that
reads `participation.rs`, are run on the code without the row. The first run is kept as a miss of H1's second half.

## Amendment 4: decisions 6 and 12 are taken out too, and the key `response` keeps its place (written before the runs on the final code)

R1's list of files that read the inventory held `sliding_deforming_case_f1044`, whose check D1 (ADR 1294) failed: it pins the digest of the JSON of the whole case
schema without `wall_displacement` (`BASE_SCHEMA = 14310203211931309339`). The base has that digest; with the eight new keys, the value `implicit` and their
descriptions it is 15326903424819181075. The same test's texts, data and hashes of three cases are equal, and so is everything else that was run.

**Any new key of the flow case's schema changes that number**, so decisions 6 and 12 cannot be carried out by the edits they name: each needs the edit of one line of
a test that the approval does not name. By the brief (no other existing test, golden or hash) and by the decision rule both are taken out: the keys, the
rows of `ROWS`, the case-file refusal of `implicit`, the inventory, the pages and tests A and C. F-1070 and F-1067 keep their status and their notes. The code is not
thrown away: it stands, with its tests and its committed mutation, on the local branch `f1306-held-keys` (addendum 1 has its commit and the one-line diff it needs).

What stays on the gate branch: decisions 7, 8, 9, 10, 11 and 13. The committed mutation is therefore MU5 (`approved_keys_f1306.mutation.patch`, D3) and not MU1; MU1 is on the held
branch. The test file keeps its registered name and has check D only. No limit changes. Everything that reads the changed code is run again on it.

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Nothing above this addendum is changed but by the four amendments. The final run is on the code of the commit "Committed
mutation MU5" in the release profile: 878 tests passed and 0 failed in it, beside the two mutations.

| Decision | Item | In the branch | Commit |
| --- | --- | --- | --- |
| 7 | F-1076 | yes | 4554b059c |
| 9 | F-1072 | yes | eab1db86d |
| 10 | F-1075 | yes | a776ac210 |
| 11 | F-1117, F-1247, F-1248 | yes | 935703e3a |
| 8 | F-1111 | yes | 0f41c0183, caab4ead3 (amendment 1) |
| 13 | F-565 | yes | f264d550c (the key), f4777b72d (the digests) |
| 15 | F-1119 | **no**, amendment 3 | dcd88d522, reverted in 38ec09b8e |
| 6 | F-1070 | **no**, amendment 4 | afcbe4a85, reverted |
| 12 | F-1067 | **no**, amendment 4 | 7f98e729d, reverted |

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| B1 | 36 of 36; fires in 18 | 36 of 36; 18 (first run: the registry did not load, amendment 1) | yes |
| B2 | 36 of 36, on in 36, 2; 72 of 72, 0 violations | the same; 6 of 6 tests | yes |
| B3 | pass | f1108 to f1113 and f1140, unedited: 0 failed | yes |
| D1 | `0x880c51064d8a2a52` without `response`; files `0xcbf29ce484222325` | equal; equal | yes |
| D2 | equal without `response` | 8 of 8 parts equal, `--check` and `solid_check` with every byte | yes |
| D3 | 0 numbers differ | 0 of 4 rows | yes |
| D4 | 67 of 67, 66 of 66 others | 67 of 67, 66 of 66; new digests: report `0xf4c0e69b28005d26`, command line `0x970a1a611c53d4f7`, tool `0x958ea894e8f11d8f` | yes |
| G1 | the three tools, `description` only | the three, `description` only, of 81 tools | yes |
| G2 | pass | 0 failed | yes |
| S1 | 0 of 53 fail | 0 of 50; 0 of 3 with the 3 s sleep | yes |
| S2 | pass | 0 failed, `runner_w47b` 13 passed and 1 ignored | yes |
| R1, BH | pass, unedited | 0 failed; `baseline_hashes` 3 passed, 1 ignored | yes |
| H1 | pass | H1 and the count pass with the row; `--lib` of rcfd-api 1 failed (amendment 3) | **no** |
| A1, A2, A2c, A3 | 0; 0; more than 0; 8 of 8 | 0 of 121300 twice; 0 of 242600 and 0 of 60650; 8260 of 12130; 8 of 8 | yes, held branch |
| C1, C2 | 0; more than 0, more than 1 iteration | 0 of 475517 (annulus) and 0 of 81127 (sector) with each relaxation; at least 10302 differ, 3 to 12 iterations | yes, held branch |
| C3 | 0; stops in step 1 | 0 of 237762; stops in step 1 | yes, held branch |
| C4 | 9 of 9 | 9 of 9 in the second run (amendment 2) | yes, held branch |
| C5, C6 | none; 0 removed, 8 added, 1 changed | none; the same | yes, held branch |
| R1 with the keys | pass | `sliding_deforming_case_f1044` D1 failed: the schema's digest (amendment 4) | **no** |
| Q1 | clean | rustfmt clean, 402 patches apply, clippy clean, `process_report --check` names `docs/adr/index.md` only | yes |

S1's 50 runs were made before decisions 6 and 12 were taken out; the runner and its test did not change after them. The rows of S2 whose binaries were stale in the first
pass (the `rcfd` program had been built with the registry of amendment 1's first run) were stopped and are not counted.

**Mutations.** 5 of 5 caught: MU1 (324461 values differ in C1), MU2 (201242), MU3 (165200 in A2), MU4 (34 of 36 in B1), MU5 (4 numbers in D3).

**The diffs that are needed.**

Decision 15, tried on the code with the row (the four tests of `participation.rs` pass). In `an_excluded_zone_that_the_mesh_lost_has_its_role`:

```diff
-        let mut with = rules("flow");
-        let registry = FeatureRegistry::builtin();
-        let at = &registry.feature("excluded_zones").unwrap().attachments[0];
-        with.push(Rule {
-            role: "excluded",
-            path: at.path.clone(),
-            kinds: at.kinds.clone(),
-            variant: None,
-        });
+        let with = rules("flow");
```

Decisions 6 and 12, in `sliding_deforming_case_f1044.rs` (the number holds for the schema of the branch `f1306-held-keys`, commit 5471a5373, and must be read again on another):

```diff
-const BASE_SCHEMA: u64 = 14310203211931309339;
+const BASE_SCHEMA: u64 = 15326903424819181075;
```

As the test stands, no item can add a key to the flow case's schema without editing it. A check that takes the later keys out, or that compares only its own table, would not
have that effect.

**Found on the way.** `s4c` of `runner_w47b.rs` has the weakness of `s4a` (ADR 1269) and is not in the approval. The header of `excluded_zone_f1119.rs` still says that H1 is held,
which is true again.

Size (actual): partial; 0; 0; 2; 600000 (the bytes read are an estimate).

## Open questions for the maintainer

1. `BASE_SCHEMA` of `sliding_deforming_case_f1044.rs` (decisions 6 and 12): (a) change the number with each merge that adds a key; (b) let the test compare the part of
   the schema that F-1044 changed, so that later keys pass; (c) leave both decisions out. Recommendation: (b), with (a) for this merge if (b) should wait.
2. `an_excluded_zone_that_the_mesh_lost_has_its_role` (decision 15): (a) the edit above; (b) leave the zone without its role. Recommendation: (a).

### For the lead: roadmap entries

> F-1072, status: done.

> Note: ADR 1306, 2026-12-22, done: the maintainer approved the four-line edit of s4a in runner_w47b.rs (decision 9 of 2026-12-22); the run is paused until the new runner is up, so that it cannot end before the test looks at it. The edited test passed 50 of 50 runs and 3 of 3 with a 3 s sleep before its assertion, and one run of every row of ADR 1260 was clean, so both conditions of ADR 1269 are met. s4c has the same weakness and was not part of the answer.

> F-1111, status: partial.

> Note: ADR 1306, 2026-12-22, partial: the algorithm requirement of the mixing plane is in the registry, in the entry of the feature itself, after the maintainer approved that K2 and K3 of feature_registry_f1230.rs check F-1230's own conflict only (decision 8 of 2026-12-22). It fires in 18 of 36 cases, exactly where mixing_run::check refuses the algorithm; every older registry test passes unedited.

> gap: the coupled case is not entered, since F-404's [solid] table is not in the schema (ADR 1266 question 2); every other condition is in the registry.

> F-565, status: done.

> Note: ADR 1306, 2026-12-22, done: report.json of [random_vibration] lists its outputs (node, component, m0, rms, zero_crossing_rate) under response; before, the list was put under outputs and overwritten by the map of files. Without response the report has the digest pinned before the change, and the command line's and the tool's replies are equal; the pinned digests of random_bar_force changed with it (decision 13 of 2026-12-22), the other 67 and 66 stayed.

> F-1075, status: done.

> Note: ADR 1306, 2026-12-22, done: the description of the tool list_features and its golden name the lists of motions, connectors and techniques of the first page (decision 10 of 2026-12-22).

> F-1076, status: done.

> Note: ADR 1306, 2026-12-22, done: the description of the tool validate_case and its golden name setup_graph, with its nodes and edges (decision 7 of 2026-12-22).

> F-1117, status: done.

> Note: ADR 1306, 2026-12-22, done: the descriptions of validate_case and inspect_mesh and their golden name the roles per physics, the error VC260 and that inspect_mesh takes a solid case (decision 11 of 2026-12-22). MG004 and MG007 of F-1247 and F-1248 are named there too.

F-1070, F-1067 and F-1119 keep their status and notes. F-1247 and F-1248 have the proposals of ADRs 1299 and 1298; the clause "held" at the end of their notes is no longer true with this branch. F-1253 stays todo.
