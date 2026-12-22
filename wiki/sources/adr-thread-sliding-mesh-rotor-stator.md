---
type: source
tags: [adr-thread, moving-mesh, sliding-mesh, rotor-stator, periodic, case-tree]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# ADR thread: sliding (rotor-stator) interface, library to case tree

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a (the first 12 were read at 2e94e5ef and have not changed since).
**Kind:** ADR thread (registrations with result addenda), 21 ADRs, 2026-11-07 to 2026-12-22.
**How read:** the 9 ADRs added on 2026-12-22 (1035, 1111, 1114, 1122, 1123, 1154, 1155, 1231, 1262) were read by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR. How fully the first 12 were read at 2e94e5ef is not recorded. Of ADRs 1048 and 1050, added on 2026-12-22, the result sections, amendments and addenda were read in full and the designs by a script-made digest only.

The transient rotor-stator path of rcfd: a rotor block turned against a stator block across a cylinder, the non-conformal interface rebuilt every step (F-250), its periodic sector and planar forms (F-304, F-704), the case-tree wiring of the full annulus (F-303) and the sector (F-711), and the defects found on the way (node coincidences F-710, F-720, F-721, F-724, F-730; symmetry planes F-712; sector against full annulus F-725). The follow-up on the solver's coupled periodic faces is [[adr-thread-coupled-periodic-faces]]. See [[sliding-mesh]].

## Current state

- **Sliding solves run from a case file.** F-303 (ADR 0637): the optional table `[mesh.sliding]` (`angular_velocity`, `rotor_walls = "rotating" | "rest"`) on `mesh.generator = "annulus_3d_cylindrical_interface"` runs from `rcfd run`; c1 is met ("the rotor turning 6 pitches and the interface rebuilt each step (36 topology changes), and the binary's numbers equal the in-process run's bits"), c2 is met (optional table, no hash-table or golden edit) and c3 is met by NA1c at `6.8e-4` of `U0`. F-711 (ADR 0646, **done**): the same table on the new generator `annulus_3d_sector_cylindrical_interface` turns a rotor sector past one pitch through `mesh_turned`, checked against the full-annulus tree run.
- **F-303 is partial by the rule only.** ADR 0637 decision: "NA2c (a negative control's threshold) and U1c missed: partial". The roadmap gap names the one miss left: NA2c reads `3.2e-2` against its registered threshold `5e-2`; U1c (coincidences) is met since F-710 and the symmetry-plane miss since F-712 (ADR 0650). ADR 0637 Q6 recommends done ("the acceptance's three clauses being met (NA1c sees the mesh flux by a factor 48)"), for the lead to confirm.
- **Limits of the tree path** (ADR 0637 "Limits", ADR 0646 "Limits"): one rotor, ~~axis `z` through the origin~~ (any axis on a named pair, F-1209, ADR 1262), ~~constant angular velocity~~ (a named motion, prescribed or solved, [[adr-thread-solved-motion-and-connectors]]); ~~"no turbulence, energy, scalars, sources, body force, BDF2"~~ (k-omega SST runs on the annulus and the sector since ADR 1273; BDF2 is a library call since ADR 1286 and still refused in a case; [[adr-thread-sliding-sst-bdf2-deforming-walls]]); expression boundary values refused; "no restart"; not the compressible solver; no parallel runs; forward rotation only on the sector (ADR 0634 Q6); sector pitch below 180 deg, both blocks of one pitch; the first-order interface interpolation of ADR 0109 unchanged. ~~The planar slider has no tree key (F-729, todo).~~ The planar slider is in the case tree (F-729 done, ADR 1035).
- **Coincidences:** at a whole rotor pitch the interface graph falls into parts. Full annulus: fixed in `sliding_step` since F-710 (ADR 0638, done). Sector: the base periodic step keeps a uniform flow (F-720, done) but leaves a latent part-mean defect for flows without the parts' symmetry (ADR 0640 N1, `4e-4` to `1e-3`); the coupled step `periodic_sliding_step_coupled` (F-721, opt-in) fixes it, and in the tree it is the opt-in `[mesh.sliding.coincidences] coupled = true` (F-730, ADR 0654, done). F-724 (ADR 0659, partial) adds the opt-in threshold rule `PartCoupling::FluxScale`.
- **Defaults held by the maintainer.** "Answers of the maintainer (2026-11-18)" in ADR 0641: making the coupled path the default of `periodic_sliding_step` is "Held. The default change is not approved now: it would move existing results and waits until the fan path needs it"; ADR 0659 Q4 and Q5 (F-724) are "held with this one".
- **Sector against full annulus:** F-725 (ADR 0661, partial): within `1.981e-2 U_in` (limit `3e-2`) over 400 steps with a non-axisymmetric inlet; the difference is "the lagged partner value of the momentum equation on the coupled faces", which opened F-743 and F-744 ([[adr-thread-coupled-periodic-faces]]).

### Added in December 2026

- **Planar slider from a case** (F-729 done, ADR 1035): `[mesh.sliding.planar]` with `slide_velocity` and `stator_nx` on `box_2d` with `periodic_x`; uniform flow to `1.2e-14`, Couette flow to `9.8e-15`, porous-plate flow to `1.35e-4`.
- **Imported meshes** (F-1030 done, ADR 1111; F-1031 partial, ADR 1114): `[mesh.interfaces.<name>]` declares the rotor and stator patches of a mesh file and joins them frozen; `mesh.sliding.interface = "<name>"` turns that pair. ADR 1114 is partial because R1 missed through a defective matcher in the check.
- **Sector on a declared pair** (F-1092 partial, ADR 1231): the same two tables with rotational `[mesh.periodic_pairs]`, no new key; bit for bit the generator's run over 220 steps; S2 is a defect of the comparison.
- **Any axis** (F-1209 done, ADR 1262): the turned case agrees with the z case to `9.8e-14` in velocity and `2.3e-11` in pressure with PIMPLE outer iterations and `component_diagonal = "corrected"`. Under the solver keys of the earlier check the two differ by `6.5e-2`, because the averaged diagonal is not invariant under rotation.
- **Interface mass** (F-250 partial, ADR 1122): the opt-in `conservative_non_orth_flux` brings it from `1.51e-10` to `3.5e-15` with two correctors. R1b is still missed, `5.03e-4` against `2.15e-5`. In a case: `[mesh.sliding.pressure] conservative_non_orth_flux`, `turning_walls` (F-1199 done by the maintainer's answer, ADR 1154), interface mass `8.3e-17`, continuity `3.6e-13` against `2.2e-9` without it.
- **A check that sees the rotor mesh flux** (ADR 1123, answering ADR 0216 Q7): the largest swirl of a swirl-free inflow is `6.2e-4 U_in`, and `2.2e-1` when the mesh flux is dropped. In a case it is the report `swirl_max` with `[reports.<name>.swirl] zone` and the inlet `[mesh.sliding.radial_inlet]` (F-1203 partial, ADR 1155: swirl `1.64e-3`; its control W2 read `5.79e-2` against `1e-1`).

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0216](../../docs/adr/0216-f250-registration-sliding-interface-on-a-cylinder.md) | 2026-11-07 | registration (hub) | F-250 | Sliding non-conformal interface on a cylinder, in the library (`rcfd_mesh::sliding`, `sliding_step`, `step_sliding`) | partial; S1 interface mass `1.51e-10` against `1e-10` with two non-orthogonal correctors (`3.00e-15` with six), S3 continuity `1.78e-9` against `1e-9`, R1b missed; torques T1 to T3 met; Q1 (tree) and Q7 (a check that sees the rotor mesh flux) open | tree: 0637 |
| [0629](../../docs/adr/0629-f304-registration-planar-and-sector-sliding-interfaces.md) | 2026-11-16 | registration | F-304 | Planar and sector sliding with periodic seams kept by the join | done in the library, limit one period of offset; Q4 (orthogonal-only coupling of wrap faces) left open | 0634 (beyond one period) |
| [0634](../../docs/adr/0634-f704-registration-sliding-beyond-one-period-re-imaging-of-the-rotor.md) | 2026-11-16 | registration | F-704 | Sector and planar sliding beyond one period (re-imaging of the rotor) | proposed done (by the amended rule; partial as first registered, Q5); roadmap partial | tree: 0646 |
| [0637](../../docs/adr/0637-f303-registration-sliding-interface-in-the-case-tree.md) | 2026-11-16 | registration (hub) | F-303 | Full-annulus sliding interface in the case tree, loop and a non-axisymmetric check | partial; NA1c `6.8e-4` of `U0` met, control `3.2e-2` (48 times larger) under its own threshold `5e-2`; U1c `2e-4` at coincidences (later F-710); symmetry planes `2.4e-2` (later F-712) | |
| [0638](../../docs/adr/0638-f710-registration-sliding-interface-at-coinciding-nodes.md) | 2026-11-16 | registration | F-710 | Uniform flow at coinciding nodes on the full annulus | done; 24 parts at a whole pitch, old-flux divergence `2.1e-3` diagnosed; since then `6.0e-15` | |
| [0640](../../docs/adr/0640-f720-registration-periodic-sliding-at-coinciding-nodes.md) | 2026-11-16 | registration | F-720 | Periodic sliding at coinciding nodes | done, no fix needed for a uniform flow (`5.8e-15`); latent N1 defect `4e-4` to `1e-3` named | 0641 |
| [0641](../../docs/adr/0641-f721-registration-periodic-sliding-at-coinciding-nodes-without-the-parts-symmetry.md) | 2026-11-16 | registration | F-721 | Coincidences for flows without the parts' symmetry | partial; opt-in `periodic_sliding_step_coupled`; F1 `3.49e-2 U_in` against `3e-2` (start transient at the rotor seam); default held 2026-11-18 | 0659, 0661 |
| [0646](../../docs/adr/0646-f711-registration-periodic-sector-sliding-in-the-case-tree.md) | 2026-11-16 | registration (hub) | F-711 | Periodic sector sliding in the case tree, sector generator, sector against full annulus | done; within `1.15e-2 U0` and `1.01e-2 Omega r_in` of the full annulus over 2.1 pitches | |
| [0650](../../docs/adr/0650-f712-registration-symmetry-planes-and-a-uniform-in-plane-flow-on-the-annulus-interface-pair.md) | 2026-11-16 | registration (diagnosis) | F-712 | Symmetry planes and a uniform in-plane flow on the annulus pair | partial; cause the averaged component diagonal (spurious drag $k = 4\nu / (3 l_z^2) = 13.3\ \mathrm{s}^{-1}$); `corrected` keeps `7.9e-15` through `[mesh.sliding]`; default flip is the maintainer's | |
| [0654](../../docs/adr/0654-f730-registration-sector-sliding-in-the-tree-at-node-coincidences.md) | 2026-11-16 | registration | F-730 | Sector sliding in the tree at node coincidences | done; `[mesh.sliding.coincidences] coupled = true`; residual `1.0e-13` (base `1.4e-4`); within `1.25e-2 U0` of the annulus | |
| [0659](../../docs/adr/0659-f724-registration-threshold-scale-of-the-coupled-interface-solves.md) | 2026-11-16 | registration (2 addenda) | F-724 | Threshold scale of the coupled interface solves | partial; opt-in `FluxScale`; Q4 (periodic default) and Q5 (`sliding_step` default) need the maintainer, held 2026-11-18 | |
| [0661](../../docs/adr/0661-f725-registration-sector-against-full-annulus-with-a-non-axisymmetric-inlet.md) | 2026-11-16 | registration (diagnosis) | F-725 | Sector against full annulus with a non-axisymmetric inlet | partial; G1 `1.981e-2 U_in` met (limit `3e-2`); c3 undecided ($q = 0.302$, lag $l = 1.017$) | 0664, 0667 |
| [1035](../../docs/adr/1035-f729-registration-planar-periodic-sliding-in-the-case-tree.md) | 2026-12-05 | registration | F-729 | The planar slider in the case tree | done | |
| [1048](../../docs/adr/1048-f1147-registration-planar-pair-in-the-mesh-tools.md) | 2026-12-05 | registration | F-1147 | The planar pair in preview, refinement, mesh facts and the catalogue | partial: D2 met only after amendment 1 (a missing `rcfd-runner` program) | 1050 |
| [1050](../../docs/adr/1050-f1147-registration-adr-1048-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1147 | ADR 1048 without an amendment | done |  |
| [1111](../../docs/adr/1111-f1030-registration-mesh-interfaces-frozen-join-by-case-key.md) | 2026-12-16 | registration | F-1030 | Declared rotor-stator interfaces on a mesh file, frozen join | done; 70 degree refusal | |
| [1114](../../docs/adr/1114-f1031-registration-sliding-on-a-named-interface-pair.md) | 2026-12-16 | registration | F-1031 | `[mesh.sliding]` on a declared interface | partial; R1 missed by a defective matcher | 1231, 1262 |
| [1122](../../docs/adr/1122-f250-registration-sliding-known-misses-two-correctors-and-the-static-wall.md) | 2026-12-16 | registration | F-250 | Conservative non-orthogonal flux on the sliding interface | partial; mass `3.5e-15` met, R1b `5.03e-4` against `2.15e-5` | 1154 (tree) |
| [1123](../../docs/adr/1123-f250-registration-planar-sliding-and-a-swirl-check-that-sees-the-rotor-mesh-flux.md) | 2026-12-16 | registration | F-250 | A swirl check that sees the rotor mesh flux | `6.2e-4 U_in`; `2.2e-1` with the flux dropped | 1155 (tree) |
| [1154](../../docs/adr/1154-f1199-registration-sliding-pressure-keys.md) | 2026-12-16 | registration | F-1199 | The conservative flux and turning walls as case keys | done by the maintainer's answer | |
| [1155](../../docs/adr/1155-f1203-registration-swirl-report-and-radial-through-flow-in-the-case-tree.md) | 2026-12-16 | registration | F-1203 | The swirl report and the radial inlet as case keys | partial; W2 `5.79e-2` against `1e-1` | |
| [1231](../../docs/adr/1231-f1092-registration-sector-sliding-on-a-named-interface-pair.md) | 2026-12-16 | registration | F-1092 | A sector on a declared pair | partial; 220 steps bit for bit; S2 a defect of the comparison | |
| [1262](../../docs/adr/1262-f1209-registration-sliding-about-a-turned-axis.md) | 2026-12-21 | registration | F-1209 | A sliding rotor on any axis | done | |

## Key numbers and limits

- ADR 0216 acceptance results (rows "S1 (acceptance A1)", "R1", "T1" to "T3"): interface mass `1.51e-10` against `<= 1e-10` (missed), `3.00e-15` with six correctors (SF6, met); R1 `5.939e-4` against `8.902e-4`; rotor wall torque `+1.410e-2`, stator `-1.344e-2`, through the interface `-1.033e-3`, each against `<= 2e-2`.
- ADR 0637 NA1c (the $m = 2$ vortical field, every wall at rest, sliding run against the static join after whole pitches): `6.8e-4` of `U0`; with the rotor mesh flux dropped `3.2e-2`. Uniform flow without coincidences (U1d) `7e-15`; at coincidences `2e-4` (before F-710).
- ADR 0637 D3: a step whose interface non-orthogonality exceeds 70 deg (ADR 0112's measure) stops the run with a located message (`mesh.sliding`). New monitors with the table: `sliding_angle`, `sliding_interface_flux`, `sliding_gcl`, `sliding_non_orthogonality`.
- ADR 0646: uniform axial flow `2.4e-14` through both re-imaging steps; sector rms against the annulus `3.5e-4` and `1.3e-4` at the end; leaving the rotor vectors in the old image raises the differences to `7.8e-2` and `0.46`.
- ADR 0654: base sector at coincidences leaves `1.4e-4` (at least `6.9e-3` of the speed) in the remapped flux; the coupling changes the velocity by about `1e-3 U0`.
- ADR 0650: default step 1 deviation `2.3588e-2` in a wall cell; `corrected` on the frozen join `7.8e-16`; flipping the default moves only the `packed_bed` row of `baseline_hashes` ("the other 12 rows unchanged").
- ADR 0661: G2 rms at step 400 `8.65e-3` (limit `1.5e-2`); ADR 0641's start reproduced `3.494135e-2`.

## Open questions

- ADR 0637 Q6: F-303 done or partial (recommendation done, the lead's to confirm).
- ADR 0634 Q5: F-704 done with the amended controls or partial (the lead's).
- ADR 0650 Q1: `corrected` component diagonal as the default (recommendation (c), guarded transient split; follow-up "Corrected component diagonal as the default").
- ADR 0659 Q4, Q5 and ADR 0641 Q1: coupled / `FluxScale` defaults; held on 2026-11-18 "until the fan path needs it".
- ADR 0646 Q6, ADR 0654 Q6: the Studio preview counts the sector generator's cells as unknown.
- ~~ADR 0646 Q4: planar sliding in the tree (F-729, todo).~~ Done by ADR 1035.
- F-250's R1b (ADR 1122) and F-1203's control W2 (ADR 1155) are still missed; ADR 1114's R1 needs a run with a corrected matcher.
- ADR 0661 question 1: c3's reading (accept the decomposition and record done, or keep partial).
- ADR 1050 question 1: F-729 in the `sliding` entry of the [[adr-thread-feature-registry]].

## Related

- [[sliding-mesh]], [[dynamic-mesh]], [[mrf]], [[fan-01]], [[component-diagonal]], [[piso]]
- [[adr-thread-coupled-periodic-faces]], [[adr-thread-fan01-rotating-solve]]
- What was added on top: [[adr-thread-sliding-sst-bdf2-deforming-walls]], [[adr-thread-solved-motion-and-connectors]], [[adr-thread-moving-wall-loads-and-aerodamping]]
- [[roadmap-moving-meshes-rotors-and-coupling]]
- [[doc-dynamic-mesh]], [[doc-readme]], [[doc-roadmap-overview]]
