# Small-car engine project: breakdown into stages

**Since 2026-12-27 the engine is an example project outside rcfd, and rcfd gets general items only: read [ADR 1661](adr/1661-f1524-plan-the-engine-as-an-example-project-and-what-the-core-lacks.md) first.**

Status: plan (2026-12-16), written at the maintainer's request ("scope the engine milestone starting from port flow").
This is a plan, not a claim of capability. The evidence, the code references, the public data with their licences, and
the candidate items E1 to E27 are in [ADR 1220](adr/1220-engine-milestone-scoping-record.md).

The goal is a four-stroke spark-ignition engine for a small car: economical, reliable and fun. The plan simulates its
port flow, charge motion, injector spray, valve motion, manifold waves, combustion, heat transfer and loads, and lets
Claude improve the design over many runs.

## 1. Limits that shape the plan

1. **Prediction needs measured data.** No public source found gives measured discharge coefficient against valve lift
   with a downloadable geometry. The best public engine data, the Sandia/Michigan TCC-III sets, are CC BY 4.0; the
   Darmstadt flow-bench data are CC BY-NC with restricted access; the ECN spray data state no licence. Without a test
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

## 2. Stages

Each stage is usable on its own. Status: **exists**, **partial**, **missing**.

| Stage | What it gives | Items (ADR 1220) | Status |
|---|---|---|---|
| 1. Steady port flow at fixed lifts | Cd, Cf, pressure loss; tumble and swirl for 3D ports | E1 reading, E2 metrics, E3 axisymmetric valve mesh, E4 validation, E5 case tree, E6 3D port (blocked on data) | partial: incompressible SST and mesh import exist; no metrics, no valve mesh, no validated valve flow |
| 2. Intake optimisation | lift sweeps, Pareto sets of seat geometry, adjoint Cd sensitivity | E7, E8 | partial: study runner and optimisers exist; adjoint laminar only |
| 3. Variable-density carrier, cold flow with a moving piston | turbulent compressible flow in a round bore; TCC-III motored compression | E9, E10, E11 | missing as turbulent flow; laminar or inviscid in a box exists |
| 4. Spray | ECN Spray A in a fixed chamber (F-252), then spray in the moving cylinder | E12, F-252, E14, E15 | partial: droplet models exist in the constant-property solver |
| 5. Valve motion and closing | moving valve by mesh replacement at events; motored cycle | E16, E17 | missing |
| 6. Manifold waves | 1D gas-exchange network coupled to 3D; non-reflecting outlet | E18, E19, E20 | partial: Euler solver and partial non-reflecting outlet |
| 7. Combustion | species in the variable-density solver, premixed flame-speed closure, spark, knock, fired cycle | E21 to E24 | partial: 0D reactors, constant-density chemistry |
| 8. Heat, emissions, durability | wall heat flux, thermal NO, loads to a structural model | E25, E26, E27 | partial: CHT, Zeldovich post-processing, load export exist |

## 3. Order of work

1. Stage 1: E1, E2 and E3 at once; then E4; then E5.
2. Stage 2 on the validated stage-1 case, and stage 3's E9 at the same time (it is also ADR 1200's proposed variable-density
   RANS).
3. Stages 3 and 4, then 6; stage 5 when the moving cylinder works; stage 7 last, then 8.

## 4. What the maintainer could decide or supply that changes the plan most

- The questions of ADR 1220: the first geometry, the solver that carries turbulence and species, non-commercial data,
  the closing-valve method, data with no licence, long runs, durability life.
- Measured data of one real engine, or the flow-bench Cd of its ports, would be worth more than any solver work.

## Where to go next

- [ADR 1220](adr/1220-engine-milestone-scoping-record.md) for the evidence and the items.
- [Computer-fan breakdown](fan-project-breakdown.md), the earlier plan of this form.
