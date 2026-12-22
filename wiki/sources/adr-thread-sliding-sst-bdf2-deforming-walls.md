---
type: source
tags: [adr-thread, moving-mesh, sliding-mesh, turbulence, bdf2, deforming-mesh, rotor-stator]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: k-omega SST, BDF2 and deforming walls on the sliding mesh

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a, and [docs/dynamic-mesh.md](../../docs/dynamic-mesh.md) (summary: [[doc-dynamic-mesh]]).
**Kind:** ADR thread (registrations with result addenda and lead notes), 11 ADRs, 2026-11-30 to 2026-12-22.
**How read:** no ADR of this page was read in full. All 11 were read by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR.

What was added to the sliding rotor-stator step of [[adr-thread-sliding-mesh-rotor-stator]] in December 2026: a turbulence model, a second-order time scheme, and rotor walls that deform while the rotor turns. The three came from ADR 0931, which scoped "three solver gaps of a rotating turbine on an imported mesh". The motion that turns the rotor (prescribed or solved) is [[adr-thread-solved-motion-and-connectors]].

## Current state

What a **case file** can do and what only the **library** can do differ a lot here:

| Capability | Case file | Library |
|---|---|---|
| k-omega SST on a sliding annulus or sector pair | yes, `turbulence.model = "k_omega_sst"` with `piso` or `pimple` (ADR 1273) | yes |
| k-omega SST on the planar slider, any other turbulence model with sliding | refused | refused |
| BDF2 on the sliding step | refused at `solver.time_scheme` | `Simulation::set_sliding_time_scheme`, `SlidingJoin::set_bdf2` (ADR 1286) |
| Interface flux kept while the rotor is at rest | no key | `set_sliding_keep_interface_flux(true)`, `SlidingJoin::set_keep_interface_flux(true)` (ADR 1292) |
| Rotor walls that deform while the rotor turns, laminar | yes, `[dynamic_mesh.wall_displacement]` with `[mesh.sliding]` on a full annulus, generator or one declared pair (ADR 1294, 1297) | `motion_mesh::DeformingRotorJoin` (ADR 1290) |
| k-omega SST on a moving or deforming mesh | refused | `Simulation::set_dynamic_mesh_of` (ADR 1295) |
| k-omega SST on the turning rotor with deforming walls | refused | `DeformingRotorJoin::set_turbulence_closure(true)` (ADR 1295) |
| True seams of a sector at the new level for k and omega | no key | model option `periodic_partner = "new_level"`, default `lagged` (ADR 1302) |

- **SST on the sliding mesh (F-1046, partial).** The decaying free stream stays uniform to `5.8e-14` and equals the mesh at rest to `5.3e-15`; the k flux over the interface is conservative to `2.6e-16`. Both wall treatments use the velocity relative to the rotor wall, and the exact wall distance is renewed every step (ADR 1273). Missed: at zero speed the sliding run is not the frozen join, by up to `5.6e-3` in velocity (limit `1e-12`), in laminar runs too, because the step remaps the interface flux even when nothing has moved. The opt-in of ADR 1292 removes that difference; F-1046 itself still stands as partial in `docs/roadmap.json`.
- **The torque checks of ADR 1273 are weak evidence.** T1 held at `5.420e-5` N m against `5.442e-5`, "a weak pass" by the ADR's own words: the conforming mesh sequence "is not in its asymptotic range", and the checks "do not show a converged torque". After 3 s the sliding torque differs from the conforming one by 2.6 % (wall functions) and 1.1 % (low-Re); the cause was not looked for.
- **BDF2 on the sliding mesh (F-1047, partial).** Halving the step divides the time error of a laminar rotor by 3.94 (limit 3.5), Euler's by 2.32. The first step is an Euler step. The case key stays refused because an existing test, `sliding_case_f303.rs:672`, expects the refusal, "and its edit is the maintainer's" (ADR 1286).
- **BDF2 with SST keeps a uniform decaying k and omega uniform (F-1262): done once the hosted gate passes** (lead note in ADR 1304; `docs/roadmap.json` does not show it yet). ADR 1286 had taken the sources over $(1 + r) V_0 - r V_{00}$, which is exact only for a quantity linear in time and left `2.98e-10`; each cell now also gets $-r (V_0 - V_{00})(q_1 - (1 + r) q_0 + r q_{00})/\Delta t$, and the sector stays uniform to `1.3e-14`.
- **Rotor at rest (F-1251, done).** With the opt-in a rotor at 0 rad/s equals the frozen join to `6.4e-14`. The price is a pressure pulse in the first turning step after a rest: `6.8e-3` of the largest pressure at $\Delta t$ = 0.005 and `1.4e-2` at 0.0025. It grows as $1/\Delta t$.
- **Deforming rotor walls, library (F-1043, done; lead note in ADR 1291).** The displacement $\mathbf{d}(\mathbf{X}, t)$ is given in the rotor frame, so a rotor point is at $\mathbf{O} + R(\theta)(\mathbf{X} - \mathbf{O} + \mathbf{d})$. A uniform flow stays uniform to `1.0e-14`; the breathing cylinder gives $u_r = a \dot a / r$ within `8.6e-3` of the largest wall speed (limit `2e-2`), with and without rotation.
- **Deforming rotor walls, case file (F-1044): done by the lead note in ADR 1297.** `docs/roadmap.json` still lists it as partial with the gap that ADR 1297 closes (see "Contradictions").
- **SST on a deforming mesh (F-1048, partial).** Free stream uniform to `1.9e-15` under four deformations and to `6.0e-14` under the composed motion (limit `1e-10`). The case file still refuses the combination: lifting the refusal breaks the seed row `dm_turbulence` of `feature_registry_f1111.rs`, "which is the maintainer's to edit" (ADR 1295).
- **True seams at the new level (F-1252, partial by ADR 1302's own rule; the roadmap file still says todo).** Without the option a sector with 2 outer iterations is non-uniform by `2.0e-4`; with it `1.3e-14`. The two rows it missed were BDF2 on the sliding sector, and ADR 1304 reports both met.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0931](../../docs/adr/0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md) | 2026-11-30 | scoping record | F-1038 to F-1049 | Three solver gaps of a rotating turbine: shell layups in the solid case, rotation with deforming walls, turbulence on sliding meshes | twelve items entered; library first, then the case file, then validation | |
| [1273](../../docs/adr/1273-f1046-registration-sst-on-the-sliding-mesh.md) | 2026-12-21 | registration | F-1046 | k-omega SST on the sliding annulus and sector pairs | partial: Z1 to Z4 (zero speed against the frozen join) missed, `1.2e-3` to `5.6e-3` in velocity | 1292 (the remedy), 1302 (the seams) |
| [1286](../../docs/adr/1286-f1047-registration-bdf2-on-the-sliding-mesh.md) | 2026-12-22 | registration (2 amendments) | F-1047 | BDF2 on the sliding step | partial: I3 (restart after a stopped SST step) missed and the sector was not measured in the registered run; both hold after amendment 1; no case key | 1304 (D6, the source volume) |
| [1290](../../docs/adr/1290-f1043-registration-sliding-rotor-with-deforming-walls.md) | 2026-12-22 | registration | F-1043 | A sliding rotor whose walls deform | partial by its rule: T1 missed by the clock of the test (pressure `2.8e-12` against `1e-12`) | 1291 |
| [1291](../../docs/adr/1291-f1043-registration-zero-turn-step-explained-and-adr-1290-checks-run-again.md) | 2026-12-22 | registration (re-run and diagnosis) | F-1043 | The step at zero turn explained; a rotor that stops and starts | every row of ADR 1290 met unamended; F-1043 done by the lead's note | |
| [1292](../../docs/adr/1292-f1251-registration-sliding-step-keeps-the-interface-flux-at-rest.md) | 2026-12-22 | registration | F-1251 | A sliding step that keeps the interface flux at rest | done by the lead's note; one row beyond the acceptance missed by its set-up | |
| [1294](../../docs/adr/1294-f1044-registration-sliding-and-deforming-rotor-in-one-case.md) | 2026-12-22 | registration (3 amendments) | F-1044 | Rotation and wall deformation in one case file | proposed done, set to partial by the lead: generator and import differ by `1.2e-5` with an axial wave | 1297 |
| [1295](../../docs/adr/1295-f1048-registration-sst-on-the-deforming-mesh-and-rotor.md) | 2026-12-22 | registration (2 amendments) | F-1048 | SST on the deforming mesh and on the deforming rotor | partial: three api tests stopped before any step in the registered run; case file refused | |
| [1297](../../docs/adr/1297-f1044-registration-a-run-that-does-not-depend-on-the-mesh-numbering.md) | 2026-12-22 | registration | F-1044 | A run that does not depend on the mesh numbering | done: every row in one run without an amendment; generator and import agree to `1.4e-13` | |
| [1302](../../docs/adr/1302-f1252-registration-k-and-omega-with-the-true-seams-at-the-new-level.md) | 2026-12-22 | registration | F-1252 | k and omega with the true seams at the new level | partial by its rule: BDF2 on the sliding sector `2.98e-10` against `1e-10` | 1304 (the two rows) |
| [1304](../../docs/adr/1304-f1262-registration-bdf2-sliding-uniform-decay.md) | 2026-12-22 | registration (2 amendments) | F-1262 | BDF2 sliding keeps a uniform decay uniform | done once the hosted gate passes (lead note); row V (variable steps) held only after amendment 2 | |

## Key numbers and limits

- **What the sliding step does to the Rhie-Chow defect** (ADR 1291). `step_sliding` gives interface faces no old Rhie-Chow defect, because they are new faces. One step of it against the deforming-mesh step from the same state differs by `1.9e-4` in velocity and `4e-3` to `8e-3` in pressure. The difference falls with the mesh (orders 2.2 and 2.5 at a fixed step), but its pressure part grows as $1/\Delta t$ on a given mesh. `docs/dynamic-mesh.md`: "Do not read a load from that one step."
- **Mass through the interface with a deforming wall** needs a converged non-orthogonal correction: `5e-8` of the wall flux with two correctors, `1e-13` with six (ADR 1291). The case file can also use two with `[mesh.sliding.pressure] conservative_non_orth_flux = true`.
- **Mesh numbering** (ADR 1297). Two things made a run depend on it: the diagonal along which a swept quad is cut, and an exact test for zero on `symmetry` planes that dropped the non-orthogonal diffusion when a face normal was off its axis by a rounding unit. The second was the one that separated generator and import. A case with `[dynamic_mesh.wall_displacement]` always takes both corrections; every other path keeps its bits.
- **Thin layers between symmetry planes** need `solver.component_diagonal = "corrected"`: on one layer of thickness 0.1 the default is off by 4 % of the wall speed for the breathing cylinder, the corrected form by 0.9 % ([[doc-dynamic-mesh]]; see [[component-diagonal]]).
- **Frozen wall distance** (ADR 1295, recorded, no limit): wrong by up to 0.141 m in a channel 1 m high, it changed the moving wall's force by only `5e-5`. The ADR calls this "one short run and no licence to freeze it". Renewing it takes 16 % of a step on 2112 cells, and the share grows with the mesh.
- **Refused with deforming rotor walls:** sector and planar pairs, BDF2, a turbulence model (except the library opt-in), a solved rotation, the fractional step, turning walls at rest, shaft walls, a radial inlet (ADR 1290, ADR 1294).
- **Refused with sliding BDF2:** the planar slider, turning and shaft walls, a radial inlet, an `angle_expression` (ADR 1286).
- **Refused with SST on a moving mesh:** BDF2, six-DOF bodies and solved motions (their load would leave out the turbulent shear), layering, remeshing, other models (ADR 1295).

## Contradictions

> [!warning] Contradiction — cause of the import difference in ADR 1294
> ADR 1294's amendment 2 and the lead's first note name `swept_volumes_about` (the cut of the swept quad) as the cause of the `1.2e-5` between generator and import. ADR 1297 measured it: with the cut independent of the numbers the row misses by the same `1.2e-5`; the cause is the test for zero on a `symmetry` plane. ADR 1294 carries a correction at its end. ADR 1297 holds.

> [!warning] Contradiction — F-1044 in the roadmap file
> `docs/roadmap.json` at d9f1af34a has F-1044 partial, with the gap "ADR 1297 has the correction". The lead's note at the end of ADR 1297 says "F-1044 is **done**". The note is newer than the roadmap entry.

## Open questions

- May the entry of `sliding_case_f303.rs:672` that expects `bdf2` to be refused be taken out, so that the case key can select BDF2 (ADR 1286; recommendation yes)?
- May the case file run `k_omega_sst` with `[dynamic_mesh]` (ADR 1295; recommendation: the seed row takes `k_epsilon` instead)?
- A case key `turbulence.periodic_seam.partner` for the option of ADR 1302 (recommendation yes, additive).
- Proposed follow-ups without a number in these ADRs: a case key for the kept interface flux, and the old defect carried over by overlap so that the pulse at a start no longer grows (ADR 1292); numbering-independent defaults on every path (ADR 1297).
- **Divergence found by ADR 1304 and not explained there:** with $\nu_t$ = 0.5 a uniform flow on the turning annulus diverges at steps of 0.0075, with Euler and BDF2. The lead's note gives it F-1269 and ADR 1311, which is not in the tree at d9f1af34a.
- Validation of a turbulent rotor-stator flow against a published moment coefficient is F-1049 (todo), and a structure that moves the walls of a turning rotor is F-1045 (todo).

## Related

- [[sliding-mesh]], [[dynamic-mesh]], [[two-equation-turbulence-models]], [[wall-distance]], [[geometric-conservation-law]], [[component-diagonal]]
- [[adr-thread-sliding-mesh-rotor-stator]], [[adr-thread-solved-motion-and-connectors]], [[adr-thread-moving-wall-loads-and-aerodamping]], [[adr-thread-coupled-periodic-faces]], [[adr-thread-transient-rans]], [[adr-thread-early-turbulence]], [[adr-thread-fan01-rotating-solve]]
- [[doc-dynamic-mesh]], [[roadmap-moving-meshes-rotors-and-coupling]]
