# ADR 1669: F-1575 registration: temperature and steady heat conduction in the solid case file

Status: **REGISTERED 2026-12-27, written before any code of F-1575 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-27 (given as a message, no brief) and under [the rules](../process/agent-rules.md), version 10. Branch `solid-temperature`. Base: 81d4a5fcc (origin/main).

Size (agent): done; 0; 0; 0; 400000

Acceptance (F-1575 of the item list of ADR 1665, neither on main yet): "Every limit not stated here is registered in the ADR before the run. The solid case file takes a temperature field (uniform, from a file, or from its own heat solution) as a load, and tables of stiffness, expansion and conductivity over temperature. Its heat solution takes given temperatures, heat fluxes and film coefficients with a gas temperature on named surfaces, several materials, and a contact resistance between two of them. A cylinder of two materials with films on both sides and a resistance between them gives temperatures and heat flow within 0.5 percent of the closed form on Tet10 from a Gmsh file, with heat in and out equal to 1e-10. A slab whose conductivity is linear in temperature is within 0.5 percent of its closed form. A thick cylinder heated from inside gives the thermal stress of the closed form within 2 percent. The file gives the bits of the library where the library has the path. An analysis that cannot take a temperature refuses it at its key. Cases without the new keys keep every byte."

## What was read

`rcfd-fem`: `thermal.rs` (one nodal field `Load::Temperature` with a reference; strain, load and stress recovery), `mat_table.rs` (`Material::Tabulated`: `e`, `nu`, `expansion` over temperature, linear between the entries, refused outside; the expansion strain is the integral of the coefficient from the reference), `loads.rs` (face functions and rules), `tie.rs` (nearest face of a surface), `solve.rs`. `rcfd-api`: `solid_case.rs`, `load_only.rs`, `mode_stress.rs` (a table with a schema of its own). The library has the load and the elastic tables; the file has an expansion coefficient and nothing that uses it. No crate solves conduction in a `SolidMesh`.

## The key

One table, taken out of the file before the others and checked by a schema of its own (`temperature_schema`), as `[mode_stress]`; `schema()` and its digests stay. Without it a case takes every path it took.

```text
[temperature]
reference = 293.15             # K, required: no thermal strain at this temperature
uniform = 373.15               # one of: uniform; file; boundaries
file = "temperature.csv"       # header `node,temperature`, each node of the mesh once, from 0 as in the .vtu

[temperature.materials.steel]  # the entry of [materials] of this name
temperatures = [300.0, 900.0]
youngs_modulus = [2.1e11, 1.6e11]
poisson_ratio = [0.3, 0.3]
expansion = [1.1e-5, 1.4e-5]
conductivity = [45.0, 30.0]    # one value without `temperatures`: constant

[temperature.boundaries.gas]   # with boundaries the file solves for the temperature
surface = "bore"
film_coefficient = 2000.0      # W/(m^2 K), with gas_temperature
gas_temperature = 900.0        # or: temperature = 600.0, or: flux = 1.0e5 (W/m^2 into the body)

[temperature.contacts.joint]
surfaces = ["a", "b"]          # the finer one first
resistance = 1.0e-4            # m^2 K/W
```

It goes with `[analysis] type = "static"` alone. Every other analysis, `[superelements]`, `[reduction]`, `[load_only]`, `[shell_sections]`, `[cyclic]` and `mesh.excluded_sets` are refused at `temperature`. A surface without a boundary is adiabatic. The report gains `temperature` (reference, smallest and largest value; of a heat solution the heat into the body in W per boundary, across each contact from the first surface to the second, heat in, heat out, their relative difference, iterations) and the `.vtu` the point array `temperature`.

## The heat solution

New module `rcfd_fem::conduction`. Weak form of `div(k grad T) = 0`: for each node `a`

`r_a = sum_e int k(T) grad N_a . grad T dV - int N_a q dA - int N_a h (T_g - T) dA + contact = 0`,

on the element's own functions, the rule of its mass matrix (full rank for one unknown per node, and exact for the quadratic change of `k` in a straight Tet10) and the face rules of the pressure load. Contact of resistance `R`: at each face point of the first surface, with the nearest point of the second (the search and the tolerance of `tie.rs`), `q = (T_1 - T_2)/R`; `+N_a q` goes to the first and `-N_b q` to the second. Both sets of functions sum to 1, so what leaves one enters the other to rounding, whatever the two meshes are.

`k(T)`: `K(T_n) d = -r(T_n)`, `T_(n+1) = T_n + d`, `K` symmetric positive definite, solved by the supernodal `L D L^T` of `rcfd-linalg`. End: `max |d| <= 1e-12 max |T|`; for a constant `k` the second step is one of iterative refinement with the same factors. More than 100 steps is an error. Between steps `k` keeps its end value outside its table; a final temperature outside it is refused, as `mat_table` refuses one.

Heat of a given temperature: the sum of `r_a` over its nodes. The functions sum to 1, so all heats sum to the residual of the free nodes; "in" is the sum of the positive ones, "out" of the negative ones.

Refused: a part (joined by elements and contacts) with neither a given temperature nor a film, since its level is free; an element without conductivity; two given temperatures at one node; a shell or beam; a contact whose surfaces share a node or lie apart.

## Closed forms, from first principles

- **Cylinder in series, per length.** `Q = (T_i - T_o)/(1/(2 pi a h_i) + ln(b/a)/(2 pi k_1) + R/(2 pi b) + ln(c/b)/(2 pi k_2) + 1/(2 pi c h_o))`; the temperature falls by `Q` times the resistances passed. a, b, c = 40, 50, 70 mm; k = 15, 45 W/(m K); h = 2000, 500 W/(m^2 K); gas 900, 350 K; R = 5e-4 m^2 K/W. The jump at the joint is 14 percent of the span.
- **Slab.** `k = k_0 (1 + beta (T - T_0))`. `int k dT` is linear in x: with `u = T - T_0`, `u + beta u^2/2 = (U + beta U^2/2) x/L`, `q = k_0 (1 + beta U/2) U/L`. k 10 to 40 W/(m K) over 300 to 900 K. A constant mean `k` would be off by 150 K at the middle in the worst case.
- **Thick cylinder, ends held (`eps_z = 0`).** Equilibrium `d(r s_r)/dr = s_t`, `s_r(a) = s_r(b) = 0`, `theta = T - T_ref`, `J(r) = int_a^r theta r dr`, `C = alpha E/(1 - nu)`: `s_r = C/r^2 ((r^2 - a^2)/(b^2 - a^2) J(b) - J(r))`, `s_t = C/r^2 ((r^2 + a^2)/(b^2 - a^2) J(b) + J(r) - theta r^2)`, `s_z = C (2 nu J(b)/(b^2 - a^2) - theta)`. With `theta = D ln(b/r)/ln(b/a)`: `J(r) = D/ln(b/a) (r^2 ln(b/r)/2 - a^2 ln(b/a)/2 + (r^2 - a^2)/4)`.
- **Clamped bar with tables**, sides free: `s = -E(T) int_ref^T alpha dT`. E 2.0, 1.8, 1.2e11 Pa and alpha 1.1, 1.3, 1.5e-5 at 300, 500, 900 K; from 300 to 700 K: E = 1.5e11, integral 5.1e-3, s = -765 MPa.
- **Linear field in a free body of constant alpha**: no stress, displacements quadratic in the coordinates (in Tet10 exactly).
- **Flux into one side, film on the other**: `T = T_g + q/h + q (L - x)/k`, linear, so exact in every element.

## Checks

New tests only, run hosted on Windows and Linux. Cylinders: a quarter, Gmsh 2.2 text of linear tetrahedra read with `mesh.quadratic = true` (straight edges), 32 divisions of the quarter. Errors of temperature are over the span of the gas or given temperatures, a harder measure than over the absolute temperature.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C1 cylinder of two materials: every nodal temperature over the span; heat flow | 0.5 %; 0.5 % | acceptance | 0.06 % (a chord lies 0.03 % of r inside its arc) | 8 | closed form |
| C2 heat in and out in C1, S1, S2, J1 | 1e-10 relative | acceptance | 1e-12 | 100 | code verification |
| S1 slab, `k` linear in T, 10 x 2 x 2 x 6 Tet10: every nodal temperature; heat flow | 0.5 %; 0.5 % | acceptance | 0.05 %; 0.02 % | 10 | closed form |
| S2 slab with a flux and a film, Hex8 and Tet10: every nodal temperature over the span | 1e-9 | exact in the elements; rounding | 1e-13 | 1e4 | code verification |
| J1 two blocks in series, faces 8 x 8 on 3 x 3 (nodes do not meet): temperatures; heat flow | 0.5 %; 0.5 % | that of C1 | 0.2 % (the coarse side takes its share by a sum of points) | 2 | closed form |
| T1 thick cylinder heated by the file's own heat solution, 12 x 32 x 1 x 6 Tet10: `s_r`, `s_t`, `s_z` at every node over the largest hoop stress | 2 % | acceptance | 0.6 % | 3 | closed form |
| B1 clamped bar with tables | 1e-9 relative | exact in the elements | 1e-12 | 1e3 | closed form |
| F1 linear field from a file in a free Tet10 body: largest stress over `alpha E D` | 1e-9 | exact in the elements | 1e-12 | 1e3 | closed form |
| L1 the file against the library's model of B1 and F1, and its heat solution against `conduction` called directly: displacements and temperatures | equal bits | acceptance | equal | exact | code verification |
| V1 the array `temperature` of the `.vtu` against the field; report extremes | equal | this ADR | equal | exact | code verification |
| X1 every refusal above, at its key with its line | all | acceptance | all | exact | input refusal |
| X2 `solid_check` with `temperature.file` outside the sandbox | refused | ADR 0873 D4 | | exact | input refusal |
| D1 the existing tests of solid cases with their digests of schemas and files, unedited | 0 failed | acceptance; rule 3 | 0 | exact | unchanged default output |

Negative control N1, in C1's test: the same closed form without the contact resistance is more than 0.5 % away from the result, so the check sees the joint. Planted fault MU1: the film on the diagonal of the matrix and in the residual halved; C1 must fail.

Decision: all met: done. A miss of J1, or of a check that the acceptance does not name: partial, with the miss as an ignored `*_known_miss`. A miss of C1, C2, S1, T1, L1 or D1: not merged as done, no limit changed.

## Not covered

Heat in time, radiation, heat sources in the volume, a resistance that depends on pressure or gap, direction-dependent conductivity, a film that varies over a surface, transfer of temperatures from a flow solution, temperature in modes, fatigue, contact or nonlinear analyses. The contact joins the heat only: the two parts are not joined mechanically. The tables are those of the user; none are supplied.

## Addendum 1: results of the first run (2026-12-27)

Two selected hosted runs of the three new test files at 274b9df7b: 52145731069 (Windows) and 52145733842 (Linux). In each, 10 tests passed, none failed, none was ignored. fmt and clippy passed in both.

**The measured numbers were not kept.** The tests print them, but the gate drops the output of a test that passes, and the logs and artifacts of both runs hold only the names, outcomes and times. Each test fails if any of its values is above its limit, so "met" below says that and no more. The estimates and margins of the table are not confirmed, least of all the 2 of J1.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 cylinder of two materials: temperatures; heat at the bore, the joint and the outside | 0.5 %; 0.5 % | not kept | yes, both systems |
| C2 heat in and out in C1, S1, S2, J1 | 1e-10 | not kept | yes, both |
| N1 the closed form without the joint is off by more than | 0.5 % | not kept | yes, both |
| S1 slab, `k` linear in T: temperatures; heat | 0.5 %; 0.5 % | not kept | yes, both |
| S2 slab with a flux and a film | 1e-9 | not kept | yes, both; in the library only |
| J1 blocks whose nodes do not meet: temperatures; heat | 0.5 %; 0.5 % | not kept | yes, both |
| T1 thick cylinder: three stresses | 2 % | not kept | yes, both |
| B1 clamped bar with tables | 1e-9 | not kept | yes, both |
| F1 linear field from a file | 1e-9 | not kept | yes, both |
| L1 bits of the library | equal | equal | yes, both |
| V1 `.vtu` and report | equal | equal | yes, both |
| X1 the refusals | all | all that the tests name | **in part**, see below |
| X2 sandbox | refused | refused, 1004 | yes, both |
| D1 existing solid case tests, unedited | 0 failed | | **not run** |
| MU1 the planted fault | C1 fails | | **not run** |

**X1 was tested less widely than registered.** The code refuses each analysis and table in one loop, but the test names only `modal`, `buckling`, `transient`, `nonlinear`, `fatigue`, `cyclic`, `reduction`, `mode_stress` and `load_only`. It left out `prestressed_modal`, `rotating`, `cyclic_modal`, `harmonic`, `direct_harmonic`, `time_stepping`, `random_vibration`, `radiated_sound`, `superelements`, `shell_sections`, `mesh.excluded_sets` and a shell. A flux was solved in the library but not from a case file. `solid_case_temperature_more_f1575.rs` is new and adds these, with the limits registered above (X1: all; S2: 1e-9 of the span, for the closed form and for the difference from the library). It has been compiled, not run.

Other deviation: S2 also runs on Tet4, which was not registered.

D1 and MU1 are in the list of the check of pull request 1534, which contains this work.

Decision by the registered rule: no limit was missed, but clauses of the acceptance have not been run ("cases without the new keys keep every byte", and part of the refusals), so **partial** (rule 8). It is done when D1, MU1 and the new test file have passed.

Size (actual): partial; 0; 0; 0; not measured

For the lead: roadmap entries. Status: partial.

> ADR 1669, 2026-12-27, partial: the solid case file takes a temperature field (uniform, from a file, or from its own steady heat solution) as a load of the static analysis, with tables of stiffness, expansion and conductivity over temperature, films, fluxes, given temperatures and a contact resistance. The closed forms (cylinder of two materials, slab, thick cylinder), the heat balance and the equal bits of the library passed on Windows and Linux at the limits of the acceptance; the measured values were not kept.

Gap:

> Not run yet: the existing solid case tests, which show that a case without the new table keeps every byte; the planted fault; and a new test file with the refusals that the first run left out (ten more analyses and tables, mesh.excluded_sets, a shell) and a flux given in the case file. No limit was missed.

## Addendum 2: the planted fault, the second test file and the measured numbers (2026-12-28, Windows, hosted run 52230854189)

The run kept the output of the tests, so the numbers that addendum 1 misses are here, for Windows.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 temperatures; heat at the bore, the joint and the outside | 0.5 %; 0.5 % | 0.020 %; 0.007 % | yes |
| N1 the closed form without the joint is off by more than | 0.5 % | 7.7 % | yes |
| S1 temperatures; heat | 0.5 %; 0.5 % | 0.15 %; 2.0e-13 | yes |
| S2 in the library; from the case file, against the closed form and against the library | 1e-9 | 3.0e-16; 2.2e-16 and 0 | yes |
| J1 temperatures; heat | 0.5 %; 0.5 % | 0.011 %; 9.0e-8 | yes |
| C2 in C1, S1, S2, J1 | 1e-10 | at most 1.7e-13 | yes |
| T1 radial, hoop, axial stress | 2 % | 0.66 %, 0.60 %, 0.18 % | yes |
| B1; F1 | 1e-9 | 1.5e-15; 2.9e-15 | yes |
| L1, V1 | equal | equal | yes |
| X1 with `solid_case_temperature_more_f1575.rs`: the analyses and tables that the first run left out, `mesh.excluded_sets`, a shell | all | all | yes |
| X2 | refused | refused | yes |
| MU1 the planted fault | C1 fails | `c1_c2_n1_l1_v1_the_cylinder_of_two_materials` fails | yes |
| D1 | 0 failed, unedited | 72 older files: 332 passed, 6 failed | **open**, see below |

The estimate of S1 was 0.05 %; it is 0.15 %, three times that, and within the limit by 3.4.

The six failures of D1 are tests of the digests of the schemas. Their constants are moved by F-1628, by ADR 1709, which is on the branch that ran; this item puts its table in a schema of its own. That they pass without F-1628 has not been shown by a run here. `solid_case_temperature_more_f1575.rs` has not run on Linux.

Decision: **partial** until D1 has passed.

## Addendum 3, 2026-12-31: D1 from the whole list

The check of pull request 1561 (run 52886436351, Windows, commit d88a3c4f6), whose merge brought this work to main, ran the whole list: 9680 tests passed, 0 failed.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| D1 the existing tests of solid cases with their digests | 0 failed | 400 tests in the files `solid*`: 355 passed, 45 ignored as before, 0 failed; no such file is missing from the list | yes |

The digests of the schemas are those that F-1628 moved (ADR 1709). This item has edited none of them. In that run they pass together, which closes what addendum 2 left open. The second test file and all other files of this item passed in it again, and the check of the planted faults is green.

Not shown: `solid_case_temperature_more_f1575.rs` has not run on Linux. No limit names a system for it.

By the registered rule (D1, the planted fault and the new test file have passed): **done**.

Size (actual): done; 0 further registrations; 0 heavy runs on the shared machine; 0 questions.

**For the lead: roadmap entries**

> F-1575: done, ADR 1669. A solid case takes a temperature field, uniform, from a file or from its own steady heat solution, as a load of the static analysis. All registered limits are met. The proposal is `docs/roadmap/proposals/1669-F-1575.json`.
