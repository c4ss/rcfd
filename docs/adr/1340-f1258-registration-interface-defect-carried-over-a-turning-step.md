# ADR 1340: F-1258 registration: the interface defect carried over a turning step by overlap

Status: **REGISTERED 2026-12-22, written before any code of F-1258 and before any run of its checks.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. The task came as a message of the lead with no brief file of its own; the half
before it was issued by `docs/adr/briefs/f1251-keep-interface-flux.md` ([the brief](briefs/f1251-keep-interface-flux.md)). It follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1258-defect-by-overlap`, base d054fb0e0 (the branch of F-1257).
Scratch folder `E:/projects/cfd/w49i-work/f1258-defect-by-overlap-scratch`.

Size (agent): done; 0; 0; 0; 500000

## The acceptance, by clause

(a) Behind an opt-in the old Rhie-Chow defect of the interface faces, divided by the face area, goes to the new faces as the mean over the old faces they overlap; (b) the pressure
pulse at a start from rest of [ADR 1292](1292-f1251-registration-sliding-step-keeps-the-interface-flux-at-rest.md) (`6.8e-3` at `dt` 0.005, `1.4e-2` at 0.0025) no longer grows when the
step is halved; (c) the uniform-flow, GCL, continuity and interface-flux checks of ADR 0637 and ADR 0646 hold at their limits; (d) a run of at least six rotor pitches shows no
growth of the defect; (e) without the opt-in every result keeps its bits.

## What was read

The item; ADR 1292 whole; [ADR 1327](1327-f1257-registration-case-key-of-the-kept-interface-flux.md); ADR 1311 whole (on its own branch); of ADR 0646 the set-ups and tables. Code: `sliding.rs`,
`sliding_periodic.rs`, `pimple/moving.rs` (`sliding_advance`), `pimple/sliding_bdf2.rs`, `motion_mesh.rs`, `motion_mesh/deforming.rs`, the two joins of rcfd-mesh, and the tests
`sliding_keep_flux_f1251.rs` of both crates. Nothing was built or run.

ADR 1311 bears on the set-ups: with one pressure corrector and a large viscosity a uniform flow grows by itself. Every run here is `piso` (two or more correctors) or `pimple` with the case default of two, so that cause is absent.

## Design

**D1. Where the defect lives.** Divided by the face area the defect is a normal velocity on the cylinder, constant on each old interface face. It is held **in the stator's frame**: the old faces lie where
they were, the new faces are laid over them, and a new face takes the area-weighted mean over the old faces it overlaps, times its own area. The areas are those in the chart (angle, axial
position). A stator cell so keeps its sum up to the difference of chord and arc; a rotor cell sees a change in proportion to the turn. The change of its flux is then `O(dt)` and the pressure it causes, of the
order of flux over `dt`, does not grow. A mean never exceeds the largest value it is taken over, so carrying alone cannot make a defect grow; that the solver's step does not either is check G.

**D2. Only the defect.** The old flux stays today's remapped flux without divergence. The mesh flux and the projection are untouched, so GCL and continuity are too.

**D3. The sector.** The solver gives a wrap pair no old defect, on a frozen join as well (that would be `coupled_ddt_correction`). A direct face that lies over an old wrap pair takes that pair's `phi - interpolation`
into its mean, the interpolation being that of the pair; a new wrap pair gets nothing. The part of the area that passes into a wrap pair is in proportion to the turn. The stator copy of a pair lies in the stator's own period, so a
re-imaging step needs nothing more.

**D4. Where in the code.** `rcfd_mesh::sliding_overlap::overlap_means` gives the weights; `rcfd_fv::sliding_defect::InterfaceDefect` holds them and carries; `SlidingJoin::set_carry_interface_defect(true)` uses it in every step, and
`Simulation::set_sliding_carry_interface_defect(true)` reaches the join of a case. Off by default. No case key: as for ADR 1286 and 1292 the library comes first; a key would be a follow-up.

**D5. Beside `keep_interface_flux`.** The two are independent.

| keep | carry | step at rest | turning step |
| --- | --- | --- | --- |
| off | off | interpolated flux, no interface defect | the same |
| on | off | the frozen join | the defect is dropped: the pulse of ADR 1292 |
| on | on | the frozen join, bit for bit that of keep alone when it follows rest | the defect is carried |
| off | on | remapped flux, the defect kept (each face lies over itself) | the defect is carried |

Keep decides first; carry acts where keep did not. The pair for a rotor that rests and turns is both on.

**D6. BDF2.** The step takes `c1 d0 - c2 d00`. The defect of the oldest level is carried too: it is known on the faces of the step before, so it goes over by the same weights. With carry off it stays zero after a turning step, as today.
Without it the rest of the pulse, `c2 d00/dt`, would remain (check PB).

**D7. By name.**

| With the opt-in | Decision |
| --- | --- |
| k-omega SST | supported: the same step data. Check C |
| solved rotation, explicit and sub-iterated | supported: each trial starts from the same old defect. Check S |
| radial inlet, turning walls, shaft walls, consistent correctors | accepted; none touches the interface; not checked |
| `DeformingRotorJoin`, a case with `[dynamic_mesh.wall_displacement]` | refused: its displaced steps build their data without the join |
| the planar slider in a case, a case without the table | refused |
| `rhie_chow_step_consistent`, the fractional step, `coupled_ddt_correction` | refused in the setter of a case and at the step, as ADR 1292 |

## Measures

- **M**, ADR 1292's own: the largest pressure difference between a run with options and the run without, over the largest pressure of the latter, at the first turning step.
- **J**, the pulse alone: the change of the pressure over the first turning step in the run with options, less that in the run without, largest value over the largest pressure of the latter. It leaves out what the two runs differed by before the start.
- **g**, the defect of a step: the largest `abs(phi - interpolation)/area` over the direct interface faces, over the largest speed at that step.

## Set-ups

UTc, UTd, NAc, US, FS, RU, RS, RA and RF are those of ADR 1292, six non-orthogonal correctors. **RA** starts smoothly after rest: the angle grows as `5 (t - 0.4)^2`. **RB** is RA with an abrupt start: at rest from 0.2 s, 2 rad/s from 0.4 s at once.
**HB**, in the library: the pairs of ADR 1292's H at rest at 0.0123 rad for 0.1 s, then `5 (t - 0.1)^2`, walls at rest, Euler and BDF2 (a case with BDF2 takes no varying angle).

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| O1 | a | the weights on the annulus and the sector (wrap pairs, a re-imaging step), at turns of 0.1, 1 and 3.3 rotor cells, against interval overlaps computed in the test | `<= 1e-10` | geometry: the interval overlap is exact in the chart | 1e-13 | 1e3 | code verification |
| O2 | a | a constant normal velocity is carried exactly; the largest carried value is not above the largest old one | `<= 1e-13` relative | a mean | 1e-15 | 100 | code verification |
| O3 | a | at zero turn the carried defect is that of `keep_interface_flux`, direct faces | `<= 1e-12` of its largest value | D5 | 1e-15 | 1e3 | code verification |
| P1 | b | RA, keep and carry: J at `dt` 0.005, 0.0025, 0.00125 | each `<=` 1.0 times the one before | acceptance | 0.5 | 2 | code verification |
| P2 | b | the same: M | each `<=` 1.1 times the one before | acceptance; ADR 1292 has a standing difference that grew by 4 % without any pulse | 1.04 | 1.06 | code verification |
| P3 | b | J with carry over J without it, at each `dt` | `<= 0.1` | the pulse, not only its growth, is to go | 1e-2 | 10 | code verification |
| PN | b | **negative control**, RA with keep alone: M is `6.8e-3` and `1.4e-2` as recorded, and J and M grow at each halving | within 5 %; `>= 1.5` times | ADR 1292 P | 2.05 | 1.4 | code verification |
| PA | b | RB, `dt` 0.005 and 0.0025: J with carry; J with keep alone | `<= 1.1` times; `>= 1.5` times | D1: constant; `1/dt` | 1.0; 2 | 1.1; 1.3 | code verification |
| PB | b | HB, Euler and BDF2, both pairs, 0.005 and 0.0025: J with both; J with keep alone | `<= 1.0` times; `>= 1.5` times | as P1, PN | 0.5; 2 | 2; 1.3 | code verification |
| U1 to U4, X0 | c | the nine runs with keep and carry, and UTd, RU and RF with carry alone: velocity and pressure of the uniform flow; GCL; continuity; interface flux; non-orthogonality | `1e-10`; `1e-12`; `1e-9`; `1e-10`; 70 deg | ADR 0637, 0646, 1292 | 4e-13; 1e-14; 5e-12; 3e-14; 49 | 280 or more; X0 1.4 | code verification |
| C | c | NAc and FS with k-omega SST and carry, 48 steps: GCL, continuity, interface flux | as U2 to U4 | the same | the same | the same | code verification |
| G | d | FS, 1260 steps, six pitches of the sector (6.3 rad, 144 cells of the rotor); NAc, 48 steps, six cells of the rotor: largest g of the second half over that of the first, the first ten steps left out | `<= 1.1` | acceptance; a run without growth gives at most 1 | 1.0 | 1.1 | code verification |
| S | D7 | a solved rotor of inertia 1e200 from 1 rad/s, sub-iterated (at least 2 iterations), against the same rotor prescribed, sector, 10 steps, both with carry: u, p | `<= 1e-10` | the integrated angle rounds; the pressure takes it over `dt` | 1e-12 | 100 | code verification |
| K | D5 | RA with both against keep alone, from a start at rest: the steps at rest | equal bits | D5 | equal | exact | code verification |
| T | D5 | FS, 48 steps, with carry against without: the runs differ | differ | not blind | 1e-3 | exact | code verification |
| E | D7 | each refusal names what it refuses; the run is unchanged after a refused setter | as stated | D7 | as stated | exact | code verification |
| B | e | unedited, 0 failed: `baseline_hashes`; `--lib` of rcfd-mesh, rcfd-fv and rcfd-api; rcfd-fv `sliding_interface_f250`, `sliding_periodic_f304`, `sliding_reimaging_f704`, `sliding_coincidence_f710`, `sliding_threshold_scale_f724`, `ale_bdf2_f345`, `sliding_bdf2_f1047`, `sliding_deforming_f1043`, `sliding_keep_flux_f1251`; rcfd-api `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_sst_f1046`, `sliding_bdf2_f1047`, `solved_rotation_implicit_f1067`, `motion_mesh_bits_f1065`, `sliding_keep_flux_f1251`, `sliding_keep_flux_case_f1257`; `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

"Rotor pitch" has two readings here: ADR 0637 uses it for one cell of the rotor around, ADR 0646 for the period of the sector. G takes both.

The flow of G decays by itself, so g is over the speed of the same step; that ratio is what would grow if the carried defect fed itself. MU4 shows that G can fail.

One registered run of `crates/rcfd-fv/tests/sliding_defect_f1258.rs` (O, PB) and `crates/rcfd-api/tests/sliding_defect_f1258.rs` (the rest).

### Mutations

In a copy with a build folder of its own.

- MU1 the carried defect is zero: P1, P3. Committed beside the api test.
- MU2 the defect is not divided by the face area: O2.
- MU3 the oldest level is not carried: PB with BDF2.
- MU4 the carried defect is doubled in every step: G.
- MU5 the old wrap pairs are left out of the overlap: O1 on the sector.

## Decision rule

Every row with a limit met in the one registered run and MU1 to MU5 caught: **done**. A row that misses is recorded with its limit and its cause and becomes an ignored `*_known_miss` test, and the item is
**partial**. The registered limits decide, not the size of the pulse alone.

## What is not covered

A case key; the order in time of a run with the option; whether the carried defect makes a turning run more accurate, which is not claimed; interfaces that are not cylindrical; the refused combinations; a restart file.

## Amendment 1 (2026-12-22, after the registered run, before the corrected run)

In the registered run on e975b51ba every row of P1, P2, P3, PN, PB, O, U, X0, C, K, T and E was met, and so was G on the sector. **Three rows missed**: G on the annulus, PA and S. Their limits stay and the three stay as ignored
`*_known_miss` tests. No library line changed. The causes come from diagnostic runs outside the registered run, on a temporary test file that is not committed; their numbers are below, so the corrected rows are not blind.

**G on the annulus** (48 steps, six cells of the rotor): 1.207 against 1.1. The run is too short: it starts without a defect, and the measure divides by a speed that decays. g grows in the same 48 steps without the option (`1.13e-4` to `1.52e-4`, 1.34 times)
and on the frozen join, which carries nothing (`2.89e-4` to `3.08e-4`). Over a whole turn (1152 steps) g ends at `7.0e-4` with the option, `9.6e-4` without it and `6.9e-4` on the frozen join. So the growth is not that of a defect feeding itself.

**PA** (abrupt start at 2 rad/s): J grew 1.260 times against 1.1. D1's estimate, a constant, holds only while the turn of the step is small against the faces. At a fixed step J is in proportion to the turn for small turns (`1.31e-4`, `2.61e-4`, `5.21e-4`, `1.04e-3` at 1/16, 1/8, 1/4
and 1/2 rad/s) and less than that for larger ones (`2.15e-3` at 2 rad/s, where the turn of 0.005 rad is above half the distance 0.0087 rad between two coincidences of rotor and stator nodes). A large step therefore shows a pulse that is too small, and J rises to its limit from below:

| `dt` | 0.005 | 0.0025 | 0.00125 | 0.000625 | 0.0003125 | 0.00015625 |
| --- | --- | --- | --- | --- | --- | --- |
| J, carried | 1.709e-3 | 2.152e-3 | 2.955e-3 | 4.144e-3 | 4.146e-3 | 4.148e-3 |
| J, dropped | 9.33e-3 | 1.81e-2 | 3.55e-2 | 7.04e-2 | 1.40e-1 | 1.33e-1 |

So at an abrupt start the pulse is bounded, `4.1e-3` of the largest pressure, but it is not gone, and between the two registered steps it grows.

**S**: velocity and pressure `2.3e-3`, `3.1e-3` against `1e-10`. A defect of the set-up: a solved rotor that starts turning sets the speed of its walls before the first step, and the rotor of `angular_velocity` does not. The two differ by the same amount without the option. The sub-iterated and
the explicit solved rotor have equal fields after 10 steps, with the option and without.

**Corrected rows**, one run:

| Id | Check | Limit |
| --- | --- | --- |
| G2 | NAc, 48 steps: the growth of g (second half over first) with the option over that without it | `<= 1.1` |
| PA2 | RB, `dt` 0.000625 to 0.0003125: J with carry; with keep alone | `<= 1.1` times; `>= 1.5` times |
| S2 | the solved rotor of S, sub-iterated (at least 2 iterations) against stepped explicitly, both with carry: u, p | `<= 1e-10` |

## Amendment 2 (2026-12-22, after the mutations, before the run of G3)

**MU4 was not caught.** With the carried defect doubled in every step g on FS is about 10, some 2000 times the `5.6e-3` of the unchanged code, and G still reads 0.783 against 1.1. The growth is over within the first ten steps, which G
leaves out, and G compares the run only with itself. So G on the sector, met in the registered run, does not show clause (d) alone: it is blind to a fast growth that has reached its end. Its limit and its test stay. By the decision rule
the item is partial for this too.

**Corrected row**, one run, then MU4 again against it. The reference on FS was not measured before this text:

| Id | Check | Limit | Estimate |
| --- | --- | --- | --- |
| G3 | FS, 1260 steps, no step left out: the largest g with carry over the largest g of the same flow on the frozen join (rotor at rest, keep alone), where the defect is kept whole and nothing is carried | `<= 2` | 1.0, from the `7.0e-4` and `6.9e-4` of NAc in amendment 1 |
