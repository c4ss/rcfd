# ADR 1581: F-1054 registration: stress and strain of a mode at a stated amplitude, alone and with the mean state

Status: **REGISTERED 2026-12-26, written before any code of F-1054 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-26 (given as text) and under [the rules](../process/agent-rules.md), version 8. Branch `f1054-mode-stress`. Base: 67bfd3144 (origin/main).

Size (agent): done; 0; 0; 0; 400000

Acceptance (docs/roadmap.json, F-1054): "Every limit not stated here is registered in the ADR before the run. For a named mode of a modal, prestressed-modal or rotating result (named speed) scaled to a stated amplitude (a modal coordinate, or a largest displacement on a named set), strain and stress (tensor, von Mises, principal values and directions) are written to a .vtu and their extremes to the report. Energy identity: (1/2) integral sigma:epsilon dV equals (1/2) w^2 a^2 for a mass-normalised mode within 1e-10. A slender clamped beam (registered slenderness and mesh): the root bending stress of the first bending mode per unit tip displacement equals the Euler-Bernoulli value derived in the registration within a registered limit. With the static centrifugal state at the speed, the mean and alternating von Mises stress at the stated amplitude are reported. A complex mode gives amplitude and phase of each stress component. Every existing modal, rotating and static output keeps its bits."

The dependency F-1053 only names the critical mode. A mode is taken by its number here, so nothing waits for it.

## What a mode's stress is, and is not

A mode shape has no size and no sign: any multiple of it is the same mode. Its stress therefore exists only at an amplitude that somebody states. The result is the stress amplitude of a free vibration in that one mode *if* it had that amplitude. It is not the stress of a real vibration; that needs the load and the damping (`[harmonic]`, `[random_vibration]`, `[fatigue]`). The report carries this sentence, the amplitude as it was given, and the scale that was applied, and the documentation says it first.

## Definitions

- **D1. Scale.** `u = a phi / sqrt(phi^H M phi)`. `a` is the modal coordinate in m sqrt(kg). It is given, or follows from a stated largest displacement `d` on a node set: `a` such that the largest over the set's nodes of the displacement amplitude is `d`. For a complex mode `u(t) = Re((re + i im) e^{i w t})` the amplitude at a node is the longest half axis of its ellipse, `max_t |u(t)|^2 = (|re|^2 + |im|^2)/2 + sqrt(((|re|^2 - |im|^2)/2)^2 + (re . im)^2)`.
- **D2. Sign and phase.** Fixed by a stated reference: the displacement component of largest modulus over the set (over all nodes with a modal coordinate; the first of those within 1e-9 of the largest) is positive, and for a complex mode real, so phase 0 is the instant at which it peaks. The report names the node and the component. The result then does not depend on the solver's sign or phase.
- **D3. Alternating von Mises stress.** Von Mises of the *amplitudes* of the stress components, without the mean: `sqrt(((a_x - a_y)^2 + (a_y - a_z)^2 + (a_z - a_x)^2 + 6 (a_xy^2 + a_yz^2 + a_zx^2))/2)`. Source: NASA/TM-2005-213886/REV2 (NASALIFE), equations (5), (6) and (8), read 2026-12-26 at ntrs.nasa.gov/citations/20140010774; the repository's `[fatigue]` uses the same (ADR 0449). For components out of phase it is the largest von Mises stress of the alternating part over the cycle, `rcfd_fem::fatigue::harmonic_von_mises_amplitude` (ADR 0449 D1), which is the first form when `im = 0`.
- **D4. Mean von Mises stress.** Von Mises of the static tensor alone (equation (7) there, without its sign). Both numbers are reported side by side and never added. **Not** used: the von Mises stress of the sum, and its difference to that of the mean; the von Mises stress is not linear, and neither is an alternating stress.
- **D5. Mean state.** `[prestressed_modal]`: the static stress of the case's loads. `[rotating]`: the static centrifugal stress at the speed, `Omega^2` times that at 1 rad/s, also with `stress_stiffening = false`. `[analysis] type = "modal"`: none, and the report says null, not 0.
- **D6. Principal values.** Real mode: values and directions of the amplitude tensors of stress and strain (tensor shear, half the engineering shear). Complex mode: the largest principal value over the cycle and its direction (`harmonic_max_principal`, ADR 0449), stress only. Equivalent strain: `sqrt(2/3 e:e)`, `e` the strain deviator, from first principles; for uniaxial stress it is `2 (1 + nu)/3` of the axial strain.
- **D7. Nodal values.** As in a static result (ADR 1333): one average per material, and where materials meet the one with the largest alternating von Mises stress, for every array at that node, the mean too.
- **D8. Energy.** With `a` for a mass-normalised mode, `(1/2) integral sigma:epsilon dV = (1/2) w^2 a^2` holds for a plain modal result. With a pre-stress or a speed the other parts of the operator hold energy too, and the identity is `U_strain + U_supports + U_prestress + U_spin = (1/2) w^2 a^2 (+ w Omega kappa a^2)`: `U_prestress = u^T K_sigma u/2`, `U_spin = -Omega^2 u^T M_perp u/2`, the term in `kappa` (ADR 0411 D3) only for a complex mode, from `phi^H` times `(K_eff - w^2 M + 2 i w Omega C) phi = 0`. A complex mode takes the sum over `re` and `im`. Each part is reported, with the relative difference.
  The difference cannot fall below the rounding of the eigenvalue, about `eps lambda_max/lambda` (ADR 0283 D6).

## The key

A table of its own, taken out of the file before the others and checked by a schema of its own (`mode_stress_schema`), as `[load_only]` (ADR 1282 D1); `schema()`, `intermediate_schema()` and their digests stay as they are. Without the table a case takes every path it took.

```text
[mode_stress]
mode = 1                 # from 1; with [rotating] the track of the Campbell table
speed = 200.0            # rad/s, one of rotating.speeds; with [rotating] only
displacement = "1 mm"    # the largest displacement on `set`, or instead: modal_coordinate = 0.01
set = "xmax"
vtu = "mode_stress.vtu"
```

It goes with `[analysis] type = "modal"`, `[prestressed_modal]` and `[rotating]`, with or without `coriolis`. Everything else is refused at the key, among it a sector, shells and beams (no solid stress), a mode that grows or decays (no amplitude), and a zero, negative or missing amplitude. No tool, no command option and no golden changes: `rcfd solid` and `solid_run` run the file as any other. `solid_run` checks the new file name against its sandbox.

## Checks

New tests only, hosted Windows and Linux, each row once. `eps` = 2.2e-16.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| H1 by hand: mean `s_x` = 80, amplitude `t_xy` = 60/sqrt 3: alternating 60, mean 80. The von Mises stress of the sum would be 100, its difference to the mean 20 | 1e-12 relative | D3 | 1e-16 | 1e4 | code verification |
| H2 by hand, out of phase: `re` = (`s_x` = 60), `im` = (`t_xy` = 45/sqrt 3): 60. Amplitudes read as if in phase would give 75 | 1e-12 | ADR 0449 D1 | 1e-16 | 1e4 | code verification |
| H3 a box under tension, pre-stressed modes, at every node: `alternating_von_mises` of the file against D3 from the file's `stress`; `mean_stress` and `mean_von_mises` against the static run of the same case; and at least one node where the reading "of the sum" is 10 % off | 1e-12 relative to the largest; exists | D3 to D5; tolerances: only rounding | 1e-15 | 1e3 | code verification |
| E1 energy, a clamped box 4:1:1, `nu` = 0.3, modes 1 to 4: Hex8, Hex8 B-bar, Hex8 incompatible, Tet10, Hex20; Hex8 with springs; pre-stressed; rotating at a speed of 0.3 of the first frequency; the same with Coriolis: relative difference | 1e-10 | acceptance | 1e-12 (`lambda_max/lambda` near 1e4) | 100 | code verification |
| E2 the slender beam of S1 | 1e-6 | ADR 0283 D6: `lambda_max/lambda` near 2e9 | 1e-8 | 100 | code verification |
| S1 slender beam, L/h = 40, h x 2h section, `nu` = 0, clamped, 40 x 2 x 2 Hex20, first mode, 1 mm at the tip: largest root stress `s_x` against Euler-Bernoulli | 2 % | below | 0.4 %: shear 0.05 %, warping held at the clamp up to 0.6 % | 5 | closed form |
| S2 the same at `x` = 2h, outer face | 0.5 % | below | 0.1 % | 5 | closed form |
| R1 radial bar of ADR 0403 (Hex8 x 40, lateral held), 100 rad/s, first mode, 0.1 mm at the tip, root: mean `rho Omega^2 L^2/2`; alternating `E pi d/(2 L)`. Of the sum it would be mean + alternating | 1e-3; 2e-3 | first principles; bar theory | 2.1e-4 (mean over the first element); 2.6e-4 + 2e-4 | 5; 4 | closed form |
| R2 the mean at two speeds: ratio | square of the speeds within 1e-12 | D5 | 1e-15 | 1e3 | code verification |
| A1 largest displacement on the set; the same mode given by the reported `modal_coordinate`: all arrays | 1e-12 relative | D1 | 1e-15 | 1e3 | code verification |
| N1 the mode times -1, a complex one times `e^{0.7 i}`: all fields | 1e-12 relative | D2 | 1e-15 | 1e3 | code verification |
| C1 complex mode: at 5 instants the stress of `u(t)` recovered by itself against `amplitude cos(w t + phase)`, all components and points | 1e-12 of the largest | linearity | 1e-15 | 1e3 | code verification |
| C2 a square shaft turning about its own axis with Coriolis, first pair: the bending stress on the +y and +z face centres differs by 90 degrees, one mode one way, the other the other; equal amplitudes | 1e-5 rad; 1e-5 | symmetry of the mesh under a quarter turn | 1e-9 | 1e4 | closed form |
| P1 the tensors rebuilt from principal values and directions, stress and strain | 1e-12 of the norm | D6 | 1e-15 | 1e3 | code verification |
| V1 arrays of the file against the report's extremes and nodes | equal | acceptance | equal | exact | code verification |
| D1 every solid case file of the tests (`solid_cases`, `solid_cases_si`, `mode_wall_f1051`) by `rcfd solid`, base against branch: every file written | equal bytes | acceptance; rule 3 | equal | exact | unchanged default output |
| D2 a case with the table and without: the other files; the report but for `mode_stress` and its path | equal | as D1 | equal | exact | unchanged default output |
| X1 every refusal above: the key and the line | all | this ADR | all | exact | input refusal |
| X2 `solid_run` with `vtu` outside the sandbox | refused, nothing written | ADR 0873 D4 | | exact | input refusal |
| T the existing tests of solid cases, `rcfd solid`, `solid_run`, `f1051`, and the schema digests, unedited, in the pull request | 0 failed | acceptance | 0 | exact | unchanged default output |

**Euler-Bernoulli value.** The first mode of a cantilever, `phi = cosh bx - cos bx - s (sinh bx - sin bx)`, `bL` = 1.87510407, `s` = 0.73409551, has `phi''(0) = 2 b^2` and `phi(L) = 2`. So the curvature at the root is `b^2 d` for a tip displacement `d`, and `sigma = E (h/2) (bL)^2 d/L^2` = 3.51601527 `E h d/(2 L^2)`. With E = 200 GPa, h = 10 mm, L = 0.4 m, d = 1 mm: **21.97510 MPa**. At `x` the factor is `(cosh bx + cos bx - s (sinh bx + sin bx))/2`.

E2 has its own limit since the acceptance's 1e-10 is under the rounding floor of an eigenvalue at this slenderness. That is registered here and not taken as met for slender parts; the report prints the difference of each run.

## Mutations

- MU1 the alternating von Mises stress is taken of mean plus amplitude: H1, H3, R1. **The planted fault the lead asks for; committed as a patch.**
- MU2 the mean grows with `Omega`, not its square: R1, R2.
- MU3 the pre-stress is left out of the energy: E1.
- MU4 the phase has the wrong sign: C1.
- MU5 the half axis is replaced by the modulus of `re` alone: A1 on the shaft or N1.

## Decision rule

**done** when every row is met in its one run and MU1 to MU5 are caught on both systems. **partial** otherwise.

## Not covered

Sectors, shells, beams and layups; a mode chosen by name from a stability table (F-1053); the stress of an actual response; a factor for stress concentration at a clamped edge, whose nodal value grows with the mesh; a model with a temperature field (refused).

## Sources

NASA/TM-2005-213886/REV2, read 2026-12-26. ADR 0283, 0284, 0403, 0411, 0438, 0449, 0472, 0863, 0872, 1282, 1333, read in the repository. The beam and bar values are derived above from first principles.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-26, before a run of what it adds)

Found while reading the finished code: the files of a run are written one after the other, so a `mode_stress.vtu` with the name of `output.vtu`, `output.report`, `rotating.table` or `mass_properties.file` would replace that file without a word. X1 gets two more refusals, at `mode_stress.vtu`: the name of the result and the name of the Campbell table. No limit changes.

## Amendment 2 (2026-12-26, after the first hosted run, 51905540763)

Two case files of the new tests were wrong; the code and every limit stay. (1) The Hex20 cases of E1 and S1 left out `mesh_map.angle`, a required key, so the case was refused before a solve: E1 stopped after its Tet10 rows, and S1, S2 and E2 gave no number. They get `angle = 0.0`. MU3 therefore counted as caught in that run only because E1 failed anyway; it is judged again. (2) The refusal at a loss of stiffness used the radial bar with stress stiffening, which loses none at 9000 rad/s, so the run rightly went through. It gets `stress_stiffening = false`, where the loss is at `(pi/2) sqrt(E/rho)/L` = 7929 rad/s. The rows of E1 already measured, and all others, were met in that run.

## Addendum 1 (2026-12-26): results

Hosted Windows and Linux: run 51905540763 (first) and 51908541638 (after amendment 2, all rows again). The two systems agree but for rounding.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| H1 | 1e-12 | alternating 60 within 2.2e-16, mean 80; the wrong readings give 100 and 20 | yes |
| H2 | 1e-12 | 60, no difference; the wrong reading gives 75 | yes |
| H3 | 1e-12; exists | equal; the reading of the sum is 10 % off at 79 of 81 nodes | yes |
| E1 | 1e-10 | at most 1.1e-12 (Hex20, mode 1), nine set-ups of four modes | yes |
| E2 | 1e-6 | 1.7e-9 | yes |
| S1 | 2 % | 21.95665 MPa of 21.97510: 0.084 % | yes |
| S2 | 0.5 % | 20.44776 MPa of 20.46272: 0.073 % | yes |
| R1 | 1e-3; 2e-3 | 2.1e-4; 3.0e-4 | yes |
| R2 | 1e-12 | 0; the same mean without stress stiffening | yes |
| A1 | 1e-12 | 0 | yes |
| N1 | 1e-12 | at most 1.0e-14 | yes |
| C1 | 1e-12 | at most 7.9e-15 | yes |
| C2 | 1e-5; 1e-5 | 2.9e-13 rad; 2.7e-13; forward and backward turn opposite ways | yes |
| P1 | 1e-12 | 8.0e-16 | yes |
| V1 | equal | equal | yes |
| D1 | equal | 47 case files, of which 41 run and 6 are refused by both, 80 files written: all equal | yes |
| D2 | equal | equal for a modal, a pre-stressed, a rotating and a Coriolis case | yes |
| X1 | all | 23 of 23 at the key and line, with the two of amendment 1 | yes |
| X2 | refused, nothing written | refused with 1004 naming the key, no file and no folder written; a name inside is written (run 51912782211) | yes |
| T | 0 failed | by the checks of the pull request | see there |

E1 of the slender beam alone would miss 1e-10: its 1.7e-9 is the rounding of the eigenvalue, as registered in E2.

Mutations, on both systems: MU1 caught by H1, H3, R1 and V1; MU2 by R1 and R2; MU3 by E1; MU4 by C1; MU5 by N1. The committed patch is MU1.

In run 1 E1 (from its fifth set-up on), S1, S2, E2 and one refusal of X1 gave no number for the faults of the case files that amendment 2 names. X2 failed in the runs above in the line of the test that reads the answer: the tool had refused with 1004 and named the key, but the test looked for the code outside `result`. The test was corrected, not the code, and X2 was run again by itself.

Decision by the rule: **done**.

**What is not shown.** The numbers are those of a mode at an amplitude that the user states, and say nothing of a real vibration. No comparison with a measurement or another program was made. A nodal stress at a clamped edge grows with the mesh; S1 is free of that only because `nu` = 0. A model with a temperature field is refused after the modes are solved, not when the file is read. The sign, for a set on which several components are equal within 1e-9, follows the first node in number, so it depends on the numbering of the mesh.

Existing tests, goldens and mutation patches edited: none. New F ids: none.

Size (actual): done; 0; 0; 0; 420000

## For the lead: roadmap entries

> F-1054: done, ADR 1581. `[mode_stress]` in a solid case writes strain and stress of one mode at a stated amplitude to `mode_stress.vtu`, with mean and alternating von Mises stress side by side, for modal, pre-stressed and rotating modes, real and complex.
> For F-1265: the list of files that `solid_run` checks against the sandbox now has `mode_stress.vtu` too.
> For F-1053: when it names the critical mode, `mode_stress.mode` can take that name; the key is a number today.
