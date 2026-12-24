# ADR 1470: F-1379 registration: the settled offset-seam mesh in a flow

Status: **REGISTERED 2026-12-24, written before any code of F-1379 and before any flow run on a mesh of `offset_seam_settled`.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1379-settled-seam-flow.md` ([the brief](briefs/f1379-settled-seam-flow.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1379-settled-seam-flow`, base 0860c3ad0. Scratch folder `E:/projects/cfd/w49i-work/f1379-scratch`.

Size (agent): done; 0; 4; 0; 150000

**No validation.** No measured data of this fan exist. This item changes no solver code, no mesh code, no default and no recorded number.

## What is known

- [ADR 1466](1466-f1375-registration-an-offset-seam-mesh-and-the-last-digit.md): the nodes of `offset_seam_refinable` hang on the last digit of the inputs and differ between Windows and Linux by 6e-5 to 4e-3 of the size of the mesh, those of `offset_seam_settled` by 1.5e-15. No flow was run on the latter.
- **Seen beforehand (disclosed):** ADR 1427 (F-1351, on its branch) has run the case below on `offset_seam_refinable` on Linux. Mesh A, 41108 cells, both runs settled at 3000 iterations: with `upwind` torque 2.922697e-3 N m, total rise 30.4568 Pa, static rise 15.7973 Pa; with `tvd_minmod` 3.417886e-3 N m, 35.9340 Pa, 25.6125 Pa. Over the last 1000 iterations the torque ranged over 3.3e-5 and 2.2e-6 of itself. About 0.8 s per iteration.
- **The discretisation error known today** on this kind of mesh, as the grid convergence index on the finest of three: ADR 1423, addendum 1 (default fan, 233624 cells): torque 1.6 %, total rise 6.4 %, static rise 2.7 Pa. [ADR 1397](1397-f1324-registration-convection-scheme-of-the-computer-fan.md) has 2.5 % for the torque. For the small fan no index exists; between two meshes of [ADR 1412](1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md) its torque moved by 0.7 to 4 % and its static rise by up to 5.3 Pa.

## The runs

The case of ADR 1427 on its mesh A: `ComputerFan::rom_reference()`, 0.01836835 m^3/s, 3000 rpm, one passage, steady, `simplec`, k-omega SST, `radial_equilibrium_outlet` in the short duct behind the frame. Counts 8, 28, 16, 8, 4, 2, 20, 12, 4, first cell 5e-5 m, growth 1.2. It is the cheapest fan case that is known to settle; the shipped sector examples use other constructions.

| Run | Construction | System |
|---|---|---|
| RL | `offset_seam_refinable` | hosted `ubuntu-24.04` |
| SL | `offset_seam_settled` | hosted `ubuntu-24.04` |
| RW | `offset_seam_refinable` | hosted `windows-2025` |
| SW | `offset_seam_settled` | hosted `windows-2025` |

Each run has two parts: **U**, 3000 iterations with `upwind` from the uniform inflow, and **T**, 3000 iterations with `tvd_minmod` from the end of U. Four threads. Each is made once; at most two jobs at a time. No run is stopped early, so that all have the same length.

## Definitions

Torque, total rise, static rise, efficiency and **settled** as in ADR 1412: means over the last 1000 iterations; settled if there the residuals stay below 1e-4, the torque within 0.5 % of its mean and the static rise within 0.5 % of 32.64 Pa. **Iterations to rest**: the first iteration after which torque and static rise stay within 0.5 % (of the last value; of 32.64 Pa) until the end.

## Checks

`crates/rcfd-api/tests/settled_seam_flow_f1379.rs`. Rows F1 to F3 hold for both parts, U and T.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | the four runs settle in both parts; mass balance | as defined; `<= 1e-3` | acceptance; ADR 1381, A2 | yes; 1e-9 | none; 1e6 | solution verification |
| F1 | SL against RL and SW against RW: torque; static rise; total rise | `<= 0.16 %`; `<= 0.27` Pa; `<= 0.64 %` | a tenth of the discretisation error known today (above): a change of the construction must be lost in it | 0.02 %; 0.03 Pa; 0.05 % | about 10 | solution verification |
| F2 | SW against SL: torque and total rise; static rise | `<= 1e-4` relative; `<= 1e-4` of 32.64 Pa | below a sixteenth of F1, and above the 3.3e-5 by which the torque still ranges in part U | 1e-7 | 1000 | solution verification |
| F3 | control, RW against RL: the largest of the three shares of F2, against the same of SW and SL | `>= 10` times | that F2 can see a mesh that differs | 1000 times | 100 | solution verification |
| T1 | iterations to rest, seconds per iteration and time to build the mesh, each run | stated | acceptance | equal within 5 % on one system | none | solution verification |
| P1 | the two cases differ in `c_grid_construction` and the title and in nothing else; both survive a round trip; the counts are those above | as said | "at the same counts" | as said | exact | code verification |
| P2 | on made-up series: iterations to rest of one that settles late, of one that never does; settled, drifting, swinging; F1, F2 and F3 just inside and just outside | as said | negative controls | as said | exact | code verification |

P1 and P2 stay in the suite. The flow runs are one ignored test, chosen by the environment; a second one reads the four results.

**Mutations** (hosted, on a copy): MU1 the case always takes `offset_seam_refinable`, P1 must fail (committed); MU2 the static rise is compared as a share of itself instead of in Pa and of the scale, P2 must fail.

## Decision rule

**Done** if every row with a limit is met. Then the page that names the constructions, `docs/meshing.md`, and `docs/fan-flow.md` recommend `offset_seam_settled` for new studies and keep the two older values for repeating recorded results. If F1 or F2 is missed, the page says what was found and recommends nothing, and the item is **partial**; R1 or F3 missed: partial too. No limit is moved after a run.

## Not covered

Validation; another fan, a finer mesh, another point; whether the pressure rise converges (ADR 1427); macOS; the time of a mesh of a study (ADR 1466, T1).

## Open questions

None. The maintainer's yes to the recommendation is the lead's to bring; the lead's message sets the condition that this item tests.

## Addendum 1 (2026-12-24): results

**Decision: done.** Every row with a limit is met. `docs/meshing.md`, `docs/fan-flow.md` and `docs/case-schema.md` recommend `offset_seam_settled` for new studies and keep the two older values for repeating recorded results.

Hosted run 51513616070, code of commit 04225241c, two jobs at a time, each run made once. All parts have 3000 iterations. Mesh: 41108 cells, largest angle 55.73 degrees, skewness 1.546 in all four.

| | RL | SL | RW | SW |
|---|---|---|---|---|
| Construction, system | refinable, Linux | settled, Linux | refinable, Windows | settled, Windows |
| U: torque [N m] | 2.9226966e-3 | 2.9228695e-3 | 2.9227514e-3 | 2.9228728e-3 |
| U: total rise [Pa] | 30.45677 | 30.46281 | 30.46027 | 30.46300 |
| U: static rise [Pa] | 15.79725 | 15.80495 | 15.79929 | 15.80508 |
| T: torque [N m] | 3.4178864e-3 | 3.4181782e-3 | 3.4179296e-3 | 3.4181782e-3 |
| T: total rise [Pa] | 35.93399 | 35.93936 | 35.93334 | 35.93936 |
| T: static rise [Pa] | 25.61253 | 25.61577 | 25.61292 | 25.61577 |
| Iterations to rest, U and T | 856, 508 | 854, 509 | 856, 508 | 854, 509 |
| Seconds per iteration, U and T | 0.478, 0.458 | 0.618, 0.612 | 0.867, 0.853 | 0.870, 0.859 |
| Seconds to set up case and mesh | 6.1 | 4.2 | 11.0 | 6.8 |
| Hash of the mesh | c10dadd3cf181ed6 | 774d2a130ece446d | d5a07556c5c52076 | 8e64255ea64f54e8 |

| Id | Limit | Result | Verdict |
|---|---|---|---|
| R1 | settled; mass `<= 1e-3` | all eight parts settled; at most 6.4e-10 | met |
| F1, U, Linux and Windows | 0.16 %; 0.64 %; 0.27 Pa | torque +0.0059 and +0.0042 %; total +0.0198 and +0.0090 %; static +0.0077 and +0.0058 Pa | met |
| F1, T, Linux and Windows | the same | torque +0.0085 and +0.0073 %; total +0.0149 and +0.0168 %; static +0.0032 and +0.0029 Pa | met |
| F2, U and T | `<= 1e-4` | 6.0e-6 and 6.5e-9 | met |
| F3, U and T | `>= 10` times | control 1.15e-4 and 1.82e-5: 19 and 2800 times | met |
| T1 | stated | the table above | stated |
| P1, P2 | as said | pass on Windows (local and hosted) and Linux (hosted) | met |
| MU1, MU2 | the test must fail | P1 and P2 fail | caught |

**Where the estimates were wrong.**

- F2 in part U: 6e-6 and not 1e-7. The torque of that part still ranges over 3.3e-5 of itself in the last 1000 iterations, so this is probably the state of the run and not the mesh; in part T, which stands still to 2e-6, the systems agree to 6.5e-9. That reading was not tested. For the same reason the control of U is only 19 times larger and not 1000 times.
- T1: on Windows the time per iteration is equal within 1 %. On Linux the settled mesh took 30 % longer (0.618 against 0.478 s), in both parts. The two ran on two hosted machines whose processors were not recorded, so it cannot be said whether the mesh or the machine is the cause. The count of iterations is equal, and Windows speaks against the mesh.

The hashes of the settled mesh differ between the systems: it is equal to rounding ([ADR 1466](1466-f1375-registration-an-offset-seam-mesh-and-the-last-digit.md)), not bit for bit.

**Disclosed.** After the registration and before the hosted runs a smoke run of five iterations of the settled case was made on Windows to try the harness. It showed no figure that bears on a limit. RL repeats `A/U` and `A/T` of ADR 1427 to every printed digit.

**Not proven.** One fan, one operating point, one mesh, and the coarsest of its family. Nothing is said about a finer mesh, where the older constructions scatter in other ways, about a fan whose run cycles, or about macOS. The agreement of two constructions says nothing about the error of the mesh: the static rise moves by 1.1 Pa to the next finer mesh of ADR 1427. No validation: the fan was never measured.

Size (agent), actual: done; 0; 0; 0; 60000

The last value is an estimate; the agent has no counter.

### Open questions

None.

### For the lead: roadmap entries

[docs/roadmap/proposals/1470-F-1379.json](../roadmap/proposals/1470-F-1379.json): F-1379 done, no follow-up.
