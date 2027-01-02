# ADR 1899: F-1843 registration: a steady run with a gas is saved and carried on

Status: **REGISTERED 2027-01-02, written before any code of F-1843 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1843-saved-state-of-a-gas](briefs/f1843-saved-state-of-a-gas.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the main branch.

Size (agent): done; 0; 0; 0; 120000

## What happens today

A steady `simple` or `simplec` run with `fluid.density = "ideal_gas"` writes no restart file. Its warning lists "steady SIMPLE/SIMPLEC ... laminar or with k_omega_sst" as supported, which is what the run is, and does not name the gas. A stopped run is lost. Reported by a user.

## The state carried from one iteration to the next, read from the source

| State | Needed by the next iteration | In the file |
| --- | --- | --- |
| `u`, `p`, `T`, mass flux `phi`, iteration number | everything | yes |
| density of the cells | `fluid.relax_density` below 1; momentum, gravity | yes |
| volume flux of the last iteration | the deferred part of the density at the faces | yes |
| thermodynamic pressure of every space, mass kept in a closed domain, reference density | density; the level; gravity | yes |
| `body_ratio` | wall pressure with gravity and `simplec` | yes |
| `k`, `omega`, eddy viscosity of cells and wall faces, whether a sweep was made | the model | yes |
| `F1`, wall viscosity, `u+`, `y+`, heat diffusivity of the eddies and the last change of the model | no; outputs read them before the next iteration | yes |
| speed through the faces of an inlet of given mass flow | no; outputs read it | yes |
| a note that gas came in through an open face | no; the words of a diverged run | yes |
| total enthalpy | `compressible` mode only | no, that mode writes no file |
| gradients, limiters, omega at the walls, which cells hold omega, other boundary values | made anew in every iteration | no |
| residual history, run-time watches | messages only | no, as at constant density |

The point gradient and the flux correction that F-1830 adds keep nothing between iterations either (confirmed by its author). A later state gets a named array of its own in `varden/restart.rs`.

## Design

- **D1, a kind of its own.** `meta.kind = "rcfd-gas-checkpoint"`, version 1, in the same container with the same mesh section. An older rcfd refuses it ("not an rcfd simulation checkpoint") in place of dropping the gas in silence, the reason of ADR 1383 D2. Files of constant density take the code of today and keep their bytes.
- **D2, which runs.** `low_mach` mode, `simple` and `simplec`, laminar and `k_omega_sst` (the gas takes no other model), with or without heated walls and gravity. Refused by name: `solver.algorithm = "pimple"`, `fluid.mode = "compressible"`, `fluid.density = "real_gas"`, and what else the run holds that the file does not (particles that act on the flow, a mixing plane, a moving or adapting mesh).
- **D3, a file of the wrong kind** is an error and leaves the run as it was: gas into constant density and the reverse; laminar into `k_omega_sst` and the reverse; another mesh (no transfer, as for the turbulent files of ADR 1383), into a run in time or `compressible`. `--continue-from` and `--restart-from` do the same with such a file.
- **D4, other gas data.** The constant-density file does not record its fluid. This one does, since the density, the level and the kept mass in it follow from the data of the gas. `fluid.gas_constant`, `fluid.gamma` and `fluid.reference_pressure` must be those of the file, else an error that names the key and both values. Any other `fluid.*` key that differs (viscosity, conductivity, relaxation, schemes) is a setting one may change on purpose: the run goes on, and one warning (`kind = "restart_gas_data"`) and the report name the key and both values.
- **D5, the warning.** For every run without a file it says "this run cannot be restarted, no restart file is written:" and the setting that is the reason. The list of supported runs goes. Its occasions stay as they are.
- **D6, what else a run in time or `compressible` mode would cost**: see the results.

No default changes, and no result of a run changes.

## Checks

"Bits": N iterations in one go; N/2, file, a new simulation takes the file and makes N/2. Compared as bits: every cell field (`ux uy uz p T rho mach p_abs k omega nut y_plus`), the mass flux, every boundary value, residuals and number of every later iteration, every later monitor value, every report, and the file written at the end. After loading, before an iteration: cell fields, flux, and the file written again. Row 1 is "Bit-identity" of [the tolerance table](../process/tolerances.md).

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| B1 | bits, channel, gas, N = 24, each of `simple`, `simplec` with each of laminar, `k_omega_sst` with each of adiabatic, heated walls | 0 differing | row 1 | 0 | exact | code verification |
| B2 | bits, closed box with one warm and one cold wall and gravity, `simple` and `simplec` | 0 | row 1 | 0 | exact | code verification |
| B3 | bits, heated channel, `k_omega_sst`, with `fluid.relax_density = 0.6`; with a limited `linear_upwind`; with an inlet of given mass flow; with a heat source and friction heat | 0 | row 1 | 0 | exact | code verification |
| B4 | B1 heated and B2, `simplec`, in pools of 1 and of 2 threads | 0 in each pool | row 1 | 0 | exact | code verification |
| B5 | through the program: `--max-steps`, then `--continue-from` and `--restart-from`, against one go, heated `k_omega_sst`, `--checkpoint-every`: the last `restart.rcfd` and `solution.vtu` | equal bytes | row 1 | equal | exact | code verification |
| N1 | each array that the table says the next iteration needs, set off by 1e-3 of itself in the file: the run carried on differs, in at least one case of B1 to B3 | differs, each | the table above | differs | exact | negative control |
| N2 | each array cut by one value, and each left out: refused with its name, the run unchanged | refused | D3 | refused | exact | code verification |
| W1 | every pair of D3, both ways of loading: an error that names the setting or the mesh, the run unchanged | refused | D3 | refused | exact | code verification |
| W2 | D4: each of the three keys refused; another viscosity goes on with one warning and the entry in the report | as said | D4 | as said | exact | code verification |
| W3 | the warning of a stopped run names the setting: gas in time, gas `compressible`, real gas, `multiphase`, `compressible`, `coupled`, another turbulence model, energy with a turbulence model, energy in time, scalars in time, statistics, fractional step; and it holds no list of supported runs | as said | D5 | as said | exact | code verification |
| O1 | files at the end of runs at constant density (laminar steady, with energy, `k_omega_sst`, `k_epsilon`, `piso`), program of the main branch against this one; each program carries on the other's | equal bytes | D1; row 1 | equal | exact | unchanged default output |
| O2 | unedited and with 0 failed: `baseline_hashes`, the restart tests of four crates, `particle_run`, the tests of the gas solver | 0 failed | rule 7 | 0 | exact | unchanged default output |
| P1 | planted fault: the volume flux of the file is not taken; B1 falls | caught | rule of the mutations | caught | exact | negative control |
| P2 | planted fault: the eddy viscosity of the wall faces is not taken; B1 falls | caught | as P1 | caught | exact | negative control |

O1 needs the program of the main branch, so it runs in the hosted check once and is recorded.

If a piece cannot give bits, the addendum says which and why; the limit stays.

## Amendment 1 (before the first judging run)

The cases of the rows were run through the program on a local machine first, as a trial. Three of them were no cases. No limit changes.

- **B1, `simple`, laminar, adiabatic** left the numbers at iteration 15 in one go, without any file: the pressure relaxation was the default. The channel and the box now name `solver.alpha_p`, 0.3 with `simple` and 1.0 with `simplec`. A run that diverges writes no file at its end, as at constant density.
- **W1 and O1, `k_epsilon` (and `k_omega_sst` in O1) at constant density**: the moving lid needs a `turbulence_length`, without it the case is refused. It has 0.07 now.
- **W3, "energy with a turbulence model"** goes: the check of the case refuses `k_epsilon` with energy at constant density, so no run gets as far as the warning.

## Amendment 2 (after the first judging run, before the second)

Run 1, Windows, commit 8046a2f2b. Met: B1 to B5, N2, W1, W3, O1, P1, P2 (the file passes without each fault), the tests named in O2 that the run holds, clippy. **Two misses, N1 and W2.** Neither is in the program, which stays as it was.

- **N1, `body_ratio`: no case reads it.** The table above is wrong there. The ratio goes into the wall pressure of the next iteration and from there only into the gradient of the velocity correction without a body force. With gravity, the one case that has the ratio, that correction takes another path. So no number of a steady `low_mach` run follows from it. It stays in the file, since the solver keeps it between iterations and a later change may read it. N1 no longer names it; the other 14 entries were each read by at least one case.
- **W2, the text of the warning.** The test looked for "7e-5, in the file 6e-5", the warning says "0.00007, in the file 0.00006". The values, the count and the entry of the report were right. The test takes the words of the program.

## Addendum 1, 2027-01-02: results

Run 1 was on Windows (commit 8046a2f2b), run 2 on Linux (e6de0b437, the same program; only the two tests of amendment 2 differ).

| Row | Windows | Linux |
| --- | --- | --- |
| B1, B2, B3, B4 | 0 bits differ | 0 bits differ |
| B5 | equal bytes | equal bytes |
| N1 | missed: `body_ratio` is read by no case (amendment 2) | met, 14 entries each read by a case |
| N2, W1, W3 | met | met |
| W2 | missed: the test looked for other digits (amendment 2) | met |
| O1 | equal, files of both programs carried on by the other | equal, the same |
| O2 | 0 failed | 1 failed, see below |
| P1, P2 | caught; the test passes without the fault | the same |

- **The corrected tests of N1 and W2 ran on Linux only.** Their program code is that of run 1.
- **O2 on Linux: `h1_default_o1_points_hash` of `f733_restart_second_function` failed.** Its hash was recorded on Windows, and the test is on the list of those that a gate on Linux leaves out, [skip-list.tsv](../investigations/f1311-linux-gate/skip-list.tsv), since before this item. It passed in run 1. It tests a proposal of design points and runs no flow. The run should have left it out.

`compressible` mode, a real gas and runs in time with a gas still write no file, and the run says so. `compressible` is the next step of this item, in a request of its own.

## For the lead: roadmap entries

- F-1843, "A steady run with a gas is saved and carried on": new; done if all rows hold.
- The `compressible` mode and runs in time with a gas: items of their own; the cost is in the results.
