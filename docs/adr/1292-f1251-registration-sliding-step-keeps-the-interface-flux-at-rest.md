# ADR 1292: F-1251 registration: a sliding step that keeps the interface flux where the rotor has not turned

Status: **REGISTERED 2026-12-22, written before any code of F-1251 and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1251-keep-interface-flux.md` ([the brief](briefs/f1251-keep-interface-flux.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1251-keep-interface-flux` at 1a2b3a407.
Scratch folder `E:/projects/cfd/w49i-work/f1251-keep-interface-flux-scratch`.

Size (agent): done; 0; 0; 0; 400000

## Why

At zero speed a `[mesh.sliding]` run is not the frozen join: Z1 to Z4 of
[ADR 1273](1273-f1046-registration-sst-on-the-sliding-mesh.md) missed by up to `5.6e-3` in velocity.
[ADR 1291](1291-f1043-registration-zero-turn-step-explained-and-adr-1290-checks-run-again.md) found the term: `remap_flux` interpolates
the old flux on every interface face and gives it no old Rhie-Chow defect, also when the face is still there.

## What was read

The brief, the rules; ADR 1273 and 1291 whole; of ADR 0637 and 0646 the set-ups, tables, amendments and results; ADR 0216 amendment
2 (b) and its reading of A1; `docs/process/tolerances.md`. Code: `sliding.rs`, `sliding_periodic.rs` (remap, step data),
`pimple/moving.rs`, `pimple/sliding_bdf2.rs`, `motion_mesh.rs` (`SlidingJoin`), `motion_mesh/deforming.rs`, `motion_coupling.rs`,
`sim/sliding.rs`; the tests of F-303, F-711, F-1046, F-1047. Nothing was run.

**Correctors.** ADR 0216 asks for six non-orthogonal correctors where the flux through the interface or the continuity is checked: the
last explicit non-orthogonal term otherwise leaves a divergence (`4.8e-8` with two, ADR 1291). ADR 0637 and ADR 0646 and ADR 1273 use six
already. Every run here uses six.

## Design

**D1. What did not change.** An interface face joins a rotor cell and a stator cell. When the rotor turns, every rotor cell moves
against its stator neighbour, so every interface face changes, also one whose outline stays. When the rotor does not turn, none
does. So the rule is one for the whole step: the join did not change when the turn from the old mesh to the new is at most `1e-14` rad
(rounding), the image is the same, and every face has the same owner and neighbour. The small turn lets a solved rotor of a huge
inertia count as at rest; a rotor that creeps below it keeps its flux until a face changes, which is right, since its mesh flux is
still the exact one.

**D2. What is kept.** On such a step the faces of the two meshes are the same, one by one. The old flux is the solver's flux on every
face, and the old defect is `phi_old - interp(u_old) . S` on every internal face, as `step_ale_with_walls` has them. Nothing is projected:
the old flux is already the solver's own. On every other step the data are today's, bit for bit.

**D3. Where.** `SlidingStep::keep_interface_flux` and `PeriodicSlidingStep::keep_interface_flux` replace the two arrays in data built by
`sliding_step` and its relatives; those functions are not touched. `SlidingJoin::set_keep_interface_flux(true)` calls them in every
`step_data`; `Simulation::set_sliding_keep_interface_flux(true)` reaches the join of a case. Off by default.

**D4. By name.**

| With the opt-in | Decision |
| --- | --- |
| BDF2 (F-1047) | supported: on a step at rest the oldest flux and its defect are kept too, as the step before had them. After a turning step the oldest interface defect is not known and stays zero, as today. Checked by H |
| k-omega SST (F-1046) | supported, checked by Z. SST together with BDF2 is measured, not claimed |
| solved rotation, explicit and sub-iterated (F-1067) | supported: each trial decides from its own angle. Checked by S |
| `DeformingRotorJoin` (F-1043) | accepted through its join. Its step at rest stays the deforming-mesh step (D4 of ADR 1290): taking it away would change its bits for no gain. That the kept sliding step could replace it is checked by D |
| planar slider in the case tree | refused: it has a loop of its own |
| `solver.rhie_chow.step_consistent`, the fractional step, `coupled_ddt_correction` | refused at the step (and the first two in the setter): the sliding step leaves each of them out, so it would not be the frozen step |
| a case key | not made. The table of keys, the case schema page and the Studio inventory would each get a row; as for BDF2 (ADR 1286) the library comes first. Proposed as a follow-up |

**D5. A rotor that turns.** Nothing is kept on a turning step, so the first step after a rest drops the defect the rest has built up.
Without the opt-in no sliding step builds one, and there is no pulse of this kind; **with it a start from rest has one**, of a size that
grows as `1/dt` (ADR 1291). P measures it. A later remedy could carry the defect over: divided by the face area it is a normal velocity on
the cylinder, so a new face could take the area-weighted mean over the old faces it overlaps, without changing the projected flux
or the continuity. Whether that is stable over many turning steps would have to be shown; it is not part of this item.

## Set-ups

- **Z1 to Z4**: ADR 1273's, as in `sliding_sst_f1046.rs`: 10 steps at 0 rad/s against the run without the table. **ZL1 to ZL4**: the
  same without `[turbulence]`, `piso` against `piso`.
- **UTc, UTd, NAc** of ADR 0637 (40, 40, 48 steps) and **US, FS** of ADR 0646 (440 steps each), with the opt-in on.
- **RU, RS, RA, RF**: UTd, US, NAc and FS with `dt = 0.005` and a prescribed motion that slows from 2 rad/s to rest at 0.2 s, rests to 0.4 s
  and is at 2 rad/s again at 0.6 s: the angle `0.2 - 5 max(0, 0.2 - t)^2 + 5 max(0, t - 0.4)^2`; 120 steps.
- **H**: the library pair of ADR 0216 (annulus 144 x 8 and 120 x 8) and the 60 degree sector (24 x 8 and 20 x 8), joined at
  0.0123 rad, where the sector has wrap pairs; `nu = 0.1`, a vortical field, a pressure outlet at the outer wall, 10 steps of 0.005, held by
  `SlidingJoin`, against `PimpleSolver::step` on that mesh; Euler and BDF2.
- **S**: ZL1 and ZL3 with a solved rotor of inertia `1e200` from rest, sub-iterated (fixed factor 1, cap 20), against the run without
  the table.
- **D**: ADR 1290's wavy wall on the annulus at 0.0123 rad. DR: a displacement that is zero to 0.05 s, moves, and is zero again from
  0.15 s, 40 steps of `DeformingRotorJoin` with the opt-in, against `move_mesh` and `step_ale_with_walls`. DS: one step of
  `deforming_sliding_step` at zero turn with the flux kept, from the state at 0.05 s, against the same reference.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| Z | Z1 to Z4: velocity, k, omega, nu_t as ADR 1273; and pressure over its largest value | `<= 1e-12` each | acceptance | 0 | exact | code verification |
| ZL | ZL1 to ZL4: velocity, pressure | `<= 1e-12` each | acceptance | 0 | exact | code verification |
| U1 | UTc, UTd, US, RU, RS, every step: velocity, pressure less its mean | `<= 1e-10` each | acceptance; ADR 0637 U1, ADR 0646 U1s | 1e-13 | 1e3 | code verification |
| U2 | all nine runs, every step: `sliding_gcl` | `<= 1e-12` | acceptance; ADR 0637 U2, M1, ADR 0646 U2s, M1 | 1e-14 | 100 | code verification |
| U3 | the same: `continuity` | `<= 1e-9` | the same | 4e-12 | 250 | code verification |
| U4 | the same: `abs(sliding_interface_flux)` over the speed and the interface area | `<= 1e-10` | acceptance; ADR 0637 M1, ADR 0646 U2s, M1 | 1e-15 | 1e5 | code verification |
| X0 | the same: `sliding_non_orthogonality` | `<= 70 deg` | ADR 0637 X0, ADR 0646 X0 | 49 | 1.4 | code verification |
| T | NAc (48 steps) and FS (220 steps, one re-imaging) with the opt-in against without: velocity, pressure, flux | equal bits | D2 | equal | exact | code verification |
| H | H, Euler and BDF2, both pairs: velocity, pressure; `keep` reported on every step | `<= 1e-12` each | acceptance ("equal the frozen join"); tolerances row 2 | 1e-14 | 100 | code verification |
| S | S, both pairs: velocity, pressure; at least 2 iterations | `<= 1e-12` each | the brief; tolerances row 2 | 1e-14 | 100 | code verification |
| S2 | a solved rotor of inertia 0.1 from 1 rad/s, sub-iterated, 5 steps, with the opt-in against without | equal bits | D2 | equal | exact | code verification |
| DR | DR: velocity, pressure, every step | `<= 1e-12` each | ADR 1290 T1 | 1e-14 | 100 | code verification |
| DS | DS: velocity, pressure | `<= 1e-12` each | ADR 1291 J1 | 6e-15 | 160 | code verification |
| E | refusals: the planar slider, a case without the table, `rhie_chow.step_consistent`, the fractional step, `coupled_ddt_correction`, each named; the run unchanged after a refused setter | as stated | D4 | as stated | exact | code verification |
| P | RA with and without the opt-in, `dt` 0.005 and 0.0025: the difference at the first step at rest, the last, and the first turning again; the change of the pressure over that step in both runs | recorded | the brief | none | none | code verification |
| P2 | Z1 with BDF2 on both sides | recorded | the brief | none | none | code verification |
| B | unedited: `baseline_hashes`; `--lib` of rcfd-fv and rcfd-api; rcfd-fv `sliding_interface_f250`, `sliding_interface_f250_records`, `sliding_periodic_f304`, `sliding_reimaging_f704`, `sliding_coincidence_f710`, `sliding_bdf2_f1047`, `sliding_deforming_f1043`, `sliding_deforming_rest_f1043`; rcfd-api `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_sst_f1046`, `sliding_bdf2_f1047`, `solved_rotation_implicit_f1067`, `motion_mesh_bits_f1065`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

One registered run of the two new files `crates/rcfd-api/tests/sliding_keep_flux_f1251.rs` and
`crates/rcfd-fv/tests/sliding_keep_flux_f1251.rs`.

### Mutations

In a copy with a build folder of its own.

- MU1 the defect of the interface faces left out: Z, ZL, H. Committed beside the api test.
- MU2 the flux left remapped, the defect kept: ZL or H (ADR 1291 measured `4e-10`).
- MU3 a turn does not count (owners and neighbours alone decide): T.
- MU4 the oldest level not kept: H with BDF2.
- MU5 the sector join does not keep: Z3, Z4.

## Decision rule

Every row with a limit met in the one registered run and each mutation caught: **done**. A row that misses is recorded with its limit
and becomes an ignored `*_known_miss` test, and the item is **partial**.

## What is not covered

A case key; a defect carried over a turning step (D5); the planar slider; a restart file with the opt-in; the order in time of a run
that changes between rest and turning; whether keeping the flux makes a rotor at rest more accurate, which is not claimed: it makes it
equal to the frozen join.

## Amendment 1 (2026-12-22, after the registered run, before the corrected run of S)

In the registered run on eabafe188 every row but S was met. **S missed**: velocity and pressure were met on both pairs (`3.7e-16`,
`4.8e-14` on the annulus, 0 and 0 on the sector), but the annulus took 1 iteration a step where S asks for at least 2.

Cause, from the motion history of that run: the plane strain has two waves around, so its torque on the rotor is zero by
symmetry (`1.5e-18` N m, rounding), and the coupling accepts the first trial, whose residual (`2e-20` to `7e-17` N m) is below the
tolerance times the torque scale, `1e-10 * 1e-3` N m. On the sector, whose torque is `1e-9` N m, every step took 2. This is a defect
of the set-up, not of the code: a step with one trial does not show that each trial decides for itself.

Corrected set-up: the torque scale of S is `1e-20` N m, so that the first trial is accepted only if its residual is below `1e-30` N m. The
limits, the flow and the code are unchanged. The first set-up stays as the ignored record `s_a_solved_rotor_at_rest_known_miss`, and
S2 moves to a test of its own, as it was.

## Addendum 1: results (2026-12-22)

"Registered" is the one run on eabafe188. After amendment 1 the api test file ran once more; every other row gave the same digits.

| Check | Limit | Registered run | Met |
| --- | --- | --- | --- |
| Z1, Z2 (annulus): largest of u, k, omega, nu_t; p | `1e-12` | `8.7e-16`; `4.5e-14` | yes |
| Z3, Z4 (sector) | `1e-12` | 0 in every field | yes |
| ZL1, ZL2 (annulus): u; p | `1e-12` | `3.7e-16`; `6.4e-14` | yes |
| ZL3, ZL4 (sector) | `1e-12` | 0, 0 | yes |
| U1 velocity; pressure: UTc, UTd, US, RU, RS | `1e-10` | at most `2.4e-14`; `3.6e-13` | yes |
| U2 GCL, nine runs | `1e-12` | `1.35e-14` | yes |
| U3 continuity | `1e-9` | `5.4e-12` | yes |
| U4 interface flux | `1e-10` | `3.2e-14` | yes |
| X0 non-orthogonality | 70 deg | 49.20 | yes |
| T turning steps with equal bits | all | NAc 48 of 48, FS 220 of 220 | yes |
| H Euler and BDF2, both pairs: u; p | `1e-12` | `7.8e-16`; `5.0e-14`, kept in every step | yes |
| S solved rotor at rest: u; p | `1e-12` | `3.7e-16`; `4.8e-14` | yes |
| **S iterations** | at least 2 | sector 2, **annulus 1** | **no**; 2 and 2 after amendment 1 |
| S2 solved turning rotor | equal bits | 5 of 5 steps on both pairs | yes |
| DR deforming rotor at rest | `1e-12` | 0, 0 in all three parts | yes |
| DS | `1e-12` | `6.7e-15`, `4.1e-15` | yes |
| E refusals | as stated | as stated | yes |
| B the existing suites | 0 failed | 0 failed, none edited | yes |

P, recorded, RA with the opt-in against without (velocity, pressure), and the change of the pressure over that step with and without:

| Step | `dt` 0.005 | change | `dt` 0.0025 | change |
| --- | --- | --- | --- | --- |
| last turning | 0, 0 | `2.49e-2`, `2.49e-2` | 0, 0 | `1.24e-2`, `1.24e-2` |
| first at rest | `7.1e-6`, `5.3e-4` | `2.48e-2`, `2.45e-2` | `3.6e-6`, `5.5e-4` | `1.27e-2`, `1.23e-2` |
| last at rest | `1.4e-4`, `4.7e-4` | `1.78e-2`, `1.78e-2` | `1.5e-4`, `4.9e-4` | `8.94e-3`, `8.94e-3` |
| **first turning again** | `6.7e-5`, **`6.8e-3`** | `1.93e-2`, `1.78e-2` | `7.1e-5`, **`1.4e-2`** | `1.81e-2`, `8.99e-3` |
| the next | `3.3e-5`, `3.8e-3` | `1.94e-2`, `1.77e-2` | `3.6e-5`, `7.9e-3` | `1.37e-2`, `9.04e-3` |

So the pulse is there with the opt-in only, doubles when the step is halved and about halves in every step after. The flow decays by itself,
which is the change that both runs share. The velocity part does not grow.

P2, recorded: Z1 with BDF2 on both sides `8.5e-15` in u, `1.0e-13` in p, `1.2e-14` or less in k, omega and nu_t.

Mutations, five of five caught: MU1 by Z, ZL, S, H, DR, DS (`5.6e-3` in Z1, ADR 1273's own miss); MU2 by the same (`1e-10` to `2.2e-4` in
velocity, more than the `4e-10` that ADR 1291 saw in one step on one mesh); MU3 by T and S2; MU4 by H with BDF2 alone; MU5 by H, Z3, Z4,
ZL3, ZL4 and S. MU1 is committed as a patch beside the api test.

Corrections and deviations: amendment 1. The setter of a case refuses `coupled_ddt_correction` too, not only the first two settings of D4.
The case key is proposed as a follow-up, and so is the defect carried over by overlap (D5); neither was tried. `lead-batch5-1222` (f644bfda9)
was merged into the branch after these runs, on the lead's word, for its docs fix.

Size (actual): partial; 0; 0; 0; 400000

Decision: **partial** by the registered rule, because S missed in the one registered run. Every row of the acceptance was met in that run.
The miss is one of set-up in a row beyond the acceptance; no limit and no library line changed after it.

### For the lead: roadmap entries

> status: partial

> ADR 1292, 2026-12-22, partial by its own rule: behind an opt-in in the library (SlidingJoin::set_keep_interface_flux, Simulation::set_sliding_keep_interface_flux; no case key, default runs bit for bit as before) a sliding step in which the rotor does not turn keeps the old flux and its Rhie-Chow defect on the interface faces. At 0 rad/s Z1 to Z4 of ADR 1273 and the four laminar runs equal the frozen join to 6.4e-14 (limit 1e-12; up to 5.6e-3 in velocity without it), and the uniform-flow, volume-balance, continuity and interface-flux checks of ADR 0637 and ADR 0646 hold with it on, also for a rotor that stops and starts. Turning steps keep their bits. Checked with k-omega SST, BDF2, a sub-iterated solved rotation and deforming rotor walls; the planar slider, the step-consistent Rhie-Chow form, the fractional step and coupled_ddt_correction are refused by name. With the opt-in a start from rest has a pressure pulse that a run without it does not have, 6.8e-3 of the largest pressure at dt 0.005 and 1.4e-2 at 0.0025 (recorded). One row beyond the acceptance missed in the registered run by its set-up: the solved rotor at rest on the annulus took 1 iteration against 2, because its torque is zero by symmetry; it is met after amendment 1, no library code changed. Five of five mutations caught.

> gap: The row of a solved rotor at rest (ADR 1292 S, iterations) missed in the registered run by its set-up and holds only after amendment 1. Library only, no case key. The first turning step after a rest still drops the defect (a pressure pulse that grows as 1/dt). Refused with the opt-in: the planar slider, step-consistent Rhie-Chow, fractional step, coupled_ddt_correction.

> Follow-up `keep-interface-flux-case-key`: Every limit not stated here is registered in the ADR before the run. An optional key of [mesh.sliding], absent by default, switches on the opt-in of ADR 1292; a case with it gives the bits of the library run with set_sliding_keep_interface_flux(true) on the annulus and the sector pair; the planar slider and the settings that ADR 1292 refuses give located errors; a case without the key keeps its bits and its schema output apart from the additive row.

> Follow-up `interface-defect-by-overlap`: Every limit not stated here is registered in the ADR before the run. Behind an opt-in the old Rhie-Chow defect of the interface faces, divided by the face area, is carried to the new faces as the mean over the old faces they overlap; the pressure pulse at a start from rest of ADR 1292 (6.8e-3 at dt 0.005, 1.4e-2 at 0.0025) no longer grows when the step is halved; the uniform-flow, GCL, continuity and interface-flux checks of ADR 0637 and ADR 0646 hold at their limits, and a run of at least six rotor pitches shows no growth of the defect; without the opt-in every result keeps its bits.

The same entries are in `docs/roadmap/proposals/1292-F-1251.json`.

## Note of the lead (2026-12-22): F-1251 done

The proposal says partial by this registration's rule. By `docs/process/lead-process.md`, "Status by the registered rule", F-1251 is
**done**: every row of the acceptance was met in the one registered run; the one miss, the number of iterations of check S on the
annulus, is a row beyond the acceptance whose test expected iterations of a torque that is zero by symmetry; amendment 1 changed
the torque scale of the test and no limit, before the corrected run, and the first set-up stays as an ignored known miss.
