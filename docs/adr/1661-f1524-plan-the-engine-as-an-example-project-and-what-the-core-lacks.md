# ADR 1661: F-1524 plan: the engine as an example project, and what the core lacks for it

Status: **APPROVED 2026-12-27, 16:55 UTC, a plan.** The maintainer answered "yep go ahead" to the question: "Shall I go ahead with the plan: copy the
calculator code into your engine project, close the engine pull requests in rcfd without merging them (keeping their branches), and add the "Moving parts
in a free mesh" milestone to the roadmap?" The answer does not cover edits of existing tests, nor the size of the engine. This record takes the place of the
draft ADR 1628, which never reached main. Text only: nothing was built or run for it. Read at 81d4a5fcc and on the local branches of that day, under
[the rules](../process/agent-rules.md), version 10. Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead.

The maintainer on 2026-12-27: "these shouldn't be features of rcfd - they should be an example project using rcfd where the core CFD features are
capable enough to optimise the 3D model and moving parts of the engine". And: "we want them to complain to us about features they need when they're
looping on the engine design, 'This was made way harder because I'm missing X'".

## In short

- rcfd gets no crate, case table, evaluator, screen, tool text or data reader about engines. The engine lives in `projects/engine` of the user's rcfd workspace, outside this repository.
- The project exists. A piston can move in a mesh from a CAD file with today's snapshot, by reading; nobody has tried it on tetrahedra.
- Four core items block the project for certain, two more block burning. Everything else waits for a complaint in `rcfd-wishes.md`.
- The fast engine model that was already written moves to the project as its own small program. The 1D pipes go with it. The nine engine pull requests are closed unmerged; their branches stay.
- No milestone "engine" in rcfd. The eleventh milestone is a general one: walls that move, open and close in a free mesh.

## 1. What rcfd can do today

**Works** = tested, on any mesh where the row says so. **Builder only** = there, but tied to a shape rcfd makes itself. **By reading** = the code allows
it, no test was found. Paths are under `crates/`.

| Need | State | Evidence |
|---|---|---|
| Mesh from CAD | works outside rcfd: Gmsh, then `import_mesh`. Inside rcfd: open branches | STL to volume F-1497, STEP through Gmsh F-1534, wall layers F-1523 (parts); none on main |
| A wall moves, the mesh stretches | works on mesh files with constant density, laminar or k-omega SST. **By reading** with changing density and on tetrahedra | `rcfd-api/src/dynmesh.rs:893-935`; tests on files: `region_motion_f1070.rs`, `sprung_flap_f1084.rs` |
| Two walls with two laws (piston and valve) | **missing**: one motion for all `moving_patches` | `dynmesh.rs:1510-1550` |
| Large strokes: local remeshing | builder only: `box_3d`, one flat piston along x, inviscid gas. A mesh file is refused | `dynmesh.rs:1000-1010`; `rcfd-mesh/src/remesh.rs:11` |
| Large strokes: swap to another mesh during a run | **missing** in a run. A restart on another mesh takes velocity and pressure only, and is refused with a moving mesh. Pieces exist: the overlap volume of two tetrahedra, and the exchange of mesh and state in the compressible solver | `docs/case-schema.md` (`restart`); `dynmesh.rs:952`; `remesh.rs:394`; `rcfd-fv/src/compressible.rs:1531` |
| Overset | builder only: one O-grid on a `box_2d`, laminar, constant density | F-312; `rcfd-fv/src/overset.rs:1-9` |
| Sliding | works on a named interface pair for rotation, constant density. No use for a stroke | F-1030; `docs/dynamic-mesh.md` |
| A gap that closes | **missing** everywhere | no code found |
| Gas of changing density on a moving mesh | works without viscosity: no wall friction, no wall heat, no turbulence | `rcfd-api/src/comp.rs:103-108`; `compressible.rs:1281` |
| The same with viscosity | **missing**: the pressure-based variable-density solver has no moving mesh | `rcfd-api/src/vd.rs:283-318`; `dynmesh.rs:925` |
| Turbulence with changing density | **missing** on main; F-1503 is half written, its checks have not run | `vd.rs:292`; branch `vd-turbulence-2-coupling` |
| Species with changing density | **missing** in a case; F-1503 brings a library part | `vd.rs:303`; ADR 1646 |
| Species, particles or restart on a moving mesh | **missing**, refused | `dynmesh.rs:948-953` |
| Wall heat | works with changing density on a fixed mesh, laminar; turbulent with F-1503 | ADR 0005, ADR 1646 |
| Spray | constant density and fixed mesh only; no check against a measured spray; no wall film | `rcfd-api/src/particles.rs:1066`; F-252, F-284 |
| Spark, premixed burning | **missing** in the flow. A library has progress variable and flame speed in one dimension | `rcfd-reactor/src/progress.rs`; F-129 |
| Nitric oxide, soot | thermal NO as a formula on given values. **Soot missing** | `rcfd-reactor/src/pollutants.rs:1-6`; F-222 |
| Moving parts, rigid | works: prescribed, or driven by the flow at constant density | `dynmesh.rs:925`; F-244 |
| Stress, heat and modes in the parts | works in `rcfd solid` on imported meshes. The load of a flow result comes by hand | `docs/solid-case-file.md`; F-237 |
| Optimise a 3D shape | works **with a script**: `design_propose` gives numbers, the script makes geometry and mesh, `design_record` takes the results | `docs/design-loop.md:197-201` |
| The same inside rcfd | parameters of builder meshes only. Free-form deformation is a library part inside the adjoint | `rcfd-api/src/study` (`recipe:`); `design/adjoint.rs:28` |
| Adjoint | laminar, constant density, at most 4000 unknowns | F-137 |

### What one cycle costs

My estimate, not measured. Basis: 7.1 s for 3 steady iterations of 1 000 000 cells, and 16 threads hardly faster than one ([ADR 1096](1096-f1129-registration-large-mesh-benchmark-set.md));
193 s for 55 497 steps of 1711 cells without viscosity ([ADR 0215](0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md)). The machine: 8 cores, 94 GB.

| Run, 300 000 cells, 1500 rpm | Assumed | Time for one cycle |
|---|---|---|
| implicit, with turbulence, heat and species (after section 2) | steps of 0.25 degrees, 10 inner iterations, twice the cost of a laminar one | about 11 hours; 28 with steps of 0.1 degrees |
| explicit, without viscosity | a step of 0.17 microseconds from a valve gap of 0.3 mm cells | about 3 days |

The first cycle is start-up, so a result takes two or three. **An optimiser cannot run on whole cycles.** It runs on steady flow through the port (one to
six hours, by ADR 1224) and on the fast calculator; single cycles check the few best designs. Because one run uses little more than one core, several
designs can run side by side within the threads the person allows.

## 2. The core items, short

Each is general, and is judged on a case that is not an engine. Limits are fixed in each registration.

### Blocking for certain

These four, F-1547 and the two of the next table are on the roadmap from this record on, all not started there; the acceptance of each is in its entry.

| Order | Item | What changes from the old text | Judged on |
|---|---|---|---|
| 1 | F-1503 turbulence with changing density, then F-1547 the full stress | nothing; in work | heated plate and channel; under ADR 1646, on branch `vd-turbulence` |
| 2 | F-1554, small: several walls, each with its own motion, on one stretched mesh (registered under ADR 1662) | also reports the worst cell and ends with a clear message before a cell turns over | two spheres moving apart: a uniform flow stays uniform, the volume is exact |
| 3 | F-1504 the variable-density solver on a moving mesh | on any mesh file with stretching; **no layering, no round builder stack** | gas pushed together in a closed cylinder from a file: `p V^gamma` within 2 percent (the limit of F-230), mass exact |
| 4 | F-1509 swapping meshes during a run | a list of mesh files with times or positions; mass, momentum, energy and scalars carried by true overlap; **a wall gap that closes is a swap to a mesh where it is shut**. Not tied to a valve mesh | an oscillating cylinder with and without swaps; a plate that closes an orifice: no leak, mass kept to 1e-10 at each swap |

Items 2 and 3 can start beside the rest of F-1503, in laminar flow. Swapping is chosen over remeshing any curved boundary inside rcfd: the meshes come from files, each can
be looked at before the run, and most pieces exist.

### Blocking for burning, later

| Order | Item | Change | Judged on |
|---|---|---|---|
| 5 | F-1514 species and heat release with changing density | on fixed and moving meshes | closed vessel reaches the equilibrium temperature |
| 6 | F-1515 premixed flame with a flame-speed closure, with a start kernel from F-1516 | the knock integral leaves F-1516 | flame in a closed vessel: end pressure and flame speed |

### Waits for a complaint

Weight and count in `rcfd-wishes.md` decide the order. Later on 2026-12-27 the maintainer asked to "scope those items missing or partial above for the roadmap": they follow in a pull request of their own, and the complaints still decide which comes first.

| If the project complains that | Then |
|---|---|
| the script around Gmsh makes each new shape a chore | N8 under ADR 1626, on branch `builder-removal-plan`: a study over geometry parameters or morphs; judged on a sphere drawn to an ellipsoid and on the pressure loss of a bend |
| preparing twenty meshes per stroke is too much work | N6: remeshing on any closed mesh with a named moving wall |
| a round takes too long | F-1185 (use of more threads), F-1487 and F-1489 as they stand |
| tetrahedra settle badly (already seen once in `first-look`) | a diagnosis first |
| droplets matter for the mixture | F-1506, F-252, F-1507; the wall film is new |
| the pressure at the port must follow the pipes in both directions | F-1511, F-1513 and with them the 1D pipes of section 4 |
| gas loads and wall heat go to `rcfd solid` by hand | F-1520 as "pressure and heat of a flow result as loads of a solid case"; judged on a thick pipe under pressure |
| NO is wanted from a flame field; soot | F-1519 without "engine"; soot is new (F-222) |
| gradients are needed | F-1502 as a general turbulent adjoint; large, last |

### What becomes of E1 to E27

| Item | Now |
|---|---|
| F-1494, F-1495 (E1, E2) | done, stay as they are |
| F-1496 (E3) | falls away; the builder goes with F-1535 |
| F-1498 (E4) | stays: a measured ring jet behind a plug, a check of turbulence on free meshes with wall layers |
| F-1499 (E5) | stays, but its new words go: "crankshaft", "engine", "cylinder". `swirl_ratio` and `tumble_ratio` are one formula, angular momentum about an axis, and become one report. Cheap while pull request 1495 is open |
| F-1500, F-1501, F-1505, F-1508, F-1510, F-1517, F-1518 (E6, E7, E11, E15, E17, E24, E25) | are not entered on the roadmap; they are steps of the project |
| F-1503, F-1504, F-1509, F-1514, F-1515, F-1516 in part | above |
| F-1502, F-1506, F-1507, F-1511, F-1513, F-1519, F-1520, F-252 | wait for a complaint; only F-252 is on the roadmap |
| F-1497, F-1522, F-1523, F-1527, F-1534, F-1535, F-1538, F-1539, F-1542 (meshes from surfaces); F-1521, F-1532, F-1546 (screens) | general, untouched, and the project uses them at once |
| F-1525, F-1526, F-1528 to F-1531, F-1536, F-1537, F-1544, F-1552, F-1553, F-1512 | section 4 |

## 3. The example project

It is `projects/engine` in the user's workspace. Its own files govern it, so this record repeats none of them:

| File there | Holds |
|---|---|
| `BRIEF.md` | goal, targets with numbers and where each comes from, order of work, known limits. The size of 75 x 90 mm is a **proposal** there, not a decision |
| the skill `/design-loop` | one round: choose, predict, sum by hand, build, run, judge, keep or reject, complain |
| `notes/state.md`, `scoreboard.md`, `log.md` | the design that holds, the best value per target and how far to trust it, one entry per round |
| `calculator/` | the fast model of section 4, being copied there |

What this plan adds: running maps are files, `programs/daily.toml` and `programs/surprise.toml`; a script only joins two programs, and one that grows past about 100 lines is a complaint. Emission results read
"calculated below the Euro 6 limits with margin X", never "compliant".

### Steps, and what each puts to the test

`BRIEF.md` sets the order; this table says what each step asks of rcfd.

| Step | The design question | With today's rcfd? | What it tests in rcfd |
|---|---|---|---|
| **1. A piston moves** | does the charge compress as it must? | **yes, by reading** | stretching tetrahedra from a file with changing density; how far until a cell fails and what is said then; whether a window shows the moving mesh |
| 2. Port at fixed lifts | which port and seat let most air in, with how much tumble? | yes, constant density, no wall layers yet | free shapes, settling on tetrahedra, port reports (F-1499), a design loop over CAD numbers, time per round |
| 3. A valve moves | how does the jet change from 2 to 9 mm lift? | yes, by reading: constant density, SST. The stem stands still and the head moves; the gap never closes | turbulence on a stretched file mesh, a narrow gap, mesh quality |
| 4. The calculator | which cams, boost and compression give torque at 1500 rpm? | yes, outside rcfd | values over time as boundary values in a case |
| 5. Intake and compression in 3D | chamber, piston crown, port, lift and timing together | needs items 1 to 4 | moving and closing walls, swaps, hours per cycle |
| 6. Fuel and flame | injector, spark, burn duration back to the calculator | needs items 5 and 6; the fuel starts premixed | flame, species, walls |
| 7. Parts | do piston and valve survive? | stress yes, loads by hand | flow result to solid case |
| 8. Three cylinders and the maps | torque curve, maps "daily" and "surprise", calculated against Euro 6 | the calculator, with 3D checks at a few points | operating maps and studies |

Steps 1, 2 and 4 can start now and side by side. Each round ends with a look back and at least one entry in `rcfd-wishes.md`, or "nothing this round".

### Step 1 in detail

- **Shape:** the upper part of a cylinder, bore 75 mm, axis z. A shallow roof on top, 8.9 mm of room between piston and roof edge when the piston is up. Patches `piston`, `liner`, `roof`. Tetrahedra
  of 4 mm, about 20 000, from Gmsh.
- **Case:** `solver.algorithm = "compressible"`, transient, air at 1 bar. All walls are slip walls, since this solver has no friction.
  `[dynamic_mesh]`: `deformation = "smoothing"`, `moving_patches = ["piston"]`, `fixed_patches = ["roof"]`. The liner slides by default.
- **Motion:** up and back by 20 mm: `displacement_expression_z = "0.010 [m] * (1 - cos(pi * t / 0.008 [s]))"`, end at 0.016 s. The room falls to 1/2.2 or so, not to 1/12: a full stroke needs item 4.
- **Right or wrong:** the closed form. Mean pressure times volume to the power 1.4 stays constant at the top and at the end, within 2 percent; the mass does not change. The volume comes from the shape.
- **Shown:** a cut through the chamber coloured by pressure and speed, with the piston moving. The caption says: no friction, no heat, no flame.
- **Time:** about an hour by the numbers of section 1, plus the mesh solution of each step, which nobody has measured.
- **If it fails:** the stretching solution was tested on boxes and plates. A failure here is the first complaint and sharpens items 2 and 3.

## 4. The engine code that is already written

"Not run" is what the records say: the code compiles, its registered checks have not run. So no torque number from it may be quoted yet.

| Piece (closed pull request, or branch) | What it is | Do |
|---|---|---|
| 1502, F-1525 | closed cylinder, two zones | move |
| 1516, F-1537 | burnt gas in equilibrium | move |
| `local-gas-exchange-one-gas`, F-1530 | valves, four strokes | move, not run |
| `local-first-torque-curve`, F-1531 | friction, knock, calibration, torque curve | move, not run |
| 1504, F-1526 | reader of the measured data of a Honda engine | move; it judges the calculator. The data are fetched, not stored |
| `one-bore-pipes`, F-1553 | pipes on the bore | move, not run |
| `engine-turbocharger`, F-1544 | compressor and turbine maps | move; used after the first curve |
| 1509, F-1528 | balance and torque of several cylinders | move; used in step 8 |
| 1512, F-1529 | car on the WLTC | move; used in step 8 |
| `local-engine-case`, F-1552 | engine case in the project tools (26 files of case reader, programs, tools and their tests) | **drop**; the calculator reads its own small file |

**One way: copy the Rust, once, into `projects/engine/calculator`** as a program without any rcfd crate. It reads a TOML file and writes CSV and JSON.

| Way | Cost | Verdict |
|---|---|---|
| Copy the Rust | about 4200 lines of model, 3500 of pipes, turbocharger and gas, 1300 of equilibrium and mechanism, a few hundred of flux and limiter; 4800 lines of tests come along. New: a main program and a file reader. No equation is touched | **recommended** |
| Write it again in Python | the same equations a second time, all checks again, and a curve planned at one minute becomes far slower | no |
| Link to rcfd's crates | the build fetches rcfd's source, which the workspace forbids, and an engine program would hang on library interfaces | no |
| Drop it | the 3D runs have no boundary values, and torque, maps and three cylinders have nothing to run on: 3D costs half a day per cycle | no |

Costs to name: fixes in rcfd's gas or equilibrium code do not reach the copy, and it leaves rcfd's daily checks. Its own tests run in the project. The registered records stay on their branches; the project's
`notes/` gives the commit of the copy and the state of each check. The first task there is to run them.

**The 1D pipe network (1501, 1507, 1515): example only, for now.** The method is general; gas lines and silencers use it too. But no program of rcfd can reach it, its only user is the
calculator, and that user cannot call it through a built program. Merged now it would be 2900 lines without a way in. The branches stay. When a 3D run needs a pipe at its inlet, that complaint brings the code
back together with F-1513, which gives it a case key and a check that is not an engine: a pulse through pipe, 3D duct and pipe.

## 5. The eleventh milestone

At 81d4a5fcc `docs/milestones.json` had ten milestones and none about engines. This record adds the eleventh, `moving-parts`, and no "engine":

> **Moving parts in a free mesh.** Walls from a CAD file move by their own laws, open and close a gap, in a turbulent gas of changing density. Mass is kept to rounding, compression agrees with the closed form, and a run
> with mesh swaps agrees with one without.

Reason: a milestone of rcfd should be met by rcfd's own checks. Whether the engine is good is a question for the project, and its measure in rcfd is how many complaints are answered.

| Member | Why |
|---|---|
| F-1504 (headline) | the gas on a moving mesh against the closed form of compression |
| F-1509 (headline) | swaps, a gap that closes, and a run with swaps beside one without |
| F-1503, F-1547 | turbulence and its full stress in that gas |
| F-1554 | several walls, each with its own motion |

Only these new items are members. Older items they stand on, such as F-063 and F-1048, are named as dependencies and keep their entries as they are. The entry names no published measurement, because none is chosen yet; its reference is the closed
form and the comparison of two runs. [engine-project-breakdown.md](../engine-project-breakdown.md) now sends the reader here; [ADR 1220](1220-engine-milestone-scoping-record.md) stays as a record.

ADR 1200 proposed a turbulent variable-density solver with a mixture fraction under the number F-1209. That number went to another item on the roadmap, a sliding pair about a turned axis, so no entry doubles F-1503. The mixture fraction itself is not entered here.

## 6. Decided and open

- **Decided** on 2026-12-27: the plan, the copy of the calculator (one copy, none of it built with rcfd), the closed pull requests, the milestone.
- **Open:** the size of the engine, in `BRIEF.md`.
- **For whoever works on the branches:** none is deleted. The copy names the commit it came from.

## Not checked

No case was run and none was validated, step 1 included. File and line references were read, not executed. "No test was found" means a search of the tests by name, not a proof.
The times are arithmetic from two older records.

## Addendum 1, 2026-12-27: moving parts, speed, values over time and pipes

The maintainer asked to "scope those items missing or partial above for the roadmap". This part covers moving parts, speed and boundaries that change with time. Fuel, flame and emissions follow under
ADR 1664, shapes, ports and parts under ADR 1665. The complaints in `rcfd-wishes.md` still decide the order, and only the order. Every item is judged on a case that is not an engine; the full acceptance goes into the
roadmap entry. Code was read at commit 81d4a5fcc, nothing was run.

| Item | What is missing today | Judged on | Needs | Size |
|---|---|---|---|---|
| F-1580 the field store keeps the points of a moving mesh | the case check refuses the store with `dynamic_mesh.enabled` (`crates/rcfd-api/src/case.rs:402`) | points and fields read back equal the run's, bit for bit | F-263, F-063 | M |
| F-1581 a window shows a run whose mesh moves | the workspace plans no store for such a run (`crates/rcfd-workspace/src/plan.rs:120`) | the drawn wall stands where the motion puts it | F-1580 | M |
| F-1582 stop and continue on a stretched or rigidly moved mesh | such a run writes no restart file; sliding runs do | equal bits with the run that was not stopped | F-1452, F-1473 | M |
| F-1583 the same with changing density and after a change of mesh | follows from F-1504 and F-1509 | as F-1582 | F-1582, F-1504, F-1509 | S |
| F-1584 a tool makes the list of meshes for a large motion | about twenty meshes for a stroke would be made by hand | a box closed to one tenth; a sphere that crosses a duct | F-1509, F-1554 | M |
| F-1585 turbulent wall heat and wall distance on a moving mesh with changing density | F-1504 covers k and omega in the gas, F-1509 carries scalars; neither names walls | moving wall in resting gas against moving gas at a resting wall | F-1504, F-1509 | M |
| F-1586 the step time measured by part, and shared among threads | F-1185 covers pressure and momentum on meshes at rest | 16 threads at most 0.5 of one, on 300 000 tetrahedra | F-1185, F-1504 | M |
| F-1587 fewer steps and inner iterations by a set error | error control is in the library only (F-209) | half the time at equal accuracy | F-209, F-1586 | M |
| F-1588 boundary values over time from a table or an expression | possible at constant density only; with variable density read once at the start, with the compressible solver refused | filling of a closed volume | F-104, F-105, F-061 | S |
| F-1511 a pressure outlet that lets sound out, pressure-based solver | the compressible solver has sponge layers and an impedance; this one has nothing | a pulse returns with at most 0.05 of its height | F-061, F-062 | M |
| F-1589 gas flow along a pipe in one dimension | not in rcfd; about 2900 lines on closed branches | shock tube, pipe friction, ringing of a closed pipe | F-061 | M |
| F-1513 a pipe joined to a 3D region | nothing | a pulse through pipe, duct and pipe within 2 percent of one long pipe | F-1511, F-1589, F-1588 | M |

F-1511 and F-1513 keep the numbers of section 2. F-1584 also needs the mesh from a closed surface (F-1497, on a branch and not on the roadmap at this writing). It covers the remeshing of N6 under ADR 1626, on branch `builder-removal-plan`, for
motions that are known before the run; overset and sliding tables stay in N6.

**Turbulence with a moving mesh and changing density** needs one item more, not several: F-1503, F-1504, F-1554 and F-1509 bring the parts, and F-1585 closes what they leave at the walls and checks them together.

**Showing a moving mesh** is a gap for time series. By reading, the numbered `.vtu` files of `output.write_interval` are written from the mesh of the moment, so another viewer can show the motion today.

### Why a cycle takes 11 to 28 hours, and the target

The number is arithmetic, not a measurement. ADR 1096 measured 7.1 s for 3 iterations on 1 000 000 cells, about 2.4 microseconds per cell and iteration. Twice that for heat, turbulence and motion, 300 000 cells, 10 inner
iterations and 2880 steps of 0.25 degrees give about 11 hours; steps of 0.1 degrees give 28. So three things cost: work on few threads, many small steps, and a fixed count of inner iterations.

| Step | Takes the 11 hours to | State |
|---|---|---|
| F-1185 and F-1586: more threads, factor 2 | 5.5 hours | F-1185 reaches 0.57 to 0.68 at 4 threads on hosted runners; at 16 threads not measured |
| F-1587: fewer steps and inner iterations, factor 2 | under 3 hours | open |

**Target: 300 000 cells with the accuracy of 2880 fixed steps within 3 hours on the maintainer's machine**, measured in F-1587 on a closed box with a moving wall. The factors are limits set here, not forecasts. F-1586 comes first
because it replaces the estimate by a measurement; if the measured split is another one, F-1587 is registered on that. F-1133 (pressure solve on the graphics card) is the next step if 3 hours are missed. F-100 (several machines) does not
help on one. F-1487 and F-1489 stay as they are.

### Order, if no complaint says otherwise

F-1582, F-1580 and F-1588 can start at once; F-1582 waits only for F-1473. F-1581 follows F-1580. F-1583 to F-1587 wait for F-1504, and F-1583 to F-1585 also for F-1509. F-1511, F-1589 and F-1513 come last: a pressure over time from the calculator (F-1588) serves until the 3D
region has to change the wave that comes back.

## Addendum 2, 2026-12-27: the three plans together, and two corrections

34 items enter the roadmap in one step: 12 of addendum 1, 12 of [ADR 1664](1664-f1524-plan-fuel-flame-and-emissions.md) (F-1555 to F-1566) and 10 of [ADR 1665](1665-f1524-plan-shapes-flow-through-still-parts-and-solid-parts.md)
(F-1570 to F-1579). All are not started. None is in the milestone `moving-parts`: the complaints decide their order. No proposal that waits on main was taken in with them.

### Corrections to section 1 and section 2

- **Heat in solid parts does not work in `rcfd solid`.** The row "Stress, heat and modes in the parts" says it does. The case file has an expansion coefficient and no temperature load (`crates/rcfd-api/src/solid_case.rs:409`), and nothing conducts
  heat on the solid's mesh (ADR 1665, section 1). Stress and modes work. F-1575 brings the heat.
- **A wall film exists.** The rows on spray and droplets say there is none. A film with thickness, gravity and gas shear is there (F-253, F-292); it refuses two-way coupling and heat, and nothing evaporates from it, as ADR 1664 lists under "What exists". F-1563 adds that.

### Where the plans touch

| Subject | Decided |
|---|---|
| Changing a shape | F-1572 (numbers of a Gmsh shape) and F-1573 (reshaping a mesh) are N8 of ADR 1626, on branch `builder-removal-plan`. N8 gets no entry of its own |
| New meshes for a large motion | F-1584 makes the files before the run, F-1509 uses them. Reshaping by F-1573 changes the design, not the mesh during a run |
| Loads from a flow result | F-1578 replaces F-1520, which is not entered |
| Droplets when the mesh changes | F-1509 carries what is stored in cells; F-1561 finds the droplets' cells again. No overlap |
| Wall heat | F-1585 judges the wall heat the flow computes; F-1578 averages it and hands it to the solid. F-1578 does not wait for F-1585, because its cases are laminar |
| Friction and heat at a turbulent wall | F-1574 at constant density on tetrahedra, F-1503 with changing density, F-1585 on moving meshes |
| Numbers | F-1506, F-1507 and F-1519 of section 2 are now F-1560, F-1561 and F-1564. The start kernel of F-1516 is in F-1515, its self-ignition part is F-1559. These four numbers stay unused |

**One disagreement.** Section 2 puts F-1514 whole after F-1504. ADR 1664 puts the gas of several species (F-1555) first and lets the part of F-1514 on a fixed mesh start before F-1504. The second order is followed: that part needs no motion,
and droplets need the same gas. The entry of F-1514 keeps its dependencies and gets a note.

The step made a few words of the lists shorter or more general; no number was changed.
