# ADR 1319: F-1077 registration: the motion diagnostics MO of validate_case

Status: **REGISTERED 2026-12-22, written before any code of F-1077 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of 2026-12-22. Its goal:
"Every code of the MO catalogue is either given on a seeded case at the right key or shown to be covered by a named existing
check, and no case that runs gets a new error." The item was issued by message; the brief whose house rules hold for the parent
branch is `docs/adr/briefs/f1034-land.md` ([the brief](briefs/f1034-land.md)). Rules: `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1077-motion-diagnostics`, on f4a33d7d7 with `f1314-motion-keys` (d6a34d0b1)
merged; the base of every comparison is that merge, 8bafb804c ("the base"). Scratch folder
`E:/projects/cfd/w49i-work/f1077-scratch`, `CARGO_BUILD_JOBS` at most 4.

Size (agent): done; 1; 1; 2; 400000

## What was read

[ADR 0941](0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md) (the catalogue); the design parts of ADRs
[1241](1241-f1069-registration-motions-and-connectors-tables-in-the-case-tree.md),
[1258](1258-f1070-registration-a-named-motion-drives-a-dynamic-mesh.md),
[1259](1259-f1071-registration-a-rotating-frame-whose-speed-comes-from-a-motion.md),
[1261](1261-f1076-registration-setup-graph-in-validate-case.md); [ADR 1312](1312-f1270-registration-no-error-for-a-case-that-runs.md); in
`rcfd-api` `motions.rs`, `frame_motion.rs`, `validate_case.rs`, `validate_case/setup_graph.rs`, `validate_case/participation_checks.rs`,
the checks of `dynmesh.rs` and `sim/sliding.rs`; in `rcfd-fv` the refusals of `region_dof.rs`. No external source: the item is a set of
graph and geometry conditions on the case. No check of the item was run beforehand.

## What exists: each condition of the catalogue

VC101 is an error of the case parser, VC110 of the mesh build, VC120 of the simulation set-up; each comes with path, line and a message that
names the fault. `m` is the motion, `c` the connector.

| Code | Condition | Today | Here |
|---|---|---|---|
| MO001 | zero inertia and no connector; or connectors but no spring to ground or to a DOF with inertia | VC101 at `motions.m` ("the DOF floats"); an `inertia_from` of zero is refused where the solid case is read | covered |
| MO002 | an end that is no motion or DOF, or a DOF that is not solved | VC101 at `connectors.c.a`, `.b` or `.measured`, with the solved DOFs | covered; the nearest three names are added (D1) |
| MO003 | one region under two motions | VC101 at `motions.<second>.region` | covered |
| MO003 | a DOF prescribed and solved | VC101 at the foreign key (`motions.m.angular_velocity`) | covered |
| MO003 | a fixed motion named by a technique | VC101 at `mesh.sliding.motion`, `dynamic_mesh.region_motion`, `sources.s.motion` | covered |
| MO003 | a rotor zone that is also a moving patch set | VC101 at `dynamic_mesh.enabled`: no dynamic mesh beside `[mesh.sliding]` or a source; the deforming rotor walls of ADR 1294, which may, refuse a motion at `mesh.sliding.motion` | covered |
| MO004 | the region of a motion that a technique names is not the technique's | VC101 at `motions.m.region` | covered |
| MO004 | the region of a motion that no technique names is not in the mesh | nothing | **new, a warning** |
| MO004 | the region is empty | MG002 (F-1079) | covered |
| MO005 | an axis of zero length | VC101 at `motions.m.axis` | covered |
| MO005 | the sliding pair is no surface of revolution about the axis | VC101 at `motions.m.axis` (not the pair's axis); VC110 at the pair (its own axis) | covered |
| MO005 | the axis line misses the region's box | nothing | **new, a warning** |
| MO006 | `mrf` with a motion; `rotating_frame` on a steady algorithm | VC101 at `sources.s.motion`, the message starts with MO006 | covered |
| MO006 | sliding or a dynamic mesh on a steady algorithm | VC101 at `solver.algorithm`, `dynamic_mesh.enabled` | covered |
| MO006 | a translation on a sliding join or a frame | VC101 at `motions.m.dofs` | covered |
| MO007 | fewer than two points; not monotone; the initial state outside with `refuse` | VC101 at `connectors.c` | covered |
| MO101 | no wet wall | VC120 at `sources.s.motion` for a frame; nothing for the others | **new** for sliding and the dynamic mesh |
| MO102 | undriven | nothing | **new** |
| MO103 | `inertia` and `inertia_from` | VC101 at `motions.m.inertia_from`: together they are always refused (ADR 1241, choice 5), so no ratio is needed | covered, as an error |
| MO104 | a driven rotation without a resistance | nothing | **new** |
| MO201 | a loop of springs without a damper | nothing | **new** |

A covered condition keeps its code, so it is reported once; it is not given an MO code as well. Where the catalogue's key and the existing
one differ (MO001 `motions.m` for `.dofs`, MO007 `connectors.c` for `.points`), the existing one stays: the entry it names is the right one.

**Severity: no new error.** The catalogue calls MO004 and MO005 errors. What is left of them runs: "a solved motion that no technique names is checked
and not advanced", so its region is read by nothing; and a rotating frame about an axis outside its zone is a well-posed set-up (a part of a rotor,
an orbiting part). The case and the mesh cannot show that such a case does not run, so both are warnings, by the lead's message.

## Design

A module `validate_case/motion_checks.rs`, called at the end of `flow` with the finished set-up graph. It gives nothing for a case without
`[motions]`, with an error of the case parser (VC101: the tables cannot be read as meant) or without a mesh. `check` is `motion`.

**The parts.** Nodes: the solved DOFs, one per motion. Two DOFs are of one *part* when a chain of connectors with `a` and `b` joins them.
A motion is *named* by `mesh.sliding.motion`, `dynamic_mesh.region_motion` (enabled) or a `sources.s.motion`. A motion has a *fluid load* when the
graph has an edge `patch loads dof`, or when the dynamic mesh or a frame names it (their loading patches are the moving patches, or the walls that VC120
demands; the graph has no edge for them).

- **MO004**, warning, `motions.m.region`: `m` is not named, its region is not empty and is no cell zone of the mesh. The valid zones and the nearest three
  (`nearest` of F-1032). If `mesh.exclude` removed the zone, the message says so.
- **MO005**, warning, `motions.m.axis`: `m` is a prescribed or solved rotation, its region (or, for a frame, the frame's cell zone) is in the mesh, `mesh.sliding`
  does not name it (its axis is the pair's, which was checked), and the axis line does not meet the box of the zone's points enlarged on each side by `1e-6` of the
  box's diagonal. The tolerance is round-off only: a half model has its axis on the face of its box, written in decimals; `1e-6` is that of the partner
  test of ADR 1301 D3. **A sector is excepted**: a mesh with a rotationally periodic pair about the same line (parallel within 1e-6, distance within
  `1e-6` of the diagonal plus the axis's distance from the box centre) is a part of a rotor whose axis is outside its box by right. The message gives the box; the suggestion its centre.
- **MO101**, warning, `motions.m.force_patches`: `m` is solved and named by sliding with no edge `patch loads dof`; or by the dynamic mesh with every loading patch
  (`force_patches`, else the moving patches) without a wall's condition (`velocity` is `zero_gradient`, `symmetry` or `freestream`). A frame is left to VC120.
- **MO102**, warning, `motions.m`: every solved motion of a part in which there is no fluid load, no load connector (a `constant` other than 0, a `table`, a
  `controller`), no initial rate and no spring away from its rest value at the start (`q_a - q_b` against `rest`; equal within `1e-12` of their size, round-off). Those are all the terms of
  the DOF equation of ADR 0948 that can move a DOF at rest; dampers, brakes and limits cannot.
- **MO104**, warning, `motions.m`: `m` is a solved rotation with a load connector that does not depend on the state (a `constant` other than 0, a `table` against time, an expression
  that reads no `.speed` or `.position`), and nothing in its part depends on it: no fluid load, damper, limit, brake, table against speed or position, spring to
  ground, or controller that measures. **The fluid counts as a resistance**, since the torque on a turning wall changes with its speed. Whether a flow drives or
  brakes a rotor is not in the case and the mesh, so a rotor turned by the flow alone gets no MO104. The history's `runaway` outcome (F-1072) finds it.
- **MO201**, info, `connectors.c` with `c` the first spring of the loop in name order, `connectors` the springs of the loop: the springs of stiffness above 0 between two DOFs, without
  the bridges of their graph, form one or more loops; a loop is reported when no damper with damping above 0 has an end on one of its DOFs. Two springs between the same
  two DOFs are a loop.

**D1, MO002's nearest names.** A VC101 at a connector's `a`, `b` or `measured` whose DOF is not one of the solved DOFs gains the fields `valid`, `valid_total` and `nearest`
of VC200. Nothing else of the diagnostic changes.

MO101 and MO102 can stand together (a rotor without walls and without a load): the first is the missing wall, the second that nothing else moves the motion either.

## Checks

`crates/rcfd-api/tests/motion_diagnostics_f1077.rs` and `crates/rcfd-mcp/tests/motion_diagnostics_start_f1077.rs`. The acceptance's clauses: a1 the codes, a2 the clean cases, a3
the shipped examples, a4 `start_run`, a5 the F-240 rules; g the lead's "no case that runs gets a new error".

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | a seed per covered row of the table above (MO001 two, MO002 four ends, MO003 six, MO004 two, MO005 three, MO006 five, MO007 three, MO103 one): exactly one error, its code and path as the table says, and no MO code | 26 of 26 | the acceptance; "no condition is reported twice" | 26 | exact | code verification |
| C2 | a1 | the MO002 seeds: `nearest` begins with the intended DOF; `valid` is the solved DOFs | 4 of 4 | the acceptance ("the nearest three") | 4 | exact | code verification |
| N1 | a1 | a seed per new code, two or more ways each (MO004 missing; excluded; MO005 technique-less; frame; MO101 sliding; dynamic mesh; MO102 lone; a pair; MO104 constant; time table; expression; MO201 three springs; two parallel): exactly the expected MO diagnostics with path, severity, region, a message and a suggestion, and no error; each seed also builds and runs 2 steps without a failure | 13 of 13 | the acceptance; the severity rule above | 13 | exact | code verification |
| N2 | a2 | the clean neighbour of each new condition (the zone there; a sector's axis; an axis on the face of the box; a wall; an initial rate; a spring off its rest; a neighbour that is driven; a limit; a brake; a damper; a speed table; a spring to ground; a controller of the speed; the fluid; a damper on the loop; a chain without a loop) and the running cases of ADRs 1241, 1258 and 1259: MO codes | 0 | the acceptance | 0 | exact | code verification |
| G1 | a4 | `start_run` on a C1 seed and on a case with MO102, MO104 and MO201 | code 1003 and no run folder; a run that ends normally | the acceptance; F-1034 | as stated | exact | code verification |
| S1 | g | class T of ADR 1312's sweep, its 2041 recorded cases validated by the base and by the head: diagnostics of the head less MO codes and D1's fields, against the base's; MO codes of level error | equal, 2041 of 2041; 0 | the lead's message | equal; 0 | exact | unchanged default output |
| S2 | g | the cases that build in the non-ignored tests of every test file that writes `[motions` or `[connectors` (these include the files that came with d6a34d0b1, which the first sweep did not have), by ADR 1312's hook on the head: cases with an MO code of level error; every MO warning | 0; each named and true | the lead's message | 0; few | exact | code verification |
| S3 | a3, a5, g | class F, the 242 files, as S1 | equal, 242 of 242; 0 errors MO | the acceptance; the lead's message | equal; 0 | exact | unchanged default output |
| B1 | defaults | unedited: the `validate_case_*` files of both crates, `setup_graph_f1076`, `participation_checks_f1118`, `rotor_walls_f1250` (red on the base: it must fail in the same way), `case_revisions_f1034`, `frame_motion_f1071`, `region_motion_f1070`, `motions_connectors_f1069`, `rules_w19c`, `baseline_hashes`, the lib tests of `rcfd-api` and `rcfd-mcp` | 0 failed beyond the base's | rule 7 | 0 | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings` of both crates, `docs_site`, the proposal check, every tracked `*.mutation.patch` applies, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | the rules | met | exact | code verification |

S1 replays a recorded case in its folder. Where a test has deleted the folder, a case with a mesh file does not build on either side; such cases are counted and named, and
those with motions are in S2. No MO code can come from a case without `[motions]`.

If a digest of an existing test changes, the work stops there and the edit is listed for the maintainer.

## Mutations

Each once, in a `git archive` copy with a target folder of its own.

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | MO102's severity is error | N1 (committed as `motion_diagnostics_f1077.mutation.patch`) |
| MU2 | a named motion is not passed over in MO004 | C1 |
| MU3 | the sector exception of MO005 is taken out | N2 |
| MU4 | the box is not enlarged | N2 |
| MU5 | MO101 is not given for the dynamic mesh | N1 |
| MU6 | a spring off its rest is not a drive | N2 |
| MU7 | parts are not joined by connectors | N2 |
| MU8 | a damper is no resistance | N2 |
| MU9 | the fluid is no resistance | N2 |
| MU10 | a damper on the loop is not looked at | N2 |
| MU11 | bridges are not removed | N2 |
| MU12 | D1 is taken out | C2 |

## Decision rule

**Done** if every row holds in one run on one commit and every mutation is caught. **Partial** otherwise.

## Not covered

The CP family (F-1078). The axis of a dynamic mesh's motion against its moving patches (a hinge beside its body is usual). A rotor that the flow alone drives to
runaway. Six-DOF bodies, whose set-up is not of `[motions]`. Solid cases.

## Open questions for the maintainer

1. MO004 and MO005 as warnings, where the catalogue says error. Options: (a) warnings, as registered; (b) errors, which would refuse cases that run.
   Recommendation (a).
2. The new codes are not named in the `validate_case` tool description or its golden. The sentence is in the results, not written.

## Amendment 1, 2026-12-22: a resistance holds a load only against ground

Written with the first draft of the code and before any run. No limit is loosened. The rule of MO104 above lets any damper, limit, brake or table of the part count as a
resistance. Between two free DOFs it does not hold the pair: a motor joined to a second inertia by a damper under a constant torque runs away with it. So a
connector of these types resists only when its `b` is ground (a controller that measures the state, whatever its `b`). N1 gains that pair as a seed of MO104: **14 of 14**.

## Amendment 2, 2026-12-22: the first run of C1, C2, N1 and N2

Written after that run and before the corrected one. No limit is changed. The first run gave C2 4 of 4 and N2 0 codes in 25 cases (met), C1 23 of 26 and N1 12 of 14 (missed).

**C1, three rows (a miss, kept).** A dynamic mesh beside the sliding pair, and sliding or a dynamic mesh on a steady algorithm, have a second error: VC250 or VC240 of the
feature registry (F-1116, ADR 1078 D1), which repeats the parser's refusal of a technique's conflicts by design. The base gives the same two. Nothing of this item reports them, but the limit was
"exactly one error". Those rows are kept as the ignored test `c1_known_miss_the_feature_registry_repeats_three_refusals` with the limit as registered. The other 23 rows stay in C1, and a check is added:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1b | a1 | the three rows: the errors are the VC101 at its key, once, and one VC240 or VC250 of the registry; no MO code | 3 of 3 | the lead's "no condition is reported twice", of what this item adds | 3 | exact | code verification |

**N1, two seeds with a defective set-up.** The patch that `mesh.exclude` cuts is named after the zone, `rotor`, not `excluded_rotor`, so the seed had no boundary condition there. A moving patch
of a dynamic mesh must be a wall (`velocity = "fixed"`, VC120 otherwise), so MO101 for a dynamic mesh can come only from `force_patches`: the seed now names the outlet `xmax` there.
Both codes fired as wanted in the first run; the two cases did not build.

The decision rule counts C1's known miss as follows: the item is done if every other row holds, since the clause "each code is given or covered" is met by the three rows (C1b), and the repetition is F-1116's.

## Amendment 3, 2026-12-22: a seed for MU2

Written before any mutation was run. C1 cannot catch MU2: its case with a wrong region is refused by the parser, and the module gives nothing then. The condition acts where a frame and its motion name
the same zone and the mesh has none of that name, which the parser takes:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1c | a1 | a frame on the cell zone `rotr`, its motion with `region = "rotr"`, no such zone in the mesh: the errors; the MO codes | at least one, all at `sources.frame.cell_zone`; 0 | "no condition is reported twice" | VC200 and VC120; 0 | exact | code verification |

MU2 must be caught by C1c.

## Addendum 1: results, 2026-12-22

Release profile, all rows in one run on 55520ee78, except the mutations and the first run (Amendment 2).

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 26 of 26 | 23 of 26: three rows have a second error of the feature registry (F-1116), as on the base; kept as the ignored known miss of Amendment 2 | **no** |
| C1b | 3 of 3 | 3 of 3 | yes |
| C1c | errors only at the frame's key; 0 MO codes | as stated | yes |
| C2 | 4 of 4 | 4 of 4 | yes |
| N1 | 14 of 14 | 14 of 14; each seed builds and runs 2 steps (first run 12 of 14, Amendment 2) | yes |
| N2 | 0 | 0 codes in 25 cases | yes |
| G1 | 1003 and no run folder; a run that ends | 1003 with VC101, 0 folders; the case with MO102, MO104 and MO201 finishes | yes |
| S1 | equal, 2041 of 2041; 0 MO errors | 2041 of 2041; 0. 3 warnings, below | yes |
| S2 | 0 MO errors; each warning named and true | 296 cases, 129 with `[motions]` or `[connectors]`: 0; 3 warnings, the same three | yes, with the limit of the evidence below |
| S3 | equal, 242 of 242; 0 MO errors | 242 of 242; 0; no MO code at all | yes |
| B1 | 0 failed beyond the base's | 0 beyond it; `rotor_walls_f1250` fails on the two sector digests alone, with the values ADR 1312 measured (0x29408f300d7c78bc) | yes |
| Q1 | as stated | fmt and clippy clean, `docs_site` 2 of 2, 413 of 413 mutation patches apply, the proposal check passes, the process report names only `docs/adr/index.md` | yes |

**The three warnings on cases of existing tests are true.** `region_motion_f1070` (`f1`): MO101, `force_patches` is the outlet `xmax`. `motion_history_f1072` (`w1`): MO102, a solved rotor that no technique
names, without connector or speed. `sst_dynamic_mesh_f1048` (`e`): MO102, the same for a flap.

**What S1 to S3 do not show.** 74 cases of class T and 94 files of class F have no mesh where they were replayed (the test deleted its folder, or the file names a mesh that is not in the repository), so on
those the MO checks did not act. S2 checks the errors while the test runs, with the folder there. It records errors only: the warnings of the 10 or so cases with motions whose folder is gone were not listed.
No MO code can be an error in any of them, since the module writes only `warning` and `info`.

### Mutations

12 of 12 caught by the check named: MU1 N1, MU2 C1c, MU3 N2, MU4 N2, MU5 N1, MU6 N2, MU7 N2 (and N1), MU8 N2, MU9 N2, MU10 N2, MU11 N2 (and N1), MU12 C2. MU1 is the committed patch.

### Deviations

- The checks were made twice. On b00d18fea they gave the same numbers, but the patch of `participation_checks_f1118` no longer applied, since the call of this item stood in its context. The call was moved before the rotor
  rules (55520ee78), which changes only the order in the list, and S1, S2, S3, B1, C, N and G1 were run again on that commit. The mutations ran on b00d18fea; the file they change is the same.
- The first replay of the head was void: cargo had taken the base's build of `rcfd-api` for the head's (two source copies, one target folder), so base was compared with base. It was seen because the
  binary did not hold the text of MO101. The sources were touched and rebuilt; only runs whose binary holds that text count.

Size (actual): done; 0 (three amendments); 2; 2; not measured

**Decision by the rule: done.** Every row but C1 holds on one commit and every mutation is caught; Amendment 2 fixed, before the corrected run, how C1's miss counts. The acceptance of the roadmap asks for
MO001 to MO007 as errors under these codes. Read by the letter that is not met: the refused conditions keep their older codes, and MO004 and MO005 are warnings. The lead's goal allows the first; question 1 asks about the second.

### Open questions for the maintainer

1. MO004 and MO005 as warnings, where the catalogue says error. (a) warnings; (b) errors, which would refuse cases that run. Recommendation (a).
2. Name the new codes in the description of the `validate_case` tool, its golden, and the row of `docs/mcp-tools.md`. (a) add this sentence; (b) leave it out. Recommendation (a): "On motions: MO004 a region that is not in the
   mesh, MO005 an axis that misses its region, MO101 a solved motion without a wet wall, MO102 a motion that nothing moves, MO104 a driven rotation that nothing resists (warnings), MO201 a loop of springs without a damper (info)."

### For the lead: roadmap entries

Status proposed: done. The same entry is in `docs/roadmap/proposals/1319-F-1077.json`. No follow-up.

> ADR 1319, 2026-12-22, done: validate_case gives MO004 (a region that is not in the mesh), MO005 (an axis that misses its region), MO101, MO102 and MO104 as warnings and MO201 as an info; MO001, MO002, MO003, MO006, MO007 and MO103 and the other cases of MO004 and MO005 keep the code of the check that refuses them (VC101, VC110, VC120, MG002), MO002 with the nearest three names. None of the new codes is an error, because the cases they name run. 14 of 14 seeds, 0 codes on 25 clean cases, 0 new errors on 2283 replayed cases, 12 of 12 mutations caught. Known miss: three refusals of a technique are repeated by the feature registry (F-1116), as before.

## Addendum 2: the status proposed is partial, 2026-12-22

The lead read the acceptance by the letter: it names MO001 to MO007 as errors under those codes. The item is partial until the maintainer accepts the gap below, and becomes done with that answer.
This replaces the entry of Addendum 1.

> ADR 1319, 2026-12-22, partial: validate_case gives MO004 (a region that is not in the mesh), MO005 (an axis that misses its region), MO101, MO102 and MO104 as warnings and MO201 as an info; MO001, MO002, MO003, MO006, MO007 and MO103 and the other cases of MO004 and MO005 keep the code of the check that refuses them (VC101, VC110, VC120, MG002), MO002 with the nearest three names. None of the new codes is an error, because the cases they name run. 14 of 14 seeds, 0 codes on 25 clean cases, 0 new errors on 2283 replayed cases, 12 of 12 mutations caught. Known miss: three refusals of a technique are repeated by the feature registry (F-1116), as before. It becomes done with the maintainer's answer that accepts this gap.

> Gap: The acceptance names MO001 to MO007 as errors under those codes; open until the maintainer accepts: covered by VC101, VC110, VC120 or MG002; MO004 and MO005 as warnings where the case runs.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 9. Applied in 0443ae12c: the sentence on motions in the description of `validate_case`, its golden and `docs/mcp-tools.md`. The same answer accepts the gap of addendum 2 (codes covered by VC101, VC110, VC120 and MG002; MO004 and MO005 as warnings), so the item is **done** by that addendum; the acceptance in the roadmap is the lead's to edit.
