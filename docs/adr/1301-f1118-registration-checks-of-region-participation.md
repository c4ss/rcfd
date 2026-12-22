# ADR 1301: F-1118 and F-1250 registration: validate_case checks of region participation, and rotor_walls on four sliding cases

Status: **REGISTERED 2026-12-22, written before any code of F-1118 or F-1250 and before any run of their checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1118-participation-checks.md` ([the brief](briefs/f1118-participation-checks.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1118-participation-checks`, base
dc8c198d6, scratch folder `E:/projects/cfd/w49i-work/f1118-participation-checks-scratch`.

Size (agent): done; 0; 0; 0; 60000

## The acceptances (`docs/roadmap.json`)

F-1118, by clause. `validate_case` reports with stable codes: (a1) a coupling, interface or periodic pair one of whose regions is
excluded in the physics that uses it; (a2) or whose only connection to the solved domain passes through an excluded region; (a3) a
rigid region that a solved motion drives with no inertia it can take (no density, or excluded elements); (a4) a rigid region with no
deformable neighbour and no constraint; (a5) a boundaries entry or load on a patch or set of an excluded region; (a6) a load-only
region with no deformable neighbour; (a7) on at least two seeded cases per code at the expected path, and not on a correct
counterpart; (a8) the diagnostics of ADR 0941 (MO, CP, MG, SD, TS) are not duplicated; (a9) defaults keep their bits.

F-1250: (b1) no VC200 at `mesh.sliding.rotor_walls` for `rotating` and `rest` on the annulus, sector, planar and named-pair cases of
ADR 1262 and ADR 1114; (b2) VC200 still for an unknown patch name at a boundary key; (b3) the other diagnostics of these cases keep
their bytes. Its cause was corrected by F-1111 ([ADR 1266](1266-f1111-registration-registry-mesh-motion-interfaces-and-coupling.md), D3).

## What was read

`crates/rcfd-api/src`: `validate_case.rs`, `validate_case/participation.rs`, `validate_case/setup_graph.rs`, `validate_case_sd.rs`,
`mesh_exclude.rs`, `solid_case/excluded_sets.rs`, `load_only.rs`, `rigid_region.rs`, `inertia_from.rs`, `motions.rs` (`system`),
`analysis_setup.rs`; `crates/rcfd-mesh/src/subset.rs`; `crates/rcfd-fem/src/mass.rs`; `crates/rcfd-mcp/src/project.rs` (the tool);
[ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md) (codes),
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (A6), ADRs 1276, 1279, 1281, 1285. No external source.

## What the present code says (a probe on a scratch copy of the base, no new code)

| Set-up | Today | Decision |
|---|---|---|
| both patches of a periodic pair in an excluded flow zone | VC200, "the mesh has no patch", with a nearest name | less: VC261 |
| `mixing_plane` patch in an excluded zone | VC120, VC200, the same text | less: VC261 |
| interface, rotor zone excluded | VC220 "'rotor' is a patch of the mesh, not a cell zone" | misleading: VC261 |
| interface, stator side excluded | nothing | VC261 |
| `solids.<n>` on an excluded zone | VC220, misleading | VC261 |
| one patch of a periodic pair excluded | VC110 at `mesh.exclude.zones`, names both patches | enough |
| flow zone whose exclusion cuts the mesh in two | VC110 at `mesh.exclude.zones`, "splits the mesh into 2 pieces" | enough |
| `cyclic.low`/`.high`, load or constraint on an excluded solid set | VS110 at that key, names the set and `mesh.excluded_sets` | enough |
| cyclic pair on a piece that an exclusion cuts off | nothing (SD001 does not look at cyclic cases) | VC262 |
| rigid region without neighbour or constraint, by element set or node set, static or modal | nothing (SD001 leaves cases with rigid sets out) | VC263 |
| `inertia_from.set` with no density | VC120 at `motions.<n>.inertia_from.set`, names the material | enough |
| `inertia_from.set` excluded | VC120 "does not exist" | less: VC264 |
| `inertia_from.set` partly excluded | nothing; the inertia is that of the rest | VC264 |
| `boundaries.<patch>` in an excluded zone | VC120, VC200 "has no patch" | less: VC265 |
| `sources.<n>.cell_zone` excluded | VC120, VC220, misleading | VC265 |
| load-only region without neighbour | VS110 at `load_only.<n>.element_set`, says why | enough |

The brief says that a flow motion has no `inertia_from` key yet. The base has it (`motions.rs`), so a3 is checked in full.

## Design

**D1. Codes.** All are errors but the second form of VC264. They stand beside the older diagnostic, as MG007 beside VC110; no
existing diagnostic changes. Each has `code`, `severity`, `check` = `participation`, `path`, `line`, `region`, `message`, `suggestion`.

| Code | Reported at | When |
|---|---|---|
| VC261 | `mesh.periodic_pairs.<n>.a`, `.b`; `mixing_plane.upstream_patch`, `.downstream_patch`; `mesh.interfaces.<n>.rotor_zone` (else `.rotor_patch`), `.stator_patch`; `solids.<n>.cell_zone`; in a set-up file `coupling.pairs.<n>.flow_patch`, `.solid_set` | every cell or element behind the named region is excluded |
| VC262 | `cyclic.low`; in a set-up file `coupling.pairs.<n>.solid_set` | D3 |
| VC263 | `rigid_sets.<n>.element_set` or `.set` | D4 |
| VC264 | `motions.<n>.inertia_from.set` of a solved motion | error: every element of the set is excluded or load-only; warning: some are, and the inertia is taken without them |
| VC265 | `boundaries.<patch>`; `sources.<n>.cell_zone` | every cell behind it is excluded |

**D2. Excluded flow regions.** The mesh `validate_case` builds no longer has them. With `mesh.exclude.zones` not empty and the mesh
built, the mesh is built once more without `mesh.exclude` and `mesh.interfaces` (so that joined patches are still there); a patch
is excluded when every cell behind its faces is in a listed zone. A patch that keeps one face is not reported.

**D3. A pair cut off.** On the full solid mesh, two nodes are connected through an element that is neither excluded nor load-only,
through a rigid set, or as partners of the cyclic pair (same radius and height about the axis to 1e-6 of the mesh's size; a false
partner can only suppress a report). A piece is held when it has a node of `constraints`, `linear_constraints`, `supports`,
`superelements` or `reduction.interface`. VC262 is reported when a piece with a node of the pair is not held, and the same
piece with the excluded elements put back is held. So a free model that was free before the exclusion is not reported.

**D4. A rigid region alone.** The nodes R of a rigid set. An element with all nodes in R is rigid; an element with some nodes in R that is
neither excluded nor load-only is a deformable neighbour. Rigid sets that share a node count as one. VC263 when there is neither a
neighbour nor a held node (D3's list, and the cyclic sets). Not reported when `analysis.free_free` is true or
`nonlinear.study` is `transient`, where a free body is a legitimate model.

**D5. A load-only region on a rigid one** is not reported: ADR 1287 supports it, the rigid region carries the mass.

**D6. Set-up file.** The coupling pairs of F-1123 are known only to `analysis_setup::check`, which `validate_case` does not call. The
same two functions serve it, since a flow or solid case alone does not name its partner.

**D7. Files.** VC264 opens the solid case and its mesh file only after `confine` has accepted both.

**D8. Code.** A new module `crates/rcfd-api/src/validate_case/participation_checks.rs`, one function per code, and one call at the end of
`flow` and of `solid`. The role `excluded` of the flow stays out of `ROLE_FEATURES` (held by a unit test, ADR 1281 D9); D2 reads the
key that gives the role. Held for the tool text: the new codes in the description of `validate_case`, its golden and
`docs/mcp-tools.md`.

These choices are taken on the maintainer's standing instruction (take the recommended option).

## The set-ups

Meshes written by the test. **L**: `box_2d` 10 x 6 on 1.0 x 0.6 with `ymin` and `ymax` split at x = 0.3 into `_a` and `_b`; zones `front`
(x < 0.3), `mid` (inner block), `bar` (0.4 to 0.6, full height), `low` (one row of `front`). **R**: two annuli as F-1031's file, zones `rotor`,
`stator`. **B**: a bar of hexahedra, sets `bar`, `gap`, `tip`, `main` (all three), and a separate block `loose`. **S**: a 30 degree sector, sets `hub`, `web`,
`rim`, surface sets `low`, `high`, `rim_low`, `rim_high`, `bore`.

## Checks

Tests in `crates/rcfd-api/tests/`: `participation_checks_f1118.rs` and `rotor_walls_f1250.rs`. "Alone" means that no other of VC261 to
VC265 is in the reply. All rows are code verification or unchanged default output; no row is a validation.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a1, a7 | VC261 at the expected paths, alone: pair `front` (.a and .b), mixing plane, interface with `rotor` and with `stator` excluded, `solids`; silent on five counterparts (the same entries with `mid` excluded or nothing) | 5 of 5; 0 of 5 | acceptance (two per code) | met | exact | code verification |
| P2 | a1, a2 | set-up file: VC261 at `.solid_set` and `.flow_patch`, VC262 at `.solid_set`; silent on the clean set-up | 3 of 3; 0 | acceptance | met | exact | code verification |
| P3 | a2, a7 | VC262 at `cyclic.low`, alone: `web` excluded with the pair on the rim, and on the whole side; silent: nothing excluded, `rim` excluded with the pair on the side, `web` excluded and the rim held too, `web` excluded and never held | 2 of 2; 0 of 4 | acceptance; D3 | met | exact | code verification |
| P4 | a4, a7 | VC263, alone: `loose` rigid (static; modal), `loose` rigid by node set, `tip` rigid with `gap` excluded, `tip` rigid with `gap` load-only; silent: `loose` held by a constraint, by springs, `tip` rigid on the bar, free-free modal | 5 of 5; 0 of 4 | acceptance; D4 | met | exact | code verification |
| P5 | a3, a7 | VC264, alone: set excluded (error), set load-only (error), set partly excluded (warning); silent: another set excluded, nothing excluded | 3 of 3; 0 of 2 | acceptance; D1 | met | exact | code verification |
| P6 | a5, a7 | VC265, alone: `boundaries` on three patches of `front`, `sources` on `front`; silent: `mid` excluded, `low` excluded (patches lose a part) | 2 of 2 (3 and 1 paths); 0 of 2 | acceptance; D2 | met | exact | code verification |
| P7 | a1 to a6 | the existing diagnostic at its path, two seeds each: VC110 one-sided pair; VC110 split; VS110 `cyclic`; VS110 `loads`; VC120 no density; VS110 `load_only`; silent on the counterparts of P1 to P6 | 12 of 12 | acceptance | met | exact | code verification |
| P8 | D1 | every new diagnostic of P1 and P3 to P6: `line` is the line of its key, `region` the named region, message names the excluding key where one excludes | all | D1 | met | exact | code verification |
| P9 | D7 | a `confine` that refuses the solid case, and one that refuses its mesh: no VC264; files of the folder unchanged by all calls | 0; equal | D7; ADR 1007 D2 | met | exact | code verification |
| P10 | a8 | in the seeds of P1 and P3 to P6 no diagnostic of the families MO, CP, SD or TS at the path of a new code | 0 | acceptance | 0 | exact | code verification |
| E1 | a7, a9 | the whole report (diagnostics, spec, graph) of the shipped `example-projects` cases, the evaluation set of F-1079 (c01, s00, e_sector, e_cad) and 16 generator cases: digests recorded on the base; VC261 to VC265 in them | equal; 0 | acceptance; rule 3 | equal | exact | unchanged default output |
| W1 | b1 | F-1250: NA, SE, PL, NF of ADR 1114 and NF turned by 30 degrees (ADR 1262), each `rotating` and `rest`: VC200 at `mesh.sliding.rotor_walls` | 0 on 10 | F-1250 | 0 | exact | code verification |
| W2 | b2 | F-1250: NA with `boundaries.nope`: VC200 at that key | 1 | F-1250 | 1 | exact | code verification |
| W3 | b3 | F-1250: the diagnostics of the 10 cases against those of the base with the wrong attachment put back in `rules/feature_registry.json`, less its VC200 | equal bytes, and that VC200 in 10 of 10 there | F-1250 | equal | exact | unchanged default output |
| B1 | a9 | unedited: `baseline_hashes`, `case_hashes_w48u`, rcfd-api tests of F-1079, F-1080, F-1111, F-1119 to F-1123, F-1247, F-1248, rcfd-mcp tests of F-1032, F-1033, F-1076, F-1116, F-1117, F-1120 to F-1122, lib tests of rcfd-api | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | `fmt_check.py`, clippy `-D warnings` of rcfd-api, `docs_site`, `roadmap_proposals.py check`, every tracked `*.mutation.patch` applies, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | the rules | met | exact | code verification |

**Mutations**, each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own, run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the call in `flow` is left out | P1 (committed as `participation_checks_f1118.mutation.patch`) |
| MU2 | a patch is excluded when any of its cells is | P6 |
| MU3 | VC262 without the comparison with the full mesh | P3 |
| MU4 | held nodes are ignored in VC263 | P4 |
| MU5 | load-only elements count as neighbours | P4 |
| MU6 | a partly excluded inertia set is not reported | P5 |
| MU7 | `confine` is not asked for the mesh of the solid case | P9 |
| MU8 | the wrong attachment `mesh.sliding.rotor_walls` is put back | W1 (committed as `rotor_walls_f1250.mutation.patch`) |

### The registered run

Release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under the scratch folder. The records of E1 and W3 come first, from copies of the
base. Then each test once, B1, Q1, the mutations, and one hosted gate read by the lead.

## Decision rule

Per item. **Done** if every row of the item (F-1250: W1 to W3, MU8; F-1118: the others) holds in the one run and its mutations are caught;
the clauses that rest on an existing diagnostic count by P7, as the brief directs. **Partial** if a row is missed, a mutation survives or
the run finds a defect of this code that is not followed by a clean run of everything. **Todo** if the run cannot be made.

## What is not covered

A region excluded only in part (but VC264); pairs of generator meshes, which have no case entry; other keys that name a patch of an
excluded zone (`force_patches`, monitors), which keep VC200; a rigid region held only along some directions (that is SD001's
question, which leaves rigid sets out); a flow mesh cut in two where each half is well posed, which the build refuses.

## Open questions for the maintainer

1. The new codes in the description of the tool `validate_case`: that changes a golden entry. (a) One sentence, together with MG004 and
   MG007, which are held for the same reason; (b) leave it to the docs. Recommended: (a).

## Amendment 1, 2026-12-22: a broken link, and the whole run again

The registered run on 317b232a3 met every row but Q1: `docs_site` failed on one link of this record, whose target for ADR 0942 was a file
name that does not exist. That miss stands. The link target above is corrected; it is the only change to the text above this
line, and no design, check, limit or code changes. The mutations had not been started. The whole run is made again on the corrected commit, then the mutations.

## Addendum 1: results, 2026-12-22

The whole run on d07fe3cf6 (after amendment 1); the first run on 317b232a3 gave the same values and missed Q1 by the link.

| Id | Value | Limit | Verdict |
|---|---|---|---|
| P1 | 5 of 5 seeds; 0 of 5 counterparts | 5; 0 | met |
| P2 | 3 of 3; clean set-up 0 | 3; 0 | met |
| P3 | 2 of 2; 0 of 4 | 2; 0 | met |
| P4 | 5 of 5; 0 of 4 | 5; 0 | met |
| P5 | 3 of 3; 0 of 2 | 3; 0 | met |
| P6 | 2 of 2 (3 and 1 paths); 0 of 2 | 2; 0 | met |
| P7 | 12 of 12; none on the counterparts | 12 | met |
| P8, P10 | line, region and message of all 20 diagnostics; 0 codes of ADR 0941 at their paths | all; 0 | met |
| P9 | 0 VC264 with the solid case or its mesh refused; 9 files unchanged | 0; equal | met |
| E1 | digests of 13 examples, 4 evaluation cases and 16 generator cases equal to the base; 0 new codes | equal; 0 | met |
| W1 | 0 on 10 | 0 | met |
| W2 | 1 | 1 | met |
| W3 | 10 of 10 equal; the VC200 in 10 of 10 on the base with the attachment put back | equal | met |
| B1 | rcfd-api lib 167 passed, 20 files; rcfd-mcp 10 files; `baseline_hashes` 3 passed, 1 ignored; all unedited | pass | met |
| Q1 | formatting, clippy, `docs_site`, proposals, every tracked mutation patch applies; the process report fails on `docs/adr/index.md` only | as stated | met (missed in the first run) |

Before the code ran, the test file ran on the base copy: every seed of P1 to P6 gave none of the new codes and every counterpart was
free of errors. In doing so three case texts of P1 were corrected (a prescribed flow for the solid zones, an outlet for the mixing plane),
because their counterparts had errors of their own; and the test then also demands no error of any kind on a counterpart.

Mutations: MU0 (none) passes; MU1 to MU8 fail the test each names. MU1 fails P1, P5, P6, P8 and P9; MU2 P1, P6 and P8; MU3 P3 and P8; MU4 P4 and P8;
MU5 P4 and P8; MU6 P5 and P8; MU7 P9; MU8 W1.

**Found on the way.** (1) `inertia_from.solid_case` of a flow case is read without the project's sandbox (`motions.rs`, `inertia_from.rs`
never ask `Case::sandbox`), so `validate_case` and a run open a file outside the project. VC264 confines its own reading (P9); the older reading
is unchanged, a follow-up is proposed. (2) The brief's fact that no flow key `inertia_from` exists is out of date; `docs/solid-case-file.md`
said the same and is corrected.

**Not run**: the integration suites as a whole, which are left to the hosted gate; its result is read by the lead.

Size (agent), actual: done; 0; 0; 1; 400000 (the bytes read are an estimate, not a count).

**Decision by the registered rule**: F-1118 **done**, F-1250 **done**. For F-1118 two points are the lead's to weigh: clauses a6, the no-density half of
a3 and part of a1, a2 and a5 rest on existing codes, as the brief directs; and coupling pairs are checked in the set-up file's own check (D6), which the tool
`validate_case` does not call.

## For the lead: roadmap entries

F-1118:

> Status: done
> Note: ADR 1301, 2026-12-22, done: validate_case reports VC261 (a periodic, interface, mixing-plane or conjugate-heat entry with an excluded side), VC262 (a cyclic pair on a part that an exclusion cuts off from what holds the model), VC263 (a rigid region with no deformable neighbour that nothing holds), VC264 (a solved motion's inertia from excluded or load-only elements) and VC265 (a boundaries entry or source on an excluded zone), each on two or more seeded cases at its key, 17 of 17, and on none of 17 counterparts; analysis_setup::check reports VC261 and VC262 for the coupling pairs of a set-up file. The faults the builds already refuse in full keep VC110, VC120 or VS110, 12 of 12 seeds. Reports of 13 example cases, the evaluation set and 16 generator cases keep their bytes. 7 of 7 mutations caught. Held: the codes in the validate_case tool description, its golden and docs/mcp-tools.md.

F-1250:

> Status: done
> Note: ADR 1301, 2026-12-22, done: no VC200 at mesh.sliding.rotor_walls for rotating and rest on the annulus, sector, planar and named-pair cases of ADR 1114 and on the named pair turned as in ADR 1262 (0 on 10 cases; 10 of 10 with the old attachment put back), their other diagnostics keep their bytes, and boundaries.nope still gives VC200. The cause was corrected by F-1111 (ADR 1266 D3); this adds the test. 1 of 1 mutation caught.

Follow-up, deps F-1118, F-1068: The solid case of a motion's inertia_from stays inside the project.

> Every limit not stated here is registered in the ADR before the run. With a sandbox set (Case::sandbox), motions.<name>.inertia_from.solid_case and the mesh and superelement files of that solid case are refused at the key when they lie outside the project, in validate_case and in a run, on at least two seeded cases each; the refusal does not quote the file's content; a case inside the project, and a case without a sandbox, keep their bytes.
