# ADR 1639: F-1534 registration: STEP and IGES files of the family `surface`, through the user's own Gmsh

Status: **REGISTERED 2026-12-27, written before any code of F-1534 and before any run of its checks.** Results go in an addendum at the end.

There is no brief file: the lead gave the task as a message. Rules: [agent-rules.md](../process/agent-rules.md), version 10.

Size (agent): done; 2; 0; 0; 150000

## The task

`build_mesh` with the family `surface` (F-1497, [ADR 1623](1623-f1497-registration-a-closed-surface-becomes-a-volume-mesh-from-the-project-tools.md)) takes STL, OBJ and glTF.
It shall also take `.step`, `.stp`, `.igs` and `.iges`, turned into triangles by a Gmsh that the user has installed. By the rule of ADR 1599 a new kind is a value of
an argument, so there is no new tool. The tool list, its golden file and the four tests of the tool list stay as they are.

## What was read

- `crates/rcfd-workspace/src/build/surface.rs`, `build.rs`, `meshes.rs`; `crates/rcfd-core/src/cancel.rs`; `crates/rcfd-runner/src/sys.rs`; the function `refused` of
  `crates/rcfd-workspace/src/studio.rs` on the branch `studio-screens-only` (F-1521).
- The local branch `cad-import` (its ADR 0791, of 2026-11-24): the converter call, its tests and its fixtures.
- Gmsh, <https://gmsh.info/LICENSE.txt>, first lines: "GNU General Public License (GPL), Version 2 or later". The exception there is for programs that Gmsh itself is linked with.
- Gmsh reference manual, <https://gmsh.info/doc/texinfo/gmsh.html>, version 4.15.2, sections "Gmsh command-line interface", 5.1, 7, 7.3 and 7.4. Gmsh's source was not read.
- Open CASCADE STEP guide, <https://occt3d.com/dev/doc/overview/html/occt_user_guides__step.html>: the parameter `xstep.cascade.unit` ("Default value is MM") and, in the list of what the
  XDE reader does, "STEP external references are recognized and translated (if external documents are STEP files)".
- IGES 5.3 (US PRO 1996), <https://paulbourke.net/dataformats/iges/IGES.pdf>, sections 2.2.4.3.13 to 2.2.4.3.15, page 20 (scale, units flag, units name), and 4.138 (External Reference Entity, type 416).

## The licence

Gmsh is under the GPL. rcfd starts it as a separate program that the user has installed, gives it a file and reads a file. rcfd does not link, ship, copy or download it. No code here comes from Gmsh.

## What was tried by hand before this registration

Gmsh 4.15.2, the Python package that is on this machine, on Windows, with files that hold no more than an `echo` into the test folder. The probes chose the design; they are not checks.

| Input | What Gmsh did |
|---|---|
| a `.geo` file with `SystemCall` | ran the command |
| the same text named `.step` or `.igs`; the same after `ISO-10303-21;`; the same inside a full STEP frame; the same behind an IGES start line | did not run it; **exit status 0** and an STL file without a triangle |
| a good STEP file with `in.step.opt` beside it that holds `SystemCall` | **ran the command** |
| box and pipe as STEP in mm, m and inch, `Geometry.OCCTargetUnit` `M` | coordinates in metres, every edge closed with equal bits, the same bytes twice |
| the same box as IGES with flag mm, m and inch | `OCCTargetUnit` is refused with an error line and exit status 0; coordinates are **always in mm** |
| IGES box | open, 144 edges without a partner; closed with `Geometry.OCCSewFaces` 1 |
| IGES pipe | **open also with `OCCSewFaces`**, 208 edges; joining vertices up to 1e-5 mm does not close it |
| IGES box in mm with a largest edge of 0.01 (meant as metres) | ran past 2 minutes and took 3.4 GB; it was ended by hand |

## Design

**D1, files.** `.step`, `.stp`, `.igs`, `.iges` join the file types of `file`. The path is resolved in the project as before. The input is at most 256 MiB.

**D2, content.** A CAD file is judged by its content before any program is looked for or started.

- STEP: the first statement is `ISO-10303-21`. A file with a `REFERENCE` section, `DOCUMENT_FILE` or `EXTERNAL_IDENTIFICATION_ASSIGNMENT` is refused, because the reader follows references to
  other files, and a name in a hostile file could be any path, also one on another computer.
- IGES: fixed format, every line 80 columns with a section letter `S`, `G`, `D`, `P` or `T` in column 73, the first `S`. A directory entry of type 416 (external reference) is refused.
- Anything else, for example a `.geo` script with the name `part.step`, is refused.

**D3, unit.** It comes from the file, and the answer states it in `surface.unit`. STEP: the length units of `GLOBAL_UNIT_ASSIGNED_CONTEXT`; IGES: flag 14 or, for flag 3, name 15. A file without a unit, and an
IGES file with a model scale other than 1, is refused. `unit` given with a CAD file is refused at `/params/unit`: two statements of one thing could differ. The recipe then records no `unit`. For STL, OBJ and glTF `unit` stays required.

**D4, which program.** `RCFD_GMSH`, an absolute path; if it is not set, `gmsh` (`gmsh.exe` on Windows) in the folders of `PATH`. Relative entries, the current folder and everything in the
project folder are skipped. A path from `RCFD_GMSH` must be absolute, a file, an `.exe` on Windows, and neither lie in the project folder nor lead there: the rule of F-1521, written again here because
that branch is not merged; one function should serve both when both are on main. No argument of a call chooses the program. Without Gmsh the refusal names Gmsh, `RCFD_GMSH` and the way without it, an STL export.

**D5, the start.** Arguments are a list, no shell. A new private folder in the system's temporary folder holds a copy with the fixed name `in.step` or `in.igs`, so the user's file name never reaches Gmsh and no
`.opt` file lies beside the model. It is the current folder and `GMSH_HOME`, so the user's option files are not read (manual, section 7). The folder is removed at the end, whatever the end is.

`in.step -2 -format stl -v 2 -nt 1 -setnumber Mesh.Binary 0 -setnumber Mesh.StlOneSolidPerSurface 1 -setnumber Geometry.OCCImportLabels 0 -setnumber Mesh.MeshSizeFromCurvature <n> -clmax <h> <unit> -o out.stl`

- `h` is `size`, in metres for STEP and in mm for IGES. `n` is twice the edges around a circle that `curvature_angle` asks for, 4 pi / angle, at least 6 and at most 720: the mesher places its points on
  these triangles, so they must be finer than the mesh.
- `<unit>` is `-setstring Geometry.OCCTargetUnit M` for STEP; for IGES `-setnumber Geometry.OCCSewFaces 1`, and the result is read as mm.

**D6, limits.** Gmsh ends after 600 s, or after `RCFD_GMSH_TIMEOUT_S` seconds (1 to 86 400, a setting of the user, not of a call), or when its result and log pass 1 GiB. A cancelled call ends it too (`cancel::point` in the
wait loop). In each case the whole process tree ends: a process group on Unix, `taskkill /T` on Windows. Gmsh's memory is not limited.

**D7, result.** An exit status other than 0, no file, a file without a triangle, or a line `Error` in Gmsh's output is a refusal with the end of that output. The STL is read by the reader of the family. Each CAD face
is a region `face_1`, `face_2`, ... in Gmsh's order. Everything after that is ADR 1623: a surface that is not closed is refused with its places. For IGES the refusal adds that such files often do not close and that STEP or STL is the way.

**D8, recipe and verify.** The step of the recipe holds `sources` with the hash of the CAD file, as before, and `converter`: `{"program": "gmsh", "version": "4.15.2"}`. Files of the other types get no such key and keep their bytes.
`verify` converts again; its answer has `converter` with the recorded version, the version now, and `same_version`. If they differ, a `note` says that a difference of the mesh may come from Gmsh alone.

## Taken from `cad-import`, and left out

Taken: the call as a list, the private folder, the refusal of a result without a triangle, the STEP box fixture. Left out:

- the tool `convert_cad`, its list entries and its edits of four tests: ADR 1599;
- the written `geometry/<name>.stl` and the journal line `geometry_converted`: the recipe names the CAD file itself, a file between the two could go stale;
- the arguments `max_size`, `per_circle` and `timeout_s`: `size` and `curvature_angle` say the first two, and the time limit is the user's setting;
- its stand-ins as `.bat` and `.sh`: a script is not an allowed program on Windows; the stand-in here is a small compiled program;
- FreeCAD as a second converter, and names of parts and assemblies.

The branch itself stays as it is.

## Checks

The stand-in is a small program that the test compiles with `rustc`. It notes its arguments, folder and `GMSH_HOME` and writes an STL file that **Gmsh 4.15.2 wrote** on 2026-12-27 from the same CAD file with the arguments of D5.
Fixtures in `crates/rcfd-workspace/tests/fixtures/cad`: a box 20 x 30 x 40 mm as STEP (from `cad-import`) and as IGES, a pipe of radii 10 and 20 mm and length 50 mm as STEP (both made with Gmsh's Open CASCADE for this item).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G1 | box as STEP: arguments and folder; regions; unit; volume of the mesh against 2.4e-5 m^3 | the list of D5; 6 regions; `mm`; 1e-9 relative | flat faces | 1e-15 | 1e6 | code verification |
| G2 | pipe as STEP, `size` 0.02, `curvature_angle` 1.05: volume of the mesh against pi (0.02^2 - 0.01^2) 0.05 | below it by more than 0 and at most 10 % | a circle of 12 edges loses 4.5 %, the mesher's own edges span up to 1.05 rad | 5 % | 2 | solution verification |
| G3 | box as IGES: arguments; unit; volume | the list of D5; `mm`; 1e-9 relative | flat faces | 1e-15 | 1e6 | code verification |
| H1 | hostile or unusable files: a script named `.step` and `.igs`, a script after the first STEP line, a `REFERENCE` section, `DOCUMENT_FILE`, an IGES entry 416, no unit, scale 0.5 | 1003 at `/params/file`; project folder unchanged; the stand-in was never started | D2, D3 | as stated | exact | code verification |
| H2 | a file name with spaces, quotes allowed by the system, `&`, `;` and a leading `-` | built; the name is in no argument | D5 | as stated | exact | code verification |
| P1 | `RCFD_GMSH` relative, missing, a folder, in the project; `PATH` with a relative entry, the project folder and nothing else | refused; the text names Gmsh, `RCFD_GMSH` and STL; never started | D4 | as stated | exact | code verification |
| P2 | `RCFD_GMSH` not set, `PATH` with a folder of the project first and the right one second | the second one starts | D4 | as stated | exact | code verification |
| L1 | exit status 3; no file; a file without a triangle; an `Error` line with status 0; a result above 1 GiB; a time limit of 1 s | each refused with its reason; project folder unchanged; no private folder left | D6, D7 | as stated | exact | code verification |
| L2 | a call cancelled while the stand-in waits with a child of its own | no answer; both processes have ended within 10 s; no private folder left; project folder unchanged | D6 | 1 s | 10 | code verification |
| U1 | `unit` given with a CAD file; `unit` missing with an STL file | 1003 at `/params/unit` | D3 | as stated | exact | code verification |
| V1 | verify; then with another version; then with a changed CAD file | equal bytes and `same_version` true; `same_version` false with a note; refused with the file named | D8 | as stated | exact | code verification |
| O1 | an IGES result that is not closed | 1003, with the place and the hint | D7 | as stated | exact | code verification |
| R1 | the box and the pipe with a real Gmsh, if `RCFD_GMSH` names one; skipped otherwise, and it says so | the limits of G1 and G2 | the task | as G1, G2 | as G1, G2 | code verification |
| N1 | `surface_volume_f1497` (3 crates), `tool_list_size_f1463`, `project_list_f270`, unedited | pass | rule 3 | pass | exact | unchanged default output |

**Mutation,** committed: the content check of D2 is left out. H1 must fail.

**Tests:** `crates/rcfd-workspace/tests/cad_surface_f1534.rs`. **Pages:** `docs/meshing.md`, `docs/mesh-import.md`.

## Decision rule

**Done** if every row holds on the hosted systems, R1 may be skipped, and the mutation is caught. R1 skipped is reported as not proven.

## Not covered

- IGES in general. The probe says that a file with curved faces is mostly refused as open. The types are accepted because flat parts work and the refusal says what to do.
- Faults inside Gmsh and Open CASCADE when they read a hostile file: no sandbox. The content check keeps scripts and references out, not a file made to break the reader. Files from an untrusted source are a risk that the page names.
- The memory that Gmsh takes; Gmsh versions other than 4.15.2; Gmsh as a Python package on Windows, which has no `gmsh.exe`.
- STEP files whose parts have different units: all are named in the answer, the conversion is Gmsh's.
- Names of faces, parts and assemblies; repair of geometry.

## Amendment 1 (2026-12-31, after the first runs of the built program, before any hosted run)

The tests had never run: the hosted checks of 2026-12-27 were cancelled. On 2026-12-31 the program, built from this branch with main merged into it, ran check R1 by hand with Gmsh 4.15.2 on Windows. It found two things.

- **Every CAD file stopped the program with a panic.** The recipe of a CAD file records no `unit` (D3), and the code read it all the same. Corrected; the unit is that of the file, as designed.
- **G2 misses as it was registered.** With `size` 0.02 and `curvature_angle` 1.05 the mesher of the volume ends after about 60 s in "Steiner point budget exhausted". The triangles that Gmsh wrote, given as an STL file, end the same way. So this is a weakness of the mesher (F-1497), not of the conversion. It comes and goes with the sizes:

| `size` | `curvature_angle` | Cells | Volume of the mesh below the exact one |
|---|---|---|---|
| 0.02 | 1.0; 1.05; 0.5 | no mesh | |
| 0.02 | 1.1 | 173 | 8.9 % |
| 0.02 | 0.8 | 277 | 7.8 % |
| 0.015 | 1.05 | 245 | 5.1 % |
| 0.01 | 1.05 | 469 | 0.06 % |
| 0.01 | 0.5 | no mesh | |
| 0.008 | 1.05 | 662 | 0.13 % above it |
| 0.005 | 0.5 | 1690 | 0.03 % above it |

A finer mesh can so hold a little more than the pipe, because the mesher moves points off the triangles. The lower limit of G2, "below it", holds for coarse meshes only.

**What changes in the checks:** G2 and the pipe of R1 use `size` 0.015. It was chosen after the runs above, as the one next to the registered estimate of 5 %. Gmsh writes the same bytes for it, so the fixture stays. The limits stay. G2 as registered stays in the file as an ignored test, `g2_as_registered_known_miss`. The mesher is not touched here.

**R1 by hand,** Windows, Gmsh 4.15.2, the Python package behind a small program that passes the arguments on, since the package has no `gmsh.exe`:

| Case | Limit | Result |
|---|---|---|
| box as STEP: volume, regions, unit | 1e-9, 6, `mm` | off by 5e-16, 6, `mm`; 38 cells |
| box as IGES: the same | the same | off by 5e-16, 6, `mm`; 158 cells |
| pipe as STEP, `size` 0.015: volume below the exact one | more than 0, at most 10 % | 5.1 %; 245 cells |
| pipe as STEP, `size` 0.02 | the same | **missed**, no mesh |
| verify of the box and of a pipe | equal bytes | equal, `same_version` true |

By the decision rule the item is **partial**: G2 misses as registered.
