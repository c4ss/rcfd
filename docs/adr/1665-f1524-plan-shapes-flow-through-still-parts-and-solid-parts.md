# ADR 1665: F-1524 plan: shapes, flow through still parts, and solid parts

Status: **PROPOSED 2026-12-27, a plan.** Text only: no code changed, nothing was built or run. Read at 81d4a5fcc under [the rules](../process/agent-rules.md), version 10.
Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead.

The maintainer asked on 2026-12-27 to scope what is missing or partial for designing a petrol engine *with* rcfd. Binding rule: rcfd gets general abilities only; the engine is
an example project outside this repository, and shapes come from free geometry files (STL, STEP, Gmsh), not from mesh builders. This record covers three parts of that. It builds on
ADR 1661 (audit, branch `engine-example-plan`) and ADR 1626 (removal of the mesh builders, branch `builder-removal-plan`); neither is on main yet, so they are named without a link.

## In short

- Ten items, F-1570 to F-1579, in two lines that do not depend on each other: shapes and still flow (five), solid parts (five).
- First of the shape line: why steady flow on tetrahedra does not settle. Every shape study rests on it.
- First of the solid line: temperature in the solid case file. It has an expansion coefficient and no load that uses it.
- Much of the solid work exists in the library (contact, ties, cycle counting, thermal strain, temperature tables). No case file reaches it, so a project cannot use it.
- Nothing measures a shape today: no wall thickness, gap, draft angle, inner radius or roundness.

## 1. What exists

"File" = reachable from a case file or a project tool. "Library" = Rust only, so out of reach for a project. Paths are under `crates/`.

| Need | State | Evidence |
|---|---|---|
| Study over numbers | file, but shapes only as parameters of a mesh `build_mesh` made (`recipe:`), or a script of the user between `design_propose` and `design_record` | `rcfd-api/src/study/variant.rs:12`; [design loop](../design-loop.md), "Build parameters" and "Propose and record" |
| Limits in a study | file: any report of the flow case; nothing about the shape | [design loop](../design-loop.md), "Studies" |
| Smooth reshaping | library: a lattice in the x-y plane, z never moves, inside the adjoint on small meshes | `rcfd-api/src/design/adjoint.rs:28`; gap of F-137 |
| Change of a mesh in a case | file: turning about an axis parallel to z only | `rcfd-api/src/mesh_transform.rs:1` |
| Area, volume, closedness of a surface | library | `rcfd-mesh/src/surface.rs:79`, `:84`, `:411` |
| Wall thickness, gap, draft, inner radius, roundness | **missing** | no code found by name in `rcfd-mesh`, `rcfd-post`, `rcfd-api` |
| Settings for poor meshes | file, all off by default: `velocity_correction`, `linear_upwind_limiter`, correctors. One, the implicit non-orthogonal pressure part, library only | `rcfd-api/src/schema.rs:965`, `:1029`, `:1095`; [ADR 0198](0198-f285-registration-default-steady-kernel-on-the-warped-mesh-w.md) |
| Conjugate heat | file; refuses a turbulence model, changing density and property laws | `rcfd-api/src/cht.rs:205-230` |
| Averages over time | file: velocity and pressure only; no temperature, no wall heat, nothing per wall face | `rcfd-api/src/stats.rs:19` |
| Flow forces on a solid | library: conservative map between meshes that do not match, one static solve. File: only the coupled run in time of a `[solid]` table | `rcfd-post/src/solid_coupling.rs:129-160`; `rcfd-api/src/solid_coupled.rs:1` |
| Loads in the solid file | traction, pressure, nodal force, gravity, centrifugal: constant values, **no temperature** | `rcfd-api/src/solid_case.rs:409` |
| Thermal strain; stiffness and expansion over temperature | library (F-380, F-409); the nonlinear static solve refuses a temperature load | `rcfd-fem/src/thermal.rs:145`, `mat_table.rs`; `nonlinear.rs:889` |
| Heat conduction on the solid's own mesh | **missing** in `rcfd-fem`; the flow solver conducts in solid cells | no code found; `cht.rs` |
| Contact, ties | library: frictionless, linear or total Lagrangian, targets also of Tet10 faces | `rcfd-fem/src/contact.rs:1-25`, `:2257`; `tie.rs:755`; [structural solver](../structural-solver.md), "Not there or partial": no case-file table |
| Friction in contact; bolt preload | **missing** | `contact.rs:1`; no code found |
| Several materials | file, where the bodies share nodes; stress is given per material (F-1256) | [solid case file](../solid-case-file.md), "Outputs" |
| Fatigue | file: one static and one harmonic load, mean-stress corrections, one curve; refuses nodes of two materials. Library: cycle counting and damage sums | `rcfd-fem/src/fatigue.rs:723`, `:926`, `:977`; [solid case file](../solid-case-file.md), "Outputs" |
| Mass, centre, inertia of parts | file: `[mass_properties]` | F-1068 |

This corrects one row of ADR 1661: "Stress, heat and modes in the parts: works in `rcfd solid`". Stress and modes do; heat does not.

## 2. The run that did not settle

Read, not repeated: run `r-20261227T144005-85cf` of the project `first-look`. A tilted ellipsoid with a ring, Re 100, laminar, 72 289 tetrahedra from Gmsh, largest face angle 65.3 degrees (mean 20.4), greatest
skewness 1.21, `simplec` with `linear_upwind`, everything else at its default, 400 iterations.

| Iterations | Velocity residual | Drag |
|---|---|---|
| 21 to 40 | 0.030 to 0.043 | 0.453 to 0.476 |
| 101 to 120 | 0.100 to 0.242 | 0.455 to 0.475 |
| 161 to 180 | 0.028 to 0.045 | 0.448 to 0.449 |
| 221 to 240 | 0.108 to 0.417 | 0.447 to 0.471 |
| 341 to 360 | 0.024 to 0.042 | 0.447 to 0.449 |
| 361 to 380 | 0.039 to 0.244 | 0.447 to 0.455 |

It is quiet and then bursts, three times or more. In each burst the pressure residual and the continuity error rise with the velocity residual, and the drag leaves its level of 0.448 by up to 6 percent.

What that says: the residual is not standing on a floor of rounding, and "within about 1 percent" holds only between bursts. What it does not say is the cause. Candidates, none tested:

1. The pressure mode of two iterations of [ADR 0084](0084-wave37a-sheared-mesh-simplec-linearisation.md): `simplec` at `alpha_u` 0.9 and `alpha_p` 1.0 blew up on sheared channels from 55 degrees; faces here reach 65. `velocity_correction = "face_flux"` removes it there.
2. `linear_upwind` without a limiter (the default) on skewed cells.
3. The symmetry sides (F-1331 found a residual that stands still beside such a plane).
4. The flow itself. A sphere's wake is steady at this Reynolds number, but this body is not a sphere. Only a run in time can tell.

F-1570 separates them on a sphere, where the drag has a published value, and not on this body, which has none.

## 3. The items, in order

Full acceptances are in the lead's item list. Each is judged on a case that is not an engine.

**Shapes and still flow**

| Order | Item | Size | Needs | Judged on |
|---|---|---|---|---|
| 1 | F-1570 why steady flow on tetrahedra does not settle, and settings that do | medium | F-013, F-233 | sphere at Re 100: residuals below 1e-6, drag within 5 percent of 1.092 |
| 2 | F-1571 a report of the shape of any closed surface | medium | F-119, F-131, F-1024 | shell off centre, two spheres, cone, bracket, bore with known harmonics: closed forms |
| 3 | F-1572 a study over the numbers of a Gmsh shape, with limits on the shape | medium | F-274, F-1292, F-1571 | elliptical duct: the best is the circle; with a height limit 1.101 times its loss |
| 4 | F-1573 reshaping a named surface of any mesh by a few numbers | medium | F-063, F-137, F-1572 | sphere to ellipsoid; the ellipse of item 3 reached by reshaping |
| 5 | F-1574 turbulent friction and heat on tetrahedra with wall layers | medium | F-043, F-203, F-1570 | round pipe at Re 50 000: friction factor within 5 percent of 0.0209 |

**Solid parts**

| Order | Item | Size | Needs | Judged on |
|---|---|---|---|---|
| 6 | F-1575 temperature in the solid case file, with steady conduction | medium | F-380, F-386, F-409, F-1256 | cylinder of two materials with films and a contact resistance |
| 7 | F-1576 several bodies: ties and contact with gaps | medium | F-426, F-427, F-638, F-1039, F-1575 | ring on a shaft by interference and by temperature |
| 8 | F-1577 bolt preload | small | F-1576 | bolt through two sleeves: load share and parting load |
| 9 | F-1578 flow results as loads, averaged over a period, wall temperature back | large | F-116, F-362, F-385, F-1575 | thick heated pipe against the conjugate solution |
| 10 | F-1579 fatigue from a cycle of load states, at temperature | medium | F-413, F-533, F-534, F-1256, F-1575 | bar with two states; a small cycle inside a large one |

Reasons for the order:

- **1 before 3.** An optimiser that compares unsettled runs compares noise: a burst moved the drag by 6 percent, more than most shape changes are worth.
- **2 before 3.** Without limits on the shape an optimiser finds walls that cannot be made. The report is also useful alone, from the first round of a design.
- **3 before 4.** Numbers of a Gmsh shape change topology and size freely. Reshaping a mesh is cheaper per shape and keeps the mesh's noise out of the comparison, but reaches less far.
- **5 last in its line.** It needs wall layers. Until F-1523 is on main they come from Gmsh.
- **6 first in its line.** Four items need temperatures: the bodies expand against each other, heat from the flow needs a solid that conducts, and strength depends on temperature.
- **7 and 8 before 9.** An assembly under an assumed pressure is already a useful answer; a mapped pressure on one loose part is less so.

## 4. Choices made here

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation):

- **N8 of ADR 1626 becomes two items** (3 and 4), since each is a usable step and two pull requests of its own.
- **Conduction on the solid's mesh, not in the flow solver.** Stress and temperature then share one mesh and one set of bodies, and nothing has to be mapped inside the part.
- **Exchange of film coefficient and gas temperature, not of heat flux alone.** The mean flux stays right when the wall temperature changes by a constant: with `h` and `T_g` over a period, `mean(h (T_g - T_w)) = mean(h) (mean(h T_g)/mean(h) - T_w)`.
- **A Gmsh script runs only after the user allowed it.** ADR 1639 (branch `cad-into-surface`) saw such a script start a program on this machine. A tool call must not be able to switch that on.
- **Roundness is a value of the shape report**, for a drawn part and for the deformed surface of a solid result, not a report of its own.

## 5. Existing items this touches

Their titles, acceptances and dependencies stay. Notes are proposed for F-137 (morphing of any mesh is F-1573), F-623 (F-1576 brings Tet10 contact into the case file) and F-1331 (F-1570 has a control without symmetry sides).
F-1497, F-1498, F-1499, F-1520, F-1523 and F-1534 are named in records and briefs, but are not on the roadmap of main or of `engine-example-plan`. So no item here depends on them by number; where they matter the text says so. F-1520 is covered by F-1578 and need not be entered.

## 6. Left out

| What | Why |
|---|---|
| Friction in contact | slip in a joint matters for fretting, not for load, gap or roundness; its own item when a design asks |
| Plastic flow in the case file (F-422) | yielding is judged by the elastic stress against the yield stress |
| Creep and relaxation of preload at temperature | creep is in the file on its own; with contact only when a hot joint needs it |
| Cracks, thermal-mechanical fatigue of low cycle number | needs strain-life data that must come from a measured source |
| Turbulent gradients for shape design | large; F-137 and ADR 1661 keep it last |
| Rules a foundry applies beyond geometry (cores, feeding, stock) | counting and judgement of the project, not of rcfd |
| Tool access and order of assembly | the same; the least distance between parts of F-1571 helps |
| A second validation of separated flow on free meshes | F-1498, the ring jet behind a plug, is that |

## Sources and what was not checked

- Drag of a sphere: Schiller and Naumann, `(24/Re)(1 + 0.15 Re^0.687)`, 1.092 at Re 100. Coefficients as in the row of [reference data](../reference-data.md); the original was not read.
- Pipe friction: `1/sqrt f = 1.930 log10(Re sqrt f) - 0.537`, the row "Pipe friction" there, solved here: 0.0209 at Re 50 000.
- Roundness: ISO 12181-1:2011, clauses 3.3.1.2 and 3.6.1.1, read in a search extract of the publisher's preview, not in the full standard.
- The elliptical duct, the sleeves and the film average are short derivations; each registration writes them out.
- "Missing" and "no code found" mean a search by name, not a proof. That the linear contact solve takes a temperature load follows from `rcfd-fem/src/loads.rs:284` by reading; no test of it was found.
