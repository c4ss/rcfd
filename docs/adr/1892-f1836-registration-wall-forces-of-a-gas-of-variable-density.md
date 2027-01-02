# ADR 1892: F-1836 registration: wall forces of a gas of variable density, and reports that vanish

- Status: REGISTERED 2027-01-02, written before any code of F-1836 and before any run of its checks
- Item: F-1836
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`, version 10
- Branch `f1836-wall-forces-of-a-gas`, from main at 1be783a73

Size (agent): done; 0; 0; 0; 72000

Brief: [docs/adr/briefs/f1836-wall-forces-of-a-gas.md](briefs/f1836-wall-forces-of-a-gas.md)

## What is wrong

A case with `fluid.density = "ideal_gas"` and a report of type `force` passes `rcfd check` and runs. The report is then nowhere: not in `monitors.csv`, `monitors.json` or `report.html`, and nothing is said. `Simulation::eval_report` returns an error for it and the run drops the error. The same happens to every report that cannot be worked out, whatever the solver. Friction in a gas cannot be read at all.

## Design

- **D1. Force and moment in a gas** (`ideal_gas` and `real_gas`, both modes): the integral over the patch that constant density has, with the dynamic viscosity of each wall face in place of `rho nu`. That viscosity is the law of the gas at the wall temperature plus, with `k_omega_sst`, the eddy or wall-function viscosity that the momentum equation took on this face.
- **D2. The components** mean what they mean at constant density: `total`, `pressure`, `viscous`; `*_effective` always with the turbulent part, `*_molecular` never. The term `-2/3 mu div(u)` is left out: at a resting wall of a settled flow `div(u)` is zero, since `div(rho u) = 0` and `u = 0` there.
- **D3. Pressure** counts from `fluid.reference_pressure`, in both modes. A force is then that of the gas inside against a surrounding at this pressure, which is what a constant-density run with gauge pressures gives. The thermodynamic pressure of a closed low-Mach domain is in it.
- **D4. Slanted cells.** The momentum equation of the gas corrects the shear of a wall cell whose centre is not on the normal of its face, whenever the convection scheme has a gradient. The report does the same then, so it is the force that the flow feels. At constant density the report does this only with `solver.wall_loads.cell_offset = "corrected"`. Two such runs on slanted cells compare fairly only with that key set in the constant-density one; the case page says so. `solver.wall_loads` stays refused for a gas, which existing tests hold.
- **D5. Refused for a gas:** `force_coefficient`, because the density in its reference pressure is not one number in a gas; the message says to divide a `force` by it in an `expression` report. Also the component `total_second_order`, which assumes one viscosity.
- **D6. `vector_flux` in a gas** is given: the momentum that the mass flux carries through a patch, with the velocity that the momentum equation has on its faces. With D1 a user can then close the momentum balance.
- **D7. No report vanishes.** What the solver can never give is refused by the check, all of it at once: the above, and for `multiphase.enabled` the eight kinds that assume one density and failed only during the run. The explicit compressible solver already refuses its kinds. Any other failure is told once while the run goes on, with the name of the report and the reason, and is listed in `report.html`. An `expression` is told at the end only, since its inputs may have no value in the first iterations. Means with a flow that cancels keep their own form (ADR 1791).

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B1 | laminar channel of gas, one temperature, `low_mach`: wall force against pressure, momentum and viscous force at inlet and outlet, over the wall force | 1e-8 | tolerances.md, one discrete problem by two routes | 1e-10 | 100 | code verification |
| B2 | the same with `k_omega_sst` and a wall function | 1e-8 | as B1 | 1e-10 | 100 | code verification |
| B3 | heated walls, density falling by a third along the channel, `compressible` mode, viscosity by Sutherland | 1e-8 | as B1 | 1e-10 | 100 | code verification |
| B4 | B1 on cells slanted along the wall, `linear_upwind` | 1e-8 | as B1 | 1e-10 | 100 | code verification |
| B5 | control: B4 without D4 | off by more than 1e-4 | the row it controls | 1e-2 | 100 | code verification (control) |
| C1 | gas of one temperature against constant density, `k_omega_sst`: total, pressure, viscous and molecular force and the moment, over the total force | 1e-8 | tolerances.md, one discrete problem by two routes; K1 of ADR 1646 | 1e-10 | 100 | code verification |
| C2 | closed box, `low_mach`, all walls from T0 to T1: pressure force on one wall against `p0 (T1/T0 - 1) A` | 1e-6 | tolerances.md, closed form | 1e-9 | 1000 | code verification |
| M1 | moment about two origins: the difference against the arm times the force | 1e-12 | tolerances.md, only rounding | 1e-15 | 1000 | code verification |
| R1 | each refusal of D5 and D7 at its key and by its words, several reports in one answer | as said | D5, D7 | as said | exact | code verification (behaviour) |
| N1 | a report that fails during the run: one warning with name and reason, in `report.html` too, and the run ends as it would without | as said | D7 | as said | exact | code verification (behaviour) |
| A1 | `baseline_hashes` | unedited, green | rule 3 | green | exact | unchanged default output |

**Planted fault.** The wall faces get the laminar viscosity only: B2 must fail.

**Decision rule.** Done when every row holds. Another row than A1 missed: partial, with the miss named. A1 missed: nothing is merged.

**Not covered.** Loads on moving bodies and the surface file of `postprocessing` for a gas; the turbulent normal stress `2/3 rho k` at the wall, which constant density leaves out too; comparison with measured friction (ADR 1646 has it for the model).

## Sources

None outside the repository: ADR 0164, 0166, 1583, 1646, 1791. The stress is that of a Newtonian fluid.

## Amendment 1, 2027-01-02: the gradient along the wall, before any run

The integral of constant density adds the transposed gradient `grad(u)^T n` to the shear and takes its part along the wall from the wall cell. At a resting wall that part is zero, but the wall cell of a developing flow does not have it at zero, and the momentum equation does not have it at all. B1 to B4 could not close with it.

- **D4 goes further.** The gas takes that part from the velocity of the wall itself ([ADR 1313](1313-f1271-registration-the-wall-velocity-stress-in-loads-reports-and-wall-files.md)) always. Its force is the one that constant density gives with `solver.wall_loads = { stress = "wall_velocity", cell_offset = "corrected" }`. The constant-density default can differ where the flow develops, turns or meets slanted cells.
- **C1** sets these two values in the run of constant density. Its limit stays.
- At an inlet of uniform velocity the report holds the normal part twice (`dn + n (n . dn)`), the momentum equation once. B1 to B4 therefore take half of the viscous force reported there.

## Amendment 2, 2027-01-02: with a free surface a warning in place of a refusal, before any run

D7 would have refused eight report types with `multiphase.enabled`. Such a case ran until now, with the reports missing and no word about it, and would stop. That is a change of behaviour that only the maintainer can allow, so:

- **D7 for a free surface.** The check does not refuse them. **SV337** (warning, `output`, at `reports.<name>.type`) names each report that will stay empty. The run tells it once more, as for every other report it cannot work out, and `report.html` lists it. What the check refused before stays refused: the coefficients of an opening, and `y_plus`, the eighth of the types, since it needs a turbulence model and a free surface has none. So SV337 is for seven types.
- **R1** keeps the refusals of the gas (D5). New rows in its place:

| ID | What is measured | Limit |
|---|---|---|
| R2 | a case with a free surface and all seven types: the check accepts it and gives SV337 once at each; without the reports no SV337 | exact |
| N2 | the same case runs to its end; each of the seven is told once, in step 1, and stands in `report.html` | exact |

**Cases of the repository with a free surface and one of the eight types: none that runs.** Searched: every Rust, TOML, JSON, Markdown, Python and JavaScript file that names `multiphase`. Two tests put `[multiphase]` into a case with such a report, `periodic_ddt_key_f1397` (K3, `moment`) and the one of `opening_reports_f1499` (whose type is a coefficient, refused before). Both only ask for the refusal of another key and start no run.

The documentation already called the types refused. For these seven it was wrong: only the evaluation during the run refused them. It now says what happens.

## Amendment 3, 2027-01-02: a warning for the gas too, before any run

The reason of amendment 2 holds for the gas as well: a case with `force_coefficient` or the component `total_second_order` ran until now without that report. So D5 no longer refuses these two. SV337 names them before the run with the reason, at `type` or `component`, the run tells each once, and `report.html` lists them. What the check refused before stays refused. No case that ran before this item is refused by it.

R1 changes from a refusal to this, and N3 joins it:

| ID | What is measured | Limit |
|---|---|---|
| R1 | a gas with both reports: the check accepts it and gives SV337 once at each key with its reason; without them no SV337 | exact |
| N3 | the same case runs; each of the two is told once, in step 1, with its reason, and stands in `report.html` | exact |

## Amendment 4, 2027-01-02: first results, one miss, and two wrong inputs of the tests

The case texts of the rows, run by hand with the program built from 924329973 (Windows, one thread). The tests themselves run with the checks of the pull request.

| Row | Result | Limit | |
|---|---|---|---|
| B1 | 3.0e-13 | 1e-8 | holds |
| B2 | 5.0e-13 | 1e-8 | holds |
| **B3** | **4.1e-5** | 1e-8 | **missed** |
| B4 | 2.4e-13 | 1e-8 | holds |
| C1 | 2e-12 at most, of total, viscous, molecular, force across and moment | 1e-8 | holds |
| C2 | 9e-13 | 1e-6 | holds |
| M1 | 2.7e-16 | 1e-12 | holds |
| R1, R2, N1, N2, N3 | as said | exact | hold |

**Why B3 misses.** Not by the force. In the compressible mode a settled run with the default `fluid.pressure_upwind = "predicted"` does not close the mass of its cells ([ADR 1705](1705-f1624-registration-the-old-upwind-pressure-of-the-variable-density-solver.md)). Here the continuity error stands at 9.4e-4 from iteration 10 to 6000, and that mass takes its momentum with it. The limit stays, and so does the miss. A new row shows the force without that error:

| ID | What is measured | Limit | Result |
|---|---|---|---|
| B6 | B3 with `fluid.pressure_upwind = "flux"` | 1e-8, as B3 | 1.1e-15, continuity 4e-13 |

B6 was written down after its first run by hand, so it explains the miss and does not replace B3.

**Two wrong inputs, corrected in the test, limits unchanged.** C2 compared with the area 1, but the face of `box_2d` there is 1 high and 1/8 deep; the test now takes the area from the mesh, as the row says ("times A"). N1 had no conditions on three of its walls, and the check refused the case.

**Decision.** Partial, because of B3.

## Amendment 5, 2027-01-02: a pipe of tetrahedra, checked by the lead

Not a registered row. A pipe of 10,926 tetrahedra, Reynolds number 25,000, `k_omega_sst`, a gas of one temperature in the low-Mach mode against constant density. Both with `linear_upwind_gradient = "point_neighbours"`, `velocity_correction = "face_flux"` (for a gas: F-1830, ADR 1886) and no limiter; constant density with the two values of `solver.wall_loads` of amendment 1. The program is a joined build of F-1830 and this item.

| Wall force along the pipe | Gas | Constant density |
|---|---|---|
| The lead's runs | 9.630491034e-2 N | 9.630491033e-2 N |
| Repeated by the agent, stricter residual target | 9.630491034227e-2 N | 9.630491034225e-2 N |

The repeat agrees to 1.4e-13 in the total force, 1.9e-13 in its viscous part and 1.0e-11 in its pressure part. The gas run stood at `res_u` 5.7e-15 and still ended as not converged, with `res_T` at 1: the temperature is the same everywhere, and its residual is rounding divided by rounding. That is the open point of ADR 1875, not of this item.
