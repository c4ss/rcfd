# ADR 1284: F-1121 registration: the checks of ADR 1280 run again, unamended, with the role of the key and rigid with excluded

Status: **REGISTERED 2026-12-22, written before the code of its new rows and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1121-solid-set-rigid.md` ([the brief](briefs/f1121-solid-set-rigid.md)) and the lead's order of 2026-12-22 for
the held role and one re-run under rule 13, and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1121-solid-set-rigid` after its merge of the lead's local branch
`lead-batch3-1222` (6a26e8ad5); that commit is the base of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f1121-solid-set-rigid-scratch`.

Size (agent): done; 0; 0; 1; 250000

(No test over two minutes. The question is the one of ADR 1280, the schema and registry entry, which is with the maintainer.)

## Why

[ADR 1280](1280-f1121-registration-a-rigid-element-set-of-the-solid-case.md) decided partial for F-1121: every clause of the
acceptance was met by a measured check, but most rows only after amendments of the test set-ups. **Its three amendments, and
the first runs they answer, stay on record**; nothing here replaces them. This registration runs the same table once, with the
corrected set-ups as they are committed and the limits as they were registered. It adds the part that ADR 1280 held and that
can now be built without editing a test: [ADR 1279](1279-f1120-registration-solid-element-sets-excluded-from-the-model.md) D5
brought `BESIDE_SCHEMA`, the table of the keys that give a role and are read beside the schema.

**Taken unchanged from ADR 1280:** the acceptance and its clauses a1 to a6, the design D1 to D5, the arithmetic, the cases, the
exact forms of addendum 1, every limit and source, the mutations MU1 to MU6 and what is not covered. The test file
`solid_case_rigid_region_f1121.rs` is not changed. Known beforehand: the results of ADR 1280's addendum 4, which are the
estimates below. The library around the key is new since then (the merge: F-1120, F-565 and others).

**Read for the new part:** `validate_case/participation.rs`, the solid half of `validate_case.rs`, `inspect_solid_case` in
`rcfd-workspace`, `solid_case/excluded_sets.rs` and `excluded_role_f1120.rs`, all as merged. No numerical method is added.

## Design of the new part

**D7, the role.** `BESIDE_SCHEMA` gains one row: solid, `rigid`, `rigid_sets.{name}.element_set`, element set. The set the key
names is then `rigid` in `validate_case` and `inspect_mesh`, and VC260 names both paths when `mesh.excluded_sets` names the same
set. As for `mesh.excluded_sets`, the role is by name: another set that lies inside the region keeps the role `deformable`. This
replaces D6 of ADR 1280. The registry entry, the schema row and the edits of existing tests stay held.

**D8, rigid and excluded in a run.** The exclusion comes first (ADR 1279 D2): the mesh is reduced and its sets restricted, then the
key makes its rigid set from what is left. So:

- a set of which nothing is left is refused at `rigid_sets.<name>.element_set`. After the merge the message would only say that the
  set does not exist, which misleads, since the mesh file has it. The key joins the references that ADR 1279 D4 looks up, and the message
  names the set and `mesh.excluded_sets`, as for `rigid_sets.<name>.set`;
- a set that loses a part is rigid with the rest, about the centre of mass of the rest when no `reference` is given.

Code: one row in `participation.rs`, one loop in `emptied` of `excluded_sets.rs`, the page.

## Checks

The text of each row up to N2 is that of ADR 1280 with its addenda 1 to 3; the short form here names it. New are P1, P2, E1 and E2: P
in `crates/rcfd-mcp/tests/rigid_role_f1121.rs`, on two hexahedra with the volumes `core` and `tip`; E in
`crates/rcfd-api/tests/solid_case_rigid_excluded_f1121.rs`, on the block of ADR 1280 with its three materials.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C1 (a1) nodes and reference of the key's rigid set | equal; 1e-12 | tolerance table, "same discrete problem by two routes" | 5.6e-16 | 1e3 | code verification |
| C2 (a1) a given `reference` | equal | acceptance a1 | equal | exact | code verification |
| B1 (a2) files by key and by hand: static (one material), modal, pre-stressed, rotating, harmonic; transient: the refusals | equal, 6 of 6 | acceptance a2 | equal | exact | code verification |
| B2 (a2) static with `reference`, by key and by hand | equal bytes | acceptance a2 | equal | exact | code verification |
| B3 (a2) two entries, in both orders of names | equal bytes, 2 of 2 | acceptance a2 | equal | exact | code verification |
| B4 (a2) displacements with three materials | equal bits | acceptance a2 | 108 of 108 | exact | code verification |
| S1 (a3) distance to the rigid result at 1e3, 1e6, 1e9 | falls | acceptance a3 | 8.26e-3, 8.26e-6, 7.8e-8 | 100 | solution verification |
| S2 (a3) the same three | 2e-2, 2e-5, 4e-6 | ADR 1280 S2: acceptance a3, Arithmetic 1 and 2 | as S1 | 2.4; 2.4; 51 | solution verification |
| S3 (a3) order | [0.9, 1.5] | tolerance table, "observed order of accuracy" | 1.000 | 1.1 | solution verification |
| S4 (a3) excess compliance at 1, 1e3, 1e6 | > 0 | ADR 1280, Arithmetic 1 | 8.3, 8.6e-3, 8.6e-6 | exact | solution verification |
| S5 (a3) the bar at 1, 1e3, 1e6, 1e9 against its closed form; the distance to rigid | 1e-6 each; falls | tolerance table, "agreement with a closed form"; acceptance a3 | at most 2.5e-7 | 4 | code verification |
| S6 (a3) the rigid bar against its closed form | 1e-9 | tolerance table, "agreement with a closed form" | 2.9e-16 | 1e6 | code verification |
| M1 (a3, a4) first eigenvalue at 1e2 and 1e4 from below; order | > 0; [0.9, 1.5] | ADR 1280, Arithmetic 1; tolerance table, "observed order of accuracy" | 0.993 | 1.1 | solution verification |
| K1, K2 (a4) the bar's eigenvalue at rest and at 100 rad/s | 1e-6 each | tolerance table, "agreement with a closed form" | 4.4e-16 | 1e9 | code verification |
| K3 (a4) the rigid box, five eigenvalues at rest and five spinning | 1e-6 each | as K1 | 7.2e-15 | 1e8 | code verification |
| K4 (a4) diagnosis: the elastic box spinning | 1e-3 each | as K1 | 2.5e-5 | 40 | code verification |
| R1 (a1) the refusals | 7 of 7 | ADR 1280 D4 | 7 | exact | code verification |
| V1 (a1) `validate` on a good and on an unknown element set | as stated | ADR 1280 D4 | as stated | exact | code verification |
| N1 (a4) negative control of K1, half the density | >= 1.9 | the row it controls | 1.997 | 1.05 | code verification (negative control) |
| N2 (a2) negative control of B1, one node fewer | bytes differ | the row it controls | differ | exact | code verification (negative control) |
| P1 (D7) `element_set = "tip"`: `tip` is `rigid`, every other region `deformable`, the same in `validate_case` and `inspect_mesh`; no VC260, no VS110. Without the entry (negative control) all `deformable` | as stated | the lead's order; acceptance of F-1117 (roles) | as stated | exact | code verification |
| P2 (D7, D8) `tip` also in `mesh.excluded_sets`: one VC260, on `tip`, with roles `rigid` and `excluded`, the paths `rigid_sets.r.element_set` and `mesh.excluded_sets` and the line of the first; `role_error` with the paths in `inspect_mesh`; one VS110 at `rigid_sets.r.element_set` with its line; `ok` false | as stated | the lead's order; acceptance of F-1117 ("rigid and excluded" an error with both paths); D8 | as stated | exact | code verification |
| E1 (D8) a run of the block with `region` rigid and excluded, gravity | refused: one diagnostic at `rigid_sets.r.element_set`, its line, the message with `region` and `mesh.excluded_sets`; 0 files | the lead's order; ADR 1279 D4 | as stated | exact | code verification |
| E2 (D8) `region` rigid, `outer` excluded: the rigid set has the 18 nodes of `inner` and the reference (5/16, 1/2, 1/2); the modal files against the same case with `element_set = "inner"` | equal; 1e-12; equal bytes | ADR 1279 D2; as C1 | equal; 1e-16; equal | 1e4 | code verification |
| D1 (a6) the ten digest tests of ADR 1280 D1, unedited | pass | acceptance a6; rule 3 | pass | exact | unchanged default output |
| D2 (a5) `solid_node_set_selectors_f1028`, `solid_rigid_modes_f1080`, unedited | pass | acceptance a5; rule 3 | pass | exact | unchanged default output |
| X1 the tests of ADR 1280 X1; and, for the merge and the new part, rcfd-api `solid_case_excluded_sets_f1120`, `solid_case_random_f565`, `solid_case_fatigue_fields_f533`, `solid_case_inertia_f842`, `solid_case_prisms_f1160`; rcfd-mcp `excluded_role_f1120`, `list_features_f1114`, `list_features_f1026`; rcfd-cli `solid_random_f565`; all unedited | pass | rule 7 | pass | exact | unchanged default output |

H1 of ADR 1280 is not repeated: it is a record of the held entry, and nothing of that entry is built here. No row is a
validation: the acceptance claims no agreement with a measured case.

**Mutations**, each on a `git archive` copy, made and run once: MU1 to MU6 by the checks ADR 1280 names, and

| Id | Change | Must be caught by |
| --- | --- | --- |
| MU7 | the new row of `BESIDE_SCHEMA` removed | P1 and P2 (committed as `rigid_role_f1121.mutation.patch`) |
| MU8 | the key left out of the references of ADR 1279 D4 | E1 |

**The run.** Release, `CARGO_BUILD_JOBS=2`. Clippy on the new tests first; no test is run before the registered run. One build
(`rcfd-cli`, `rcfd-runner` and `rcfd-mcp` first), then each test once, light programs side by side; the mutations;
`rustfmt --check` on the tracked `.rs` files of `rcfd-api` and `rcfd-mcp`; clippy of both, `--all-targets -- -D warnings`;
`git apply --check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py --check`.
`docs_site` runs with the results addendum in the tree. Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** for F-1121 if every row is met in its one registered run, with no amendment of this ADR, and each mutation is caught by
what it names. **Partial** otherwise, naming the row. The held registry entry and schema row are no clause of the acceptance and do
not lower the decision.

## What is not covered

What ADR 1280 does not cover, but for the role; the role of a set inside a rigid region under another name (D7); the information VC210 ("named by
no feature"), which reads the registry and so can still name the region.

## Addendum 1: results (2026-12-22)

Run once on 086dced33, Windows, release. The commits: 0e8e47112 (the merge), ca0ac24d3 (this registration alone), 086dced33 (code, tests,
page, patch), then this addendum with the proposal file. No amendment was made.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | equal; 1e-12 | 27 nodes; 5.6e-16 | yes |
| C2 | equal | the given point | yes |
| B1 | equal, 6 of 6 | static, modal, pre-stressed, rotating, harmonic: equal bytes; transient: equal refusals | yes |
| B2 | equal bytes | equal | yes |
| B3 | equal bytes, 2 of 2 | 2 of 2 | yes |
| B4 | equal bits | 108 of 108 | yes |
| S1 | falls | 8.264163e-3 > 8.264841e-6 > 7.824e-8 | yes |
| S2 | 2e-2, 2e-5, 4e-6 | the same three | yes |
| S3 | [0.9, 1.5] | 0.999988 | yes |
| S4 | > 0 | 8.263, 8.597e-3, 8.598e-6 | yes |
| S5 | 1e-6 each; falls | 1.1e-15, 2.0e-13, 9.1e-11, 2.5e-7; 4.000e-3 > 4.000e-6 > 2.5e-7 | yes |
| S6 | 1e-9 | 2.9e-16 | yes |
| M1 | > 0; [0.9, 1.5] | 3.624e-2, 3.743e-4; 0.9930 | yes |
| K1, K2 | 1e-6 each | 3.3e-16, 4.4e-16 | yes |
| K3 | 1e-6 each | at most 7.2e-15 | yes |
| K4 | 1e-3 each | at most 2.5e-5 | yes |
| R1 | 7 of 7 | 7 | yes |
| V1 | as stated | as stated | yes |
| N1 | >= 1.9 | 1.996675 | yes |
| N2 | bytes differ | differ | yes |
| P1 | as stated | `tip` `rigid`, the nine others `deformable`, both replies equal; without the entry all ten `deformable` | yes |
| P2 | as stated | one VC260 and one VS110, both at `rigid_sets.r.element_set` and its line; `role_error` with both paths; `ok` false | yes |
| E1 | refused; 0 files | one diagnostic: "nothing of the element set 'region' is left in the model: mesh.excluded_sets takes all of it out"; 0 files | yes |
| E2 | equal; 1e-12; equal bytes | 18 nodes; 1.0e-15; equal | yes |
| D1 | pass | 10 files pass; `baseline_hashes` 3 (1 ignored) | yes |
| D2 | pass | 9 (2 ignored) and 12 | yes |
| X1 | pass | all pass: `rcfd-api --lib` 166 (5 ignored), `solid_case_excluded_sets_f1120` 11 (6 ignored), `solid_case_random_f565` 8 (1 ignored), `region_roles_f1117` 7 (1 ignored), `excluded_role_f1120` 2, `list_features_f1114` 5, `list_features_f1026` 5 (4 ignored), `docs_site` 2, and the rest of the list | yes |

**Mutations** on a `git archive` copy of 086dced33, each run once, each compiled, 8 of 8 caught as registered: MU1 by C1 (and B1, B3,
B4), MU2 by C1 and B1 (and more), MU3 by C1, MU4 by C2 and B2, MU5 by R1, MU6 by C1, B1 and K1 (and more), MU7 by P1 and P2, MU8 by E1.

**Rule 7.** `rustfmt --check` on 394 and 84 target files: exit 0. Clippy of `rcfd-api` and `rcfd-mcp`, `--all-targets -- -D warnings`:
exit 0 on the committed code; its first run, before any test was run, stopped on two needless borrows in the new test file, which were
corrected before the commit. `git apply --check`: 379 of 379 patches. `scripts/roadmap_proposals.py check` passes. `scripts/process_report.py
--check`: one failure, `docs/adr/index.md` is not current (rule 9, the lead's file).

**Deviations**: none. **Not run**: the ignored records of the files above, and H1 of ADR 1280. No existing test, golden or hash table was
edited. The hosted gate is started after this addendum is committed; its result is the lead's to read.

**Still held**, with the maintainer: the schema row and the registry entry of the key (open question 1 of ADR 1280). `BESIDE_SCHEMA` is
option (b) of that question and can move to the registry later.

**Decision by the registered rule: done.** Every row is met in its one run without an amendment, and each mutation is caught. The
amendments of ADR 1280 and the first runs they answer stay on record.

Size (actual): done; 0; 0; 1; about 250000

## For the lead: roadmap entries

> Status: done.

> ADR 1284, 2026-12-22, done: the checks of ADR 1280 run again on the merged code with their corrected set-ups and unchanged limits, in one run without an amendment, and all met: rigid_sets.<name>.element_set makes an element set of the solid case rigid about its centre of mass or a given reference; static, modal, pre-stressed, rotating and harmonic files equal those of the hand-written table byte for byte; the region at 1e3, 1e6 and 1e9 times its modulus is 8.3e-3, 8.3e-6 and 7.8e-8 from the rigid result; its mass and inertia give the closed-form eigenvalues at rest and spinning within 1e-14; validate_case and inspect_mesh give the set the role rigid, and rigid with excluded is VC260 and refused at the key in a run; default digests and pinned schemas unchanged; 8 of 8 mutations caught. Earlier record, which stays: ADR 1280 was partial, since its test set-ups needed three amendments. Held: the schema row and the registry entry, which existing tests pin.

Follow-ups: the three of ADR 1280 stand, in `docs/roadmap/proposals/1280-F-1121.json`; none is added.
