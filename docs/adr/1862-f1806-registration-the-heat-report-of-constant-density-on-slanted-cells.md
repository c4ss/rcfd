# ADR 1862: F-1806 registration: the heat report of constant density on slanted cells

- Status: registered 2027-01-01, before any code of this item
- Item: F-1806
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): one function, one test file; 0; 0; 0; 20000

Brief: [docs/adr/briefs/f1806-the-heat-report-of-constant-density-on-slanted-cells.md](briefs/f1806-the-heat-report-of-constant-density-on-slanted-cells.md)

## The fault

`reports.<name>.type = "heat_flow"` with constant density and without solid zones reads `EnergySolver::heat_flow_out` or `heat_flow_out_var`: `-k dT/dn |S|` with the slope from the cell centre to the face. On a face with a given temperature and a cell slanted to it, the equation has the further part `k_cond K . g` of [ADR 1861](1861-f1805-registration-the-flux-report-of-a-scalar-on-slanted-cells.md) there (`K` the part of the area along the face, `g` the gradient in the cell). The report leaves it out. The heat with solid zones (`cht::conductive_face_flows_opt`) and the heat of a gas (ADR 1797) have it already.

## What a repair would move (by reading, before any code)

Nothing moves on cells that stand square on the wall, with `upwind`, `central` and `blended`, or where the temperature does not change along the wall. Every reader of today's functions in the repository:

| Reader | Mesh | Moves |
|---|---|---|
| `rcfd-fv/tests`: `coupled_open`, `diag_cavity_ra1e6`, `natural_convection`, `transient_buoyancy`, `validation_natural_convection`, `varden_limits` (`wall_gradient`) | boxes | no; `wall_gradient` itself is not changed either |
| `rcfd-api/tests`: `properties`, `radiation`, `report_conductivity`, `tabulated_properties`, `thermal_extras_case`, `transient_energy`, `zone_sources`, `f249_warm`, `f249_default_bits` | `box_2d`, `channel_2d` | no |
| `rcfd-cli/tests`: `study_w20c`, `map_warm_f329`; `python/tests/test_rcfd.py` | `box_2d`, `channel_2d`, `cavity_2d` | no |
| `rcfd-cli/tests/wiring.rs` `w3` | `nozzle_2d` (slanted) | no: the case is only validated, not run, and it is a gas |
| `rcfd-api/tests`: `cht_case`, `cht_flows_f289`, `coupled_cht`, `coupled_solids_f1275` | solid zones | no: the other function |
| example cases `heated-cavity-ra1e3`, `-ra1e4` | `box_2d` | no |
| `radiation.rs`, Rosseland wall flow (`wall_gradient`) | its tests are on `channel_2d` | no, but it has the same gap |

So no test, example or golden is expected to move. What moves is the printed heat of users' cases on tetrahedra, or on other slanted cells, at a wall whose temperature is given and changes along the wall. Row H5 gives sizes.

## Design

- **D1.** `EnergySolver::solved_heat_flow_out(patch, k_of_t)` stands beside today's functions: today's sum plus the part along the face from `scalar::slanted_boundary_slopes`, with the conductivity the report takes. Today's functions keep their bodies.
- **D2.** No caller changes in this item. Which printed values may change is the maintainer's decision; the change of the callers is given to the lead as a patch.
- **D3.** Only where the convection scheme has a gradient, and not on faces with a slant below 1e-12, as in ADR 1861.

## Checks

Box of tetrahedra of ADR 1670, 4 bricks a side; the layers of wedges of ADR 1861.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| H1 | a temperature linear in all three directions put in: heat through each side against the exact one | 1e-10 of the largest | as F1 of ADR 1861 | not stated | code verification |
| H2 | solved, temperatures on all sides not linear along them, a source, no flow: heat through all sides minus the source | 1e-9 of the sum of the heats | as F2 | not stated | code verification (conservation) |
| H2c | H2 with today's function | at least 1e-4 | shows that H2 can fail | unknown | code verification (control) |
| H3 | H2 with a conductivity that depends on the temperature | as H2 | D1 | not stated | code verification (conservation) |
| H4 | wedges square on the wall, a box, and the tetrahedra with `upwind`: today's function | the same bits | D3 | exact | unchanged default output |
| H5 | change of the wall heat on the tetrahedra of H2 and on wedges leaning by 20 degrees, with a uniform wall and with a wall whose temperature changes along it | reported | | not stated | code verification |
| H6 | all tests and goldens that exist | unedited, green | D2 | not stated | unchanged default output |

**Planted fault.** The part left out (H1 and H2 must fail).

**Decision rule.** The function is done when H1 to H4 and H6 hold. The item stays partial until the maintainer has decided on the callers.

**Not covered.** The Rosseland wall flow. Walls with a wall function for the temperature, where the diffusivity at the face is not `k`; that is for F-1796.

## Amendment 1 (2027-01-01): the Rosseland wall flow comes in, and a run with the callers changed

Order of the lead, before any run of this item. The radiative wall flow of the Rosseland model (`Radiation::wall_flow_out`) is the same sum with another conductivity, and its diffusion is in the same equation. So the same part is missing.

- **D4.** `Radiation::solved_wall_flow_out` stands beside today's function: for Rosseland, today's sum plus the part along the face with the radiative conductivity of the face; for P1 today's value. The wall condition of P1 is a mixed one, and there the equation has no such part.
- **D5.** The patch for the callers holds `Simulation::radiative_heat_flow` too, so that there is one question for all printed wall heats.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| H7 | H2 with Rosseland radiation (temperatures of 400 to 1000 K, both kinds of conduction of like size): conduction and radiation through all sides minus the source | 1e-9 of the sum of the heats | as H2 | not stated | code verification (conservation) |
| H7c | H7 with today's functions | at least 1e-4 | shows that H7 can fail | unknown | code verification (control) |
| H8 | the tests that read a printed wall heat, unedited, with the patch of the callers on, hosted | green | the table above, which was only read | exact | unchanged default output |

Decision rule: H7 is asked for as well. H8 goes to the maintainer with the sizes of H5; a red test there is named, not repaired.

## Amendment 2 (2027-01-02): results

Hosted run 53240808197 (Ubuntu), a branch for measuring only, with the callers changed. Each row is a solved field whose exact flux is known; both fields have given values on all sides. "Straight" rises evenly in two directions, "curved" is `sin(pi x) sinh(pi z) / sinh(pi)`. The report of a scalar and the heat report have the same numbers.

| Mesh | Field | Wall | Today's report | With the part along the face |
|---|---|---|---|---|
| tetrahedra, 384 / 3072 / 10368 cells | straight | bottom | +19.6 / +19.3 / +19.9 % | 0 |
| | straight | top | +19.6 / +19.4 / +20.0 % | 0 |
| | curved | bottom | +1.0 / +0.4 / +0.1 % | +3.4 / +1.4 / +0.4 % |
| | curved | top | +1.9 / +5.2 / +2.5 % | -6.1 / -1.9 / -1.0 % |
| wedges leaning by 20 degrees, 512 / 2048 cells | straight | bottom and top | +14.6 / +14.6 % | 0 |
| | curved | bottom | +0.3 / -0.0 % | +0.4 / +0.1 % |
| | curved | top | -3.2 / -3.7 % | +0.3 / -0.1 % |

- Today's error on the straight field does not get smaller with finer cells. The repaired report has none there, and its error on the curved field falls with every finer mesh.
- **The repaired value is not nearer in every row.** On the curved field it is further off at the bottom on every mesh, and at the top on the coarsest tetrahedra. What is reported then is the flux that was solved, with the error of the solution on that mesh; today two errors cancel in part.

**H8.** Twenty test files that read a printed wall heat, or run cases that do, ran unedited with the callers changed, with the new tests of this item: 129 of 132 tests passed. `numbers_f1806` fails on purpose. `h7_...` failed on its own case text, which did not switch the temperature on; H7 and H7c are not judged yet. `f249_default_bits::v0b_default_maps` failed too, in both of its recorded values, and only one of the two is known:

- The k-epsilon channel has no temperature. Its value is that of the full Linux gate 49811006578 of 2026-12-16 (0xe1140eaea17d0544), before this item; ADR 1143 lists the test for it.
- **The heated channel moved.** In that older run it had the recorded value, 0x6c29bcc114a1784d; with the callers changed it has 0x78f1175cbd5d67fd. Its cells are square and its scheme is `upwind`. For a constant conductivity today's report multiplies the sum over the faces by it, and the new function multiplies each face. The wall heat is -0.0599458236053065 W instead of -0.059945823605306474 W. So the table above, "no test is expected to move", does not hold for the callers as they were, and H8 is missed.

## Amendment 3 (2027-01-02): a constant conductivity keeps the order of today's sum

Registered before its code. H4 compared only with `heat_flow_out_var`, so it could not see this.

- **D6.** `EnergySolver::solved_heat_flow_out_k(patch, k)` starts from `heat_flow_out(patch, k)` and adds the same part along the face. The callers take it where the conductivity is one number.
- **D7.** The patch for the callers is split: conduction (`heat_flow`) and the radiative flow of Rosseland (`radiative_heat_flow`), which waits for H7.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| H4b | the cases of H4, constant conductivity: `solved_heat_flow_out_k` against `heat_flow_out` | the same bits | D3 | exact | unchanged default output |
| H9 | tetrahedra of H1, constant conductivity: `solved_heat_flow_out_k` against `solved_heat_flow_out` | 1e-12 of the largest heat | rounding of two orders of one sum | not stated | code verification |
| H8b | H8 again with the new callers; on Linux the heated channel of `v0b_default_maps` by its value | green; 0x6c29bcc114a1784d | H8 | exact | unchanged default output |
