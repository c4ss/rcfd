# ADR 1553: F-1317 registration: the boundary pressure right after a restart

Status: **REGISTERED 2026-12-25, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25 (given as text). Rules: `docs/process/agent-rules.md`, version 8. It follows up a remark in [ADR 1501](1501-f1394-registration-which-flow-the-small-fan-keeps-on-a-finer-mesh.md) (F-1394): right after a restart `boundary_field("p")` gave -41.5 Pa at a `radial_equilibrium_outlet` whose file holds -8.8 Pa. The restart file is that of [ADR 1395](1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md) (F-1317), hence the parent.

Size (agent): done; 0; 0; 1; 200000

## What the code does

- **The file is right.** `save_restart` writes the cells, the flux and what the next iteration reads: `bc.<patch>.p` (the relaxed pressures of `vent`, `total_pressure_inlet` and `radial_equilibrium_outlet`; the pressure of `target_mass_flow_outlet`), `bc.<patch>.u` (`opening`, and `pressure_outlet` with total backflow) and `lumped.<name>` (network outlet, fan boundary).
- **The memory is restored, the condition is not.** A new simulation calls `Catalogue::refresh` once while it is built, with the *initial* field, and so sets the conditions on `u` and `p`. A restart puts the file's values into the memory (`p_old`, `p_t`, `p_used`) but does not set the condition of `p`. Until the next `refresh`, which is in the first iteration, the patch shows the pressure of the initial field.
- **Touched**: every patch whose pressure follows the flow, not only radial equilibrium: the four kinds above, `opening`, `pressure_outlet` with `backflow_pressure = "total"` or `pressure_average = "area"`, the network outlet and the fan boundary. **Not touched**: a plain fixed outlet, and `pressure_outlet` with one static pressure.

**Who reads it before the first iteration.** `boundary_field("p")` and `pressure_face_values`: reports on a patch (`area_average` and the like, forces on such a patch), surface output, gradients near the patch. A user gets there with a restart that takes no step: `run.headless` with `continue_from` and `max_steps = 0`, then `report.evaluate` or `out_dir`; `rcfd run --continue-from` that a stop file or `--max-elapsed` ends at once; the library. `rcfd run --max-steps 0` is refused.

**Does the first iteration start from it?** In a step the order is: turbulence sweep, rheology, sources, components, `refresh`, `iterate`. `refresh` reads the restored memory and the velocity, never the condition of `p`; so for most cases no. Two readers come before it:

| Reader | Reads | Wrong after a restart when |
| --- | --- | --- |
| `set_wall_driving` (`k_epsilon` with `wall_function = "non_equilibrium"`) | the gradient of `p` with its boundary values | a patch above |
| the turbulence sweep, and `[rheology]` | the strain rate, with the boundary values of `u` | the *velocity* condition follows the flow and is not in the file: `outflow`, `mass_flow` with a source patch, `pressure_outlet` with `backflow_direction = "normal"` or `prevent_reverse_flow` |

In these cases I expect the continued run to differ from the uninterrupted one. ADR 1395 promises equal bits, and its tests hold none of them.

## Design

**D1.** After the state is restored, the steady catalogue sets the condition of `p`: from the memory where the file holds it; for `opening` and `pressure_outlet`, which hold none, by the rule of `refresh` from the restored fields (that is the value of the next iteration; it equals the last one at convergence). The network outlet and the fan boundary set theirs from the memory, in steady and transient runs. Nothing in the file changes, nor the condition of `u`.

**D2, no bit of a continued run changes.** With `non_equilibrium` wall functions D1 would change the first turbulence sweep, to the better. The lead's task keeps such a change for the maintainer's word. There D1 is left out, and the reported value stays as it is now. The same holds for the velocity conditions in the table: measured, not repaired.

## Checks

12 steps, a file, a new simulation that loads it. Small channel and annulus of `tests/f1317` (160 and 720 cells).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | radial equilibrium, vent, total pressure, target mass flow, network, fan boundary (steady); network (`piso`): `boundary_field("p")` after loading against the run that wrote the file | equal bits | the file holds the value (ADR 1395 D1) | equal | exact | code verification |
| P2 | `opening` with inflow, `pressure_outlet` with total backflow, with the area average: the same after 3000 steps, largest difference over the largest pressure | `<= 1e-8` | tolerances.md, two routes | 1e-12 | 1e4 | code verification |
| P3 | what a user reads: `run.headless` to 12 steps, then `continue_from` with `max_steps = 0`, report `area_average` of `p` at the radial outlet, against the report of the first run | equal | as P1 | equal | exact | code verification |
| P4 | P1 without D1: size of the error over the pressure range of the patch; printed | - | the finding | - | - | code verification |
| B1 | every case of P1, P2: 12 more steps after loading against the uninterrupted run, all fields and the flux; the file saved again after loading | equal bits | ADR 1395, B1 to B4 | equal | exact | unchanged default output |
| B2 | the existing `laminar_restart_f1317`, `turbulent_restart_f1314`, `bc_catalogue`, `lumped`, `baseline_hashes` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| N1 | `k_epsilon`, `non_equilibrium`, with a vent and with a total-pressure inlet: continued run against the uninterrupted one after 1 and 12 steps; with D1 left out as in D2; and again with D1 applied; printed | - | second question of the task | differs; equal with D1 | - | code verification |
| N2 | `outflow` with `k_omega_sst` and with `[rheology]`: the same; printed | - | the same | differs | - | code verification |

N1 and N2 stay as ignored records `*_known_miss` with the assertion of equal bits. The values with D1 applied in N1 come from a scratch run without the guard.

**Mutation**, committed: D1 is not called. P1 must fail.

Tests: `crates/rcfd-api/tests/restart_boundary_pressure_f1317.rs`. Runs: one hosted job.

## Decision rule

**done** if P1 to P3, B1 and B2 are met and the mutation is caught. If N1 or N2 shows a difference, it is a second defect, which this record does not repair: it goes to the lead as a choice, with a proposal for an item. If B1 or B2 misses, D1 is not proposed.

## Not covered

A restart onto another mesh, `interpolate_from`, a steady file that starts a transient run: there the conditions start from the initial field, and the first iteration blends them in. That is a start, not a continuation.

## Amendment 1 (2026-12-25, after the first run, before the code and the run it describes)

First run: hosted 51778634249, ubuntu-24.04, code of commit 3b1404460. Met: P1, P3, B1 for the cases of P1, B2, the mutation. **P2 missed**: `opening` 5.06e-2 against 1e-8, the same number with and without D1; its other two cases were not reached. This stays recorded.

**Cause.** ADR 1395 restores the velocity of such a patch as a *fixed* velocity. The pressure of a boundary with a fixed normal velocity is taken from the cell, whatever the condition of `p` says (`pressure_bc`). So the patch shows the cell pressure until the first `refresh`. It concerns `opening` and `backflow_pressure = "total"` only, the patches with a `.u` section.

**D3.** For these patches the velocity condition of `refresh`, from the restored fields, takes the place of the fixed one, but only if it gives the held face velocities bit for bit. Then nothing that reads the velocity sees a difference. Where one face differs (it turned from inflow to outflow in the last iteration) the fixed velocity stays and the patch shows the cell pressure, as now.

P2 and B1 run again with unchanged limits. The files, the other rows and the decision rule are unchanged, except that a second miss of P2 makes the outcome partial.
