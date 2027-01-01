# ADR 1758: F-1572 registration: a study varies the numbers of a Gmsh script within limits on the shape

Status: **REGISTERED 2026-12-31, written before any code of F-1572 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. There is no brief file: the lead gave the task as a message. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: a37d384dc (main). Plan: [ADR 1665](1665-f1524-plan-shapes-flow-through-still-parts-and-solid-parts.md), item 3.

Size (agent): done; 1; 0; 0; 250000

## Acceptance, from the roadmap

"Every limit not stated here is registered in the ADR before the run. A study of the design loop names numbers of a Gmsh script of the project as parameters and values of the shape report as constraints; mesh, checks, run and record follow without a script of the user. A duct of elliptical section with fixed area and one number, developed laminar flow: the study ends at a pressure loss within 1 percent of that of the circle. With the height held to at most 0.8 of the diameter of that circle it ends on the limit within 1 percent, with 1.101 times the loss of the circle within 2 percent (closed form (a^2 + b^2)/(2 a b)). A shape that breaks a limit is recorded with the measured value and costs no flow run; one that does not mesh is a failed candidate with Gmsh's message. A stopped study goes on and ends with the same record. A Gmsh script can start programs, so it runs only after the user has allowed it in a setting that no tool call can change. Studies without a script keep their files byte for byte."

## What it depends on

- F-274 and F-1292 are done. A study already varies `recipe:<mesh>.<param>`, builds and checks one mesh file for each candidate, and records it ([ADR 1371](1371-f1292-registration-the-design-loop-varies-a-build-parameter.md)).
- F-1571 is `todo` on the roadmap. Its first half is on main ([ADR 1675](1675-f1571-registration-a-report-of-the-shape-of-a-closed-surface.md)): extent, area, volume, wall thickness, ratio, distance. This item needs only that half. Inner radius and roundness are the second half.
- F-1534 (ADR 1639, pull request 1514, not on main) finds and starts the user's Gmsh, with a private folder, limits of time and size, and an end of the whole process tree. **The code of this item goes on top of it.** A second copy of that part would have to be taken out again.

## What was tried by hand before this registration

Gmsh 4.15.2 on Windows, with small scripts written for this. The probes chose the design; they are not checks.

| Input | What Gmsh did |
| --- | --- |
| `-setnumber a 1.2` with `DefineConstant[ a = 1 ]`, also in the form with a list of options | used 1.2 |
| the same with a plain `a = 1` | **used 1, without a word** |
| `-setnumber` of a name that the script does not have | **nothing, without a word** |
| a line between points that are not there | error lines with the line of the script, **exit status 0**, and a file without a mesh |
| `Include` and `Merge` of another script | ran it |
| `System` and `SystemCall` | ran the command, also when no mesh was asked for |
| the same script and numbers twice, format 4.1 | the same bytes |
| the user's old option file | error lines for options that this version does not know |

## Design

**D1, a script is a file type of the family `surface`.** `build_mesh` with `family = "surface"` takes `file = "geometry/duct.geo"`, as it takes STEP with F-1534. An existing test holds the list of families at 23, and by the rule of ADR 1599 a new kind is a value of an argument, so there is no new family, tool or argument. The description of the tool stays as it is; the page says it.

**D2, the numbers.** For a script the parameters are `file`, `unit` (required, since Gmsh has none) and the numbers of the script by their names. The other parameters of the family belong to rcfd's own mesher and are not taken; a script with a number called `size` gets it. Each number goes to Gmsh as `-setnumber <name> <value>`. A name that no `DefineConstant` of the script defines is refused at `/params/<name>`, with the names that there are, since Gmsh would say nothing. The recipe records the numbers that were given, as floating-point numbers. A study can vary a number that was given when the base mesh was built.

**D3, the mesh is the one that Gmsh makes.** `-3 -format msh41` with one thread, read by the reader of `.msh` files. So layers, sweeps and sizes are those of the script. Physical surfaces become patches, physical volumes zones. A script that gives no volume cells, or a surface without a name, is refused. Then the mesh check of the family.

**D4, who allows a script.** `RCFD_GMSH_SCRIPTS`, a setting of the environment: a list of absolute folders, written like `PATH`. A script runs only if the place where it really lies is inside one of them. Not set: no script runs, and the refusal names the setting. No argument, file of the project or tool call can change it.

- A setting inside the project was not taken: a project from somebody else would bring its own permission.
- What it does not do: whoever can write a file into such a folder can have a program started. The page says so, and that a folder should hold only scripts that the user trusts.

**D5, one file.** rcfd gives Gmsh a copy with a fixed name in a private folder (F-1534), and the recipe holds the hash of the script. A script with `Include`, `Merge` or `ShapeFromFile` outside comments and strings is refused with the line: the other file would not be found there, and the hash would not cover it. This is for repeatable meshes; it is no protection. D4 is.

**D6, faults of Gmsh.** As F-1534 D7: an error line, another exit status than 0, no file or a time limit is a refusal with the end of Gmsh's output. The script has the same name in every private folder, so the message of a candidate is the same each time.

**D7, limits on the shape.** A constraint of a study may have a metric that begins with `shape:`. It is measured on the surface of the candidate's mesh, after the mesh check and before any run, by the report of F-1571, in m, m^2 and m^3:

| Metric | Value |
| --- | --- |
| `shape:size_x`, `size_y`, `size_z` | extent along an axis |
| `shape:area`, `shape:volume` | of the whole surface; the volume is that of the mesh |
| `shape:least_thickness`, `shape:greatest_thickness` | the least straight way through, the largest ball |
| `shape:<region>:<value>` | the same for a named region, without `volume` |
| `shape:distance:<a>:<b>` | the least distance of two regions |

For a flow mesh a thickness is the width of the passage. The mesh is that of the case with its exclusion, reshaping and turning, so a limit also works in a study that varies settings of the case. An unknown name or region is refused when the study is created. A `shape:` metric as an objective is refused: not asked for.

**D8, a shape that breaks a limit** gets no run. Each condition of its record has the status `shape_limit`, the measured values as metrics and a message with value and limit. Its fitness is the violation of the shape limits alone. By the rules that the methods use, a candidate that keeps every limit is better than any that does not, and of two that do not the one with the smaller violation is better. So the search finds its way back, which a failed candidate would not allow. It is never the best record nor on the front. A candidate within the limits has the shape values among its metrics too.

**D9, a changed script is another study.** The signature of the store holds the base mesh's parameters but not the hash of the script. For a base mesh from a script it gets that hash as well. All other signatures keep their bytes.

**D10, verify** runs the script again, under D4, and names a changed script or another version of Gmsh as F-1534 D8 does.

## Checks

The hosted systems have no Gmsh. As in F-1534 the test compiles a small stand-in that notes its arguments. Here it is a program that writes a mesh of format 4.1 of a duct of half axes `a = R s` and `b = R / s`, `s` being the number it is given: hexahedra, R = 1, length 6 R. The flow enters with one velocity at a Reynolds number of 10 on the diameter; by the known estimate of 0.06 Re diameters it is developed after 1.2 R. The loss is the pressure on the axis at 3 R, with the pressure zero at the outlet, where the last stretch acts equally on both shapes.

New files: `crates/rcfd-workspace/tests/gmsh_script_f1572.rs` (B, S, G), `crates/rcfd-mcp/tests/gmsh_study_f1572.rs` (E, L, F, C, N), and the unit tests of the names of D7.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| E1 study over `s` in [0.7, 1.6] from 1.4, `nelder_mead`: the loss at its end against the loss at `s = 1` on the same number of cells | 1 % | acceptance | 0.1 % | 10 | solution verification |
| E2 the same with `shape:size_y <= 1.6` (0.8 of the diameter): the height at the end | at most 1.6, and at least 1.584 | acceptance | 0.2 % | 5 | code verification |
| E3 the loss there against 1.101 times that of the circle | 2 % | acceptance, closed form | 0.7 % | 3 | solution verification |
| L1 candidates above the height: status, value of the height against `2 / s`, message | `shape_limit`; 1e-9 relative; value and limit named | D8 | 1e-15 | 1e6 | code verification |
| L2 runs in the project after E2 | as many as candidates that were not stopped by the limit | acceptance | equal | exact | code verification |
| L3 every value of D7 on a box of 1 x 2 x 3, and each wrong name | 1e-9 relative; refused when the study is created | D7 | 1e-15 | 1e6 | code verification |
| F1 a number for which the stand-in writes Gmsh's error lines and ends with status 0 | failed candidate, message with those lines, no run, the study goes on | acceptance | as stated | exact | code verification |
| C1 the study of E2 stopped after 5 evaluations and called again, against one that was not stopped | the records are equal, but for names of runs and times | acceptance | equal | exact | code verification |
| C2 the script is changed by one blank, then the study is called again | refused as another study | D9 | as stated | exact | code verification |
| S1 the setting absent, empty, relative, or another folder; a link from an allowed folder to a script outside | refused, the setting named, the stand-in never started, the project unchanged | acceptance, D4 | as stated | exact | input refused |
| S2 the setting given as an argument, a number of the script, and in a file of the project | refused as S1, or without effect | acceptance | as stated | exact | input refused |
| B1 the arguments of the start; patches, zone and volume of the mesh; `unit` mm against m | the list of D2 and D3; equal names; 1e-9 relative | D2, D3 | 1e-15 | 1e6 | code verification |
| B2 a number that is assigned plainly, one that is not there, `Include`, `Merge`, no volume cells, a surface without a name | refused at its place | D2, D3, D5 | as stated | exact | input refused |
| B3 `verify`: unchanged, with a changed script, with another version | equal; refused with the file; a note | D10 | as stated | exact | code verification |
| N1 store, ledger and answers of a study over `recipe:` of a generator family and of one over a setting, against files written by the base | equal bytes, but for times | acceptance | equal | exact | unchanged default output |
| N2 every existing test, unedited; among them `inspect_mesh_families_f1158` and the golden tool lists | 0 failed | rule 3 | 0 | exact | unchanged default output |
| G1 E1 to E3 and F1 with a real script, if `RCFD_GMSH` names a Gmsh; skipped otherwise, and it says so | as there | the task | as there | as there | solution verification |

**Planted faults,** a patch each: (1) the violation of a stopped shape is taken as infinite: E2 must fail. (2) the runs are started before the limits are looked at: L2 must fail. (3) the folder of the setting is compared without following links: S1 must fail.

E1 rests on a flat optimum: a loss within 1 % allows `s` to be off by about 7 %. So E1 says that the loss is found, not that the shape is. The `s` at the end is told with it.

## Decision rule

A miss of E, L, F, C, S or N: not merged as it is. B missed: the part is taken out and said. All met with G1 skipped on the hosted systems: **partial** until the script of G1 has run through the built program with a real Gmsh, with its values in an addendum, and the whole test list has run in the pull request; then done.

## Not covered

- Limits on inner radius and roundness (second half of F-1571); shape values as objectives; draft and undercut as limits.
- Scripts of more than one file; STEP or STL files brought in by a script; Gmsh's Python interface.
- Solid cases. The study of the design loop runs flow cases.
- Whether a script gives a good mesh: the mesh check refuses a broken one and no more.
- Noise from one mesh to the next when Gmsh meshes freely. The checks use a mesh of the same layout for every shape.

## For the lead

- The base of the code: on top of `cad-into-surface`, or after it is on main?
- `RCFD_GMSH_SCRIPTS` as the form of the permission is a choice of this record. The maintainer may want another, such as an answer for each script.

## Amendment 1 (2026-12-31, with the first code, before any run)

The limits on the shape (D7, D8) do not need Gmsh, so they are written first, on main. No limit above changes.

- **D9, more in the signature.** The signature of a store leaves the constraints out, since they only weigh results. A limit on the shape decides which candidates have a run. With a wider limit a record without a run would have been taken for a result. So the limits on the shape are part of the signature. A study without one keeps its signature.
- **D7, when regions are looked for.** The names are checked at every reading of the study, the regions and values on the base mesh only when the study is created, since that builds the mesh.
- **D7, the mesh that is measured** is that of each condition. Conditions with the same `mesh` table share one measurement.

New file `crates/rcfd-api/tests/shape_limits_f1572.rs`:

| Check | Limit | Source | Kind |
| --- | --- | --- | --- |
| K1 eleven values of a box of 1 x 2 x 3, of the whole, a region and a pair | 1e-9 relative (takes the values of L3) | D7 | code verification |
| K2 four heights of a cavity, two above the limit: runs; measured height; status, message and violation of the two; the best record | 2; 1e-12; as D8 says; one with a run | acceptance, D8 | code verification |
| K3 `nelder_mead` from outside the limit towards an optimum outside it | ends within 1 % below the limit | acceptance, D8 | code verification |
| K4 wrong names, regions that are not there, a shape value as objective | refused with the metric named | D7 | input refused |
| K5 signature: another limit on the shape; a limit on a report | differs; equal to that without | D9 | code verification |

**Planted faults:** (1) of the registration is caught by K3 and (2) by K2, in this process; both stay to be caught by E2 and L2 as well.

## Amendment 2 (2026-12-31, with the code of the scripts, before any run)

The code stands on `cad-into-surface` (F-1534), which this branch has merged. No limit above changes.

**D4, the folders, are taken as an open question by recommendation** (rule 6): the maintainer has not chosen the form, and it can be changed before a release. What holds with it:

- **A Gmsh script can start any program** (`SystemCall`). To put a folder in the list is as much trust as to run a program from it.
- Without the setting no script ever starts, and the message says how to allow one.
- A folder is resolved to its real place, and so is the script: neither a link nor `..` leads out of a folder. A relative entry, an empty one and one that is no folder allow nothing.
- What a script brings in itself, with `Include`, `Merge` or in any other way, is **not checked** against the list. The refusal of D5 finds the plain words only, so that a mesh can be repeated; a script that wants to reach another file can.
- No tool of the MCP server, no argument and no file of a project sets or widens the list. It is read from the environment of the process and from nowhere else.

**S1, the link.** A project path refuses every link and `..` already, before the list is looked at. So the row "a link from an allowed folder to a script outside" expects that refusal, not the name of the setting. New rows: an entry of the list that is a link to the folder of the script, or names it by way of `..`, allows it; a folder whose name only begins like an allowed one does not. **Planted fault (3)** becomes: the places are compared as they are written. The row of the entry that is a link must fail.

**S2** also looks at the tools of the MCP server: none has an argument with the name of the setting, and a server whose environment lacks it refuses the build.

**C2, what "refused" is.** With a changed script the next `design_run_study` or `design_evaluate` ends before any candidate, says that the script is not the one of the base mesh, and leaves the store as it is. When the base mesh is built again from the new script, the signature is another and the store is refused as that of another study.

**N1, the files of the base.** Metrics differ in their last digits between systems, so a committed store cannot be compared by its bytes on both. Instead: the signature of both studies and the name of a candidate's mesh file, as the base wrote them, stand in the test. The store, the ledger and the answers of both studies are compared once by hand on one machine, base against branch, with the result in an addendum.

**The size and form of a script:** UTF-8 text of at most 16 MiB.

**Files.** The stand-in and the script are in `crates/rcfd-workspace/tests/fixtures/gmsh_script/`. `duct.geo` is a real script of the same duct; the stand-in notes that it is there and does not read it. If `RCFD_GMSH` is set when `gmsh_study_f1572` starts, that Gmsh and this script are used in place of the stand-in: this is G1.

## Results by hand (2026-12-31, Windows, the built program through `rcfd-mcp --project`)

No test has run yet. These numbers were seen before the first run of the tests; no limit was changed after them.

| Check | Limit | With the stand-in | With Gmsh 4.15.2 and `duct.geo` (G1) |
| --- | --- | --- | --- |
| E1 loss at the end against the circle | 1 % | 1.2e-8, at s = 0.99992 | 1.2e-8, at s = 0.99992 |
| E2 height at the end | 1.584 to 1.6 | 1.5988 | 1.5988 |
| E3 loss against 1.101 times the circle | 2 % | -0.20 % | -0.18 % |
| L1, L2 | as registered | 5 of 18 candidates stopped, 13 runs | the same |
| F1 | as registered | not run by hand | failed with "no shape for s = 1.6", 2 runs of 3 candidates |

- The circle's loss was 4.788 (4.789 with Gmsh); fully developed flow would have 4.8.
- N1, base a37d384dc against this branch, same folder: store, study file and mesh files of both studies are equal by their bytes. The ledger is equal but for `recorded_at_ms`, the answers but for the names of the runs.
- With Gmsh a changed script (C2) and a missing setting (S1) were refused as registered; `verify` gave equal bytes.
- **Gmsh ends with status 0 after an error**, and what follows the first error can be long. So the refusal now names the first line with an error, and then the end of the output as before. This also holds for STEP and IGES files.
- The first form of `duct.geo`, with arcs of an ellipse, was refused by Gmsh for some `s` ("arc greater than Pi"). It now has straight edges between points of the ellipse, as the stand-in's mesh has.

## Addendum 1 (2026-12-31): the hosted runs

By name, on Windows and Linux:

| Commit | Runs | What | Result on each system |
| --- | --- | --- | --- |
| 70dd024e5 | 52933244537 (Windows), 52933265178 (Linux) | the limits on the shape, before the scripts | 165 passed, 10 ignored |
| 43d6bf159 | 52940363582 (Windows), 52940378556 (Linux) | the scripts, the study over a script, the limits on the shape, STEP and IGES, surfaces to volumes | 38 passed, 1 ignored |

- Every registered row passed within its limit on both systems with the stand-in: E1 to E3, L1, L2, F1, C1, C2, S1, S2, B1 to B3, N1 and K1 to K5. No limit was changed.
- **G1 is met by hand on Windows only,** in the table above, except for F1 as a test. The hosted systems have no Gmsh, so nothing shows a real Gmsh on Linux.
- The ignored test is the known miss of ADR 1639, a coarse pipe that the volume mesher does not mesh.
- **Not run yet:** the five patches of the three planted faults, and the whole test list (N2). The pull request runs both.

By the decision rule the item is **partial** until they have run.

## Addendum 2 (2026-12-31): the planted faults in the pull request

Run 52982888714 caught three of the five patches: both of `shape_limits_f1572` (K3 and K2) and that of S1. The two of `gmsh_study_f1572` passed with the fault in place. The programs had been built anew with it, so this was no stale program.

- **Fault (2), the runs before the limits.** The patch changed `CaseEvaluator`, which calculates in its own process. A study in a project uses `RunnerEvaluator` in `rcfd-workspace`, which has the same three lines of its own. The patch now changes those. The fault in `CaseEvaluator` stays caught by K2.
  The two evaluators hold the same lines twice. One function for both would be a small later item; it is not part of this one.
- **Fault (1), an infinite violation, cannot be caught by E2.** The registration was wrong there. The violation only orders two candidates that both break the limit. E2 starts inside the limit, at `s = 1.4`, so its search always has a candidate that keeps it, and any other is worse whether its violation is 0.1 or infinite. K3 starts outside, runs the same function of `rcfd-api` with the same patch, and catches it. The second copy of that patch is therefore removed. No test and no limit changes.
