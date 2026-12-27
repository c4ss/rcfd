# Small-car engine project: breakdown into stages

Status: plan (2026-12-16), changed on 2026-12-27 by [ADR 1628](adr/1628-f1524-plan-the-engine-programme-one-bore-then-three-cylinders.md):
one bore first, then three cylinders, on a fast model of the whole engine that the 3D calculations feed. This is a plan, not a claim of
capability. The evidence, the code references, the public data with their licences, and the candidate items E1 to E27 are in
[ADR 1220](adr/1220-engine-milestone-scoping-record.md).

The goal is a four-stroke petrol engine for a small car, strong from low revs and economical, on which a person can program the running
maps: an "economy" and a "surprise" mode, blended by the driver's request. Torque, power and emissions are calculated, and every result says so.

| Proposed engine (the maintainer has not decided yet) | One bore | Three cylinders |
|---|---|---|
| 75 x 90 mm, compression 12, turbocharged, direct injection, both camshafts variable | 398 cm3 | 1193 cm3, firing order 1-3-2 |
| Torque at 1500 rpm (20 bar mean effective pressure) | 63 Nm, with the air pressure given | 190 Nm, with a calculated turbocharger |
| Best consumption | no target | at most 220 g/kWh |

## 1. Limits that shape the plan

1. **Prediction needs measured data.** No public source found gives measured discharge coefficient against valve lift
   with a downloadable geometry. The US EPA publishes measured torque, fuel, spark and boost of real
   petrol engines (ADR 1628, section 5), without cylinder pressure or emissions. The best public in-cylinder data, the
   Sandia/Michigan TCC-III sets, are CC BY 4.0; the Darmstadt flow-bench data are CC BY-NC with restricted access; the ECN spray data state no licence. Without a test
   engine the plan predicts trends and rankings, not absolute power or efficiency.
2. **The building blocks do not compose yet.**
   - The density-based compressible solver is inviscid.
   - The variable-density solver is laminar, carries no species, and cannot run on a moving mesh.
   - Species live only in the constant-density solver.
   - Particles need constant fluid properties and a fixed mesh.
   - Layering from a case file is a box.

   ADR 1220, "Where done blocks do not compose", gives the lines.
3. **Two long poles:**
   - the valve that closes;
   - turbulent compressible reacting flow on a moving mesh.

   Each has options and a recommendation in ADR 1220.

## 2. Stages of the 3D work (level 2)

Section 3 says when each is due. Each stage is usable on its own. Status: **exists**, **partial**, **missing**.

| Stage | What it gives | Items (ADR 1220) | Status |
|---|---|---|---|
| 1. Steady port flow at fixed lifts | Cd, Cf, pressure loss; tumble and swirl for 3D ports | E1 reading, E2 metrics, E3 axisymmetric valve mesh, E4 validation, E5 case tree, E6 3D port (blocked on data) | partial: incompressible SST and mesh import exist; the metric formulas exist in the library (ADR 1222); no validated valve flow |
| 2. Intake optimisation | lift sweeps, Pareto sets of seat geometry, adjoint Cd sensitivity | E7, E8 | partial: study runner and optimisers exist; adjoint laminar only |
| 3. Variable-density carrier, cold flow with a moving piston | turbulent compressible flow in a round bore; TCC-III motored compression | E9, E10, E11 | missing as turbulent flow; laminar or inviscid in a box exists |
| 4. Spray | ECN Spray A in a fixed chamber (F-252), then spray in the moving cylinder | E12, F-252, E14, E15 | partial: droplet models exist in the constant-property solver |
| 5. Valve motion and closing | moving valve by mesh replacement at events; motored cycle | E16, E17 | missing |
| 6. Manifold waves | 1D gas-exchange network coupled to 3D; non-reflecting outlet | E18, E19, E20 | partial: Euler solver and partial non-reflecting outlet |
| 7. Combustion | species in the variable-density solver, premixed flame-speed closure, spark, knock, fired cycle | E21 to E24 | partial: 0D reactors, constant-density chemistry |
| 8. Heat, emissions, durability | wall heat flux, thermal NO, loads to a structural model | E25, E26, E27 | partial: CHT, Zeldovich post-processing, load export exist |

## 3. Order of work

Two levels. Level 1 is a fast model of the whole engine: cylinders as mixed zones, pipes in one dimension, later a turbocharger. It gives a
torque curve in about a minute and is what running programs are written on. Level 2 is the 3D work of the stages above; it supplies and checks the
inputs of level 1. The new items are described in ADR 1628, section 6.

1. **One bore, first torque curve:** closed cylinder, then valves, then friction and knock. No 3D result is in front of it. Beside it: the 1D pipes
   (E19), the port-flow reports (E5), the public data, the balance of the crankshaft, and the drive cycle.
2. **One bore, programmed:** the engine as a case file, the screens, the pipes on the bore, the running program and the optimiser that proposes maps.
3. **Three cylinders:** turbocharger, shared pipes, firing order 1-3-2, response to the pedal.
4. **Emissions:** engine-out, catalyst and particle filter, then grams per km over the WLTC. The result reads "calculated below the Euro 6 limits with
   margin X"; compliance is a type approval of a vehicle and is never claimed. For new types of car Euro 7 has replaced Euro 6 since 29 November 2026,
   with the same exhaust limits for petrol.
5. **Level 2 beside all of this:** turbulence in the variable-density solver (E9) now, then the round bore with a moving piston (E10, E11), the port
   map, spray and flame. The closing valve (E16, E17) comes late.

Meshes are free surfaces or imported files. The generator of E3 (`valve_axisym`) is a mesh builder and gets no successor.

## 4. What the maintainer could decide or supply that changes the plan most

- The six questions of ADR 1628: which engine, how the early torque is made, Euro 6 or Euro 7, whether the surprise mode may run rich, room in
  the tool list, and the car for the grams per km.
- The questions of ADR 1220 that are still open.

## Where to go next

- [ADR 1628](adr/1628-f1524-plan-the-engine-programme-one-bore-then-three-cylinders.md) for the target, the two levels, the running program and the order.
- [ADR 1220](adr/1220-engine-milestone-scoping-record.md) for the evidence and the items.
- [Computer-fan breakdown](fan-project-breakdown.md), the earlier plan of this form.
