---
type: source
tags: [adr-thread, moving-mesh, rotor, solved-motion, connectors, coupling, case-tree]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: solved motions, connectors and the speed history

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a, and the sections "`motions` and `connectors`" and "A motion on a dynamic mesh" of [docs/case-schema.md](../../docs/case-schema.md).
**Kind:** ADR thread (one scoping record, registrations with result addenda and lead notes), 19 ADRs, 2026-11-30 to 2026-12-22.
**How read:** no ADR of this page was read in full. All 19 were read by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR.

A rotor whose speed is an unknown: the fluid torque, an inertia and named connectors (springs, dampers, tables, limits, brakes, controllers) decide how fast it turns. ADR 0941 scoped the model, the case keys and the set-up diagnostics; the diagnostics are [[adr-thread-validate-case-diagnostics]]. The mesh side of the turning rotor is [[adr-thread-sliding-mesh-rotor-stator]] and [[adr-thread-sliding-sst-bdf2-deforming-walls]].

## Current state

- **One model, three kinds of motion.** `[motions.<name>]` has `kind = "fixed"`, `"prescribed"` or `"solved"`; `[connectors.<name>]` acts between a solved DOF and a second one or `"ground"` (F-1069, ADR 1241, done). A motion has one degree of freedom.
- **Three users of a motion in the case file:**
  - `[mesh.sliding] motion = "<name>"` turns the rotor of a sliding pair, on the annulus and sector generators and on a named pair; not on the planar slider (ADR 1241).
  - `dynamic_mesh.region_motion = "<name>"` moves a rigid or smoothed mesh with `piso` or `pimple`, also by a solved translation (F-1070, ADR 1258, done). Coupling is loose, or strong through `[dynamic_mesh.region_coupling]`.
  - `sources.<n>.motion = "<name>"` gives a `rotating_frame` source its speed at every step, with the term $-\dot{\boldsymbol\Omega} \times \mathbf{r}$ (F-1071, ADR 1259, done). `mrf` with a motion is refused (MO006), and since ADR 1259 addendum 3 so is a motion that translates.
- **A solved rotation on the sliding rotor is explicit in the case file.** The rotor is advanced under the fluid torque of the start of the step (F-1066, ADR 1233, done). `[motions.<name>.coupling] scheme = "explicit"` is "the only one yet" (`docs/case-schema.md`).
- **Sub-iterated coupling is in the library** (`Simulation::set_rotation_coupling`; F-1067, done by the lead's note in ADR 1283). It is what a light rotor in a dense fluid needs: in ADR 1274's set-up the explicit run is stable only for $I > 0.0338$ kg m², and at 0.01 kg m² it grows to `1e9` in 12 steps, while the sub-iterated run converges every step in 3 to 5 iterations (Aitken or least squares). No case key selects it.
- **On a sector the sub-iterated rotor also needs the implicit periodic partner** (`rotational_periodic_implicit`, ADR 0664, library only). Without it the decay of a light rotor misses: `4.85e-2` against `2.15e-2`; with it `4.8e-3` (ADR 1274, ADR 1283).
- **Sub-iteration with k-omega SST** (ADR 1283): a further trial used to start from the k, omega and nut of the trial before; `step_implicit` now puts them back, so two trials at one speed are equal bit for bit.
- **A turning wall can be on the shaft** (F-1224, ADR 1263, done): a wall of `[mesh.sliding.pressure] turning_walls` that the motion names in `force_patches` takes the motion's speed and loads it.
- **The motion is a result** (F-1072, ADR 1260 and 1269, partial). A run with motions writes `motions/<name>.csv` and `motions/summary.json`; `read_metrics` returns the summary under `motions`. Five outcomes are classified by fixed rules: `spin_up`, `balance`, `overspeed`, `runaway`, `oscillation`. Every clause of the acceptance is met; what is open is a four-line edit of the existing test `s4a` in `runner_w47b`.
- **The solid case takes a speed history** (F-1073, ADR 1121, partial): `[transient.speed_history]` with `times`, `speeds`, `axis`, `origin` and the opt-ins `coriolis` and `spin_softening`. `prestress = true` adds the centrifugal pre-stress and the Euler stiffness (F-1211, ADR 1296, done by its rule; the roadmap file still says todo). With `run` and `motion`, or `file`, it reads the motion history of a flow run (F-1074, ADR 1300, partial). This is one-way: the structure follows the flow's rotor, not the reverse.
- **The table `[transient.speed_history]` is read outside the schema** until the maintainer approves re-recording three digests (ADR 1121 question 1; ADR 1300).

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0941](../../docs/adr/0941-solved-region-motion-connectors-and-setup-diagnostics-scoping-record.md) | 2026-11-30 | scoping record | F-1062 to F-1086 | Solved region motion, connectors and set-up diagnostics | 25 items entered; motions are case keys written with `edit_case`, no new write tool | |
| [0948](../../docs/adr/0948-f1062-registration-region-dofs-and-named-linear-connectors.md) | 2026-11-30 | registration | F-1062 | Rigid DOFs with springs, dampers and constant loads, library | done; constant torque within `1.2e-14` of $Qt/I$ | |
| [0950](../../docs/adr/0950-f1063-registration-table-limit-and-brake-connectors-and-massless-dofs.md) | 2026-11-30 | registration | F-1063 | Table, limit and brake connectors, massless DOFs | partial: B2 (a brake that slips to rest and sticks) chattered at zero speed | 0952 |
| [0952](../../docs/adr/0952-f1063-registration-adr-0950-checks-run-unamended.md) | 2026-11-30 | registration (re-run) | F-1063 | ADR 0950's checks unamended | done | |
| [0953](../../docs/adr/0953-f1064-registration-pi-and-expression-controller-connectors.md) | 2026-11-30 | registration | F-1064 | PI and expression controllers | done; the PI law within `8.3e-11` (RK4) of its closed form | |
| [1028](../../docs/adr/1028-f1068-registration-set-mass-properties-and-inertia-from.md) | 2026-12-05 | registration | F-1068 | Mass, centre of mass and inertia tensor of a solid case's set | partial; the flow key it lacked came with ADR 1241 | 1241 (the key), 1303 (sandbox) |
| [1121](../../docs/adr/1121-f1073-registration-solid-transient-speed-history.md) | 2026-12-16 | registration (2) | F-1073 | A speed history on the solid transient | partial: schema entry waits for the maintainer; registration 2 took the d'Alembert sign of the angular-acceleration load | 1296, 1300 |
| [1232](../../docs/adr/1232-f1065-registration-motion-source-to-mesh-technique.md) | 2026-12-16 | registration | F-1065 | One interface from a motion source to the mesh techniques (`rcfd_fv::motion_mesh`) | done; the tree's sliding and dynamic-mesh loops step through it and keep their bits | |
| [1233](../../docs/adr/1233-f1066-registration-solved-rotation-on-the-sliding-join-explicit.md) | 2026-12-17 | registration | F-1066 | A solved rotation drives the sliding rotor, explicit | done; free decay within `1.27e-2` and `1.34e-2` of $e^{-ct/I}$ (limit `2.15e-2`) | |
| [1241](../../docs/adr/1241-f1069-registration-motions-and-connectors-tables-in-the-case-tree.md) | 2026-12-18 | registration | F-1069 | The tables `[motions]` and `[connectors]` | done; tree runs equal ADR 1233's library runs bit for bit | |
| [1258](../../docs/adr/1258-f1070-registration-a-named-motion-drives-a-dynamic-mesh.md) | 2026-12-21 | registration | F-1070 | A named motion drives a dynamic mesh | done; falling block and pistons equal their `six_dof` runs bit for bit | |
| [1259](../../docs/adr/1259-f1071-registration-a-rotating-frame-whose-speed-comes-from-a-motion.md) | 2026-12-21 | registration (3 addenda) | F-1071 | A rotating frame whose speed comes from a motion | done; fluid at rest in a spun-up annular cylinder stays at rest within `4.8e-5` of $\Omega R$ (limit `1e-3`) | |
| [1260](../../docs/adr/1260-f1072-registration-motion-history-and-outcomes.md) | 2026-12-21 | registration | F-1072 | The motion history and its outcomes | partial: an intermittent failure of `s4a` in the registered run | 1269 |
| [1263](../../docs/adr/1263-f1224-registration-a-turning-wall-on-the-shaft-of-a-solved-rotation.md) | 2026-12-21 | registration | F-1224 | A turning wall on the shaft of a solved rotation | done; balance speed within `1.7e-4` (limit `1e-3`) | |
| [1269](../../docs/adr/1269-f1072-registration-a-dead-solver-or-a-failed-probe.md) | 2026-12-21 | registration (diagnosis) | F-1072 | The intermittent failure of `s4a` | partial: `sys::pid_alive` read a failed query as a dead process, corrected; the test's own edit waits | |
| [1274](../../docs/adr/1274-f1067-registration-sub-iterated-coupling-of-a-solved-rotation.md) | 2026-12-21 | registration (2 amendments) | F-1067 | Sub-iterated coupling of a solved rotation | partial: the light rotor's decay missed on the sector | 1283 |
| [1283](../../docs/adr/1283-f1067-registration-adr-1274-checks-again-with-the-implicit-periodic-partner-and-sst.md) | 2026-12-22 | registration (re-run) | F-1067 | The same checks with the implicit periodic partner, and with SST | partial by its rule, done by the lead's note | |
| [1296](../../docs/adr/1296-f1211-registration-pre-stress-and-euler-stiffness-in-the-solid-speed-history.md) | 2026-12-22 | registration | F-1211 | Pre-stress and Euler stiffness in the solid speed history | done by its rule; settles to the static result within `3.2e-12` (limit `1e-8`) | |
| [1300](../../docs/adr/1300-f1074-registration-solid-case-reads-a-flow-runs-motion-history.md) | 2026-12-22 | registration (1 amendment) | F-1074 | The solid case reads a flow run's motion history | proposed partial: the schema rows are held; run 1 missed one row by a fault of the code | |

## Key numbers and limits

- **Set-up advice** (`docs/case-schema.md`, from ADR 1233): with symmetry planes at the ends set `solver.component_diagonal = "corrected"`, and keep $\nu\,\Delta t/h^2$ below about 10 with non-orthogonal correctors. With the default averaged diagonal ADR 1233's probe saw a torque of 2.69 times the closed form (one thin layer).
- **Balance speeds on the sliding rotor** (ADR 1233, annulus and sector): constant torque within `1.55e-2` and `1.58e-2`, table torque within `7.6e-3` and `7.7e-3`.
- **Inertia is that of the whole rotor**, also on a sector pair, whose fluid torque is multiplied by the number of sectors (`docs/case-schema.md`).
- **Hinged plate on a dynamic mesh** (ADR 1258): frequency within `4.1e-4` of the closed form (limit `0.02`) at a quarter of its added inertia.
- **A short run misleads the outcomes** (`docs/case-schema.md`): "a spin-up stopped before about a tenth of its time constant reads as a runaway".
- **Axis check of the solid history** (ADR 1300): an axis or origin off by more than `1e-6`, or pointing the other way, is refused as CP007.

## Contradictions

> [!warning] Contradiction — `inertia_from` in the flow case
> The gap of F-1068 in `docs/roadmap.json` says "the flow case has no motion key that takes inertia_from". `docs/case-schema.md` documents `[motions.<name>.inertia_from]`, ADR 1241 added the table, and ADR 1303 put its file inside the sandbox. The gap text is from ADR 1028 (2026-12-05) and is out of date on this point.

> [!warning] Contradiction — status of F-1073's missing terms
> The gap of F-1073 in `docs/roadmap.json` still lists "the centrifugal pre-stress K_sigma and the Euler stiffness term" and "the file form for F-1074" as not covered. ADR 1296 and ADR 1300 deliver both.

## Open questions

- Case keys for the implicit coupling (`motions.<n>.coupling`) and for the implicit periodic partner: both wait for the maintainer's word on an edit of `motions_connectors_f1069.rs` (ADR 1274, questions 1 and 2).
- The schema entry of `[transient.speed_history]` (ADR 1121 question 1, ADR 1300).
- A damper on a massless DOF stays refused (ADR 0950 Q1, answered (a) on 2026-11-30).
- Scoped by ADR 0941 and not started or not read in this slice: F-1077, F-1078, F-1081 to F-1086 (diagnostics, bladed rotor tools, spin-up validation, demonstration).

## Related

- [[sliding-mesh]], [[dynamic-mesh]], [[strong-fsi-coupling]], [[added-mass]], [[rotating-reference-frame]], [[rigid-body-dynamics-six-dof]]
- [[adr-thread-sliding-sst-bdf2-deforming-walls]], [[adr-thread-sliding-mesh-rotor-stator]], [[adr-thread-six-dof-fsi-cosimulation]], [[adr-thread-structural-rotordynamics]], [[adr-thread-moving-wall-loads-and-aerodamping]], [[adr-thread-fan01-rotating-solve]]
- [[doc-case-schema]], [[doc-dynamic-mesh]], [[roadmap-moving-meshes-rotors-and-coupling]]
