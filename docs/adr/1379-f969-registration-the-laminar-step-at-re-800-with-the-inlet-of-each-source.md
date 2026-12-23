# ADR 1379: F-969 registration: the laminar step at Re_D 800, compared with each source under that source's own inlet, and in a gate test

Status: **REGISTERED 2026-12-23, written before any code of this ADR and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, for the brief
[f969-laminar-step](briefs/f969-laminar-step.md), by [the rules](../process/agent-rules.md), version 7. Branch `f969-laminar-step`,
base 334c1942820896ec6ea5173ea6551275df309981 (B). Scratch folder `E:/projects/cfd/w49i-work/f969-scratch` (S).

Size (agent): done; 0; 0; 0; 260000

## The acceptance (F-969, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. The reattachment length of the step of expansion ratio 2 at Re_D 800 lies within the published values 11.48 to 12.20 recorded in docs/reference-data.md (section "Wave 30B: incompressible validation data actually read"), by the checks S1 to S3 of ADR 0060 or their registered successors, on current main, in tests the gate runs. Milestone backward-facing-step, headline.

Clauses: (a1) limits before the run; (a2) x_r/h within 11.48 to 12.20; (a3) by S1 to S3 of [ADR 0060](0060-wave30b-incompressible-validation.md) or registered successors; (a4) on current main; (a5) in tests the gate
runs; (a6) the milestone, which is the lead's. The lead adds: (g1) open sources with their place, and their spread; (g2) the error of the comparison separated from the mesh error, by a mesh and a scheme study; (g3) steady state shown.

## Earlier work found

- **ADR 0060** (2026-10-17): x_r/h 11.2393, 11.6720, 11.7965 on 16, 32 and 64 cells per step height, order 1.80, GCI 0.53 %. S1 to S3 met. Its test is ignored (2166 s on the finest mesh), so (a5) is open.
- **ADR 1022 and ADR 1026**, on the branch `f969-bfs-re800-reattachment` (tip 5c87bda01, 2026-12-05), **never merged**, so neither is in this tree and the item still says `todo`. ADR 1022 ran 18, 24 and 32 cells (ratio 4/3) in one test.
  x_r/h was 11.6720 on the finest, in the band; S2 missed (GCI 3.11 % against 3 %) and S3 missed (the 24-cell mesh sits in a limit cycle of the van Leer limiter near 1.5e-2). Verdict: partial.
  ADR 1026 registered ADR 0060's own ratio 2 sequence for the gate and stopped before any code. It needed a row in `scripts/gate_limits.tsv`, and `scripts/test_gate_limits_f849.py` pins that table to two rows (still so at B).
- **F-1130** ([ADR 1097](1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md), 2026-12-16), after both: the coupled solver can converge to the fixed point of SIMPLEC, 24 times faster on its cavity case. This may bring the
  ratio 2 sequence under the default gate limit, without a row in that table. Nobody has tried it on this step.

These values are known to me in advance, so on the acceptance geometry S1 to S3 are a repetition by another path. The comparisons M1 and M2 below have not been run by anyone here.

## The sources and their spread (g1)

All were read on 2026-12-23 from open copies. Lengths are in step heights h; Re_D = U_mean 2 h_i / nu = 800 with inlet channel height h_i = h.

| Source | Read at | Inlet | x_r/h |
|---|---|---|---|
| E. Erturk, Comput. Fluids 37 (2008) 633-655, doi 10.1016/j.compfluid.2007.09.003 | full text, a university course copy (sites.fem.unicamp.br); Table 5 p. 646, Table 8 p. 649; set-up section 3, p. 636 | channel of 20 h, parabola at its entry; exit at 300 h; 101 points across 2 h | **11.834** |
| The same, Table 8, quoting Gartling 12.20, Gresho et al. 12.20, Keskar and Lyn 12.19, Grigoriev and Dargush 12.18, Guj and Stella 12.05, Kim and Moin 11.90, Barton 11.51, Rogers and Kwak 11.48 | p. 649 | Gartling: none (Erturk, section 4: "Gartling did not use an inlet channel"); Barton: studied the inlet channel (p. 634); the others are not said here | 11.48 to 12.20 |
| MFIX-Exa documentation (NETL, US DOE), tutorial "Steady flow over a backward-facing step", commit 8cacffdb | its own runs, table "Lower-wall eddy vs. mesh resolution": L_1 = 4.9546, 5.8432, 6.0420, 6.0869, 6.0951 channel heights on 16 to 256 cells across the channel; Richardson 6.097 | none: parabola on the upper half of the plane x = 0, zero below; exit at 60 h | **12.194** (2 x 6.097) |
| arXiv:2507.16509, Table 2 | the ten values of `validation-data/reference/bfs_er2_re800_xr_literature.csv`; its own value 11.55 | not used | 11.48 to 12.20 |

**The spread is 6 % and most of it is no scatter.** The codes known to start at the step plane agree within 0.02 h (12.18 to 12.20). Erturk, with a long inlet channel, gives 0.36 h less, and says himself (section 4, on Cruchaga's runs with and
without a channel) that the difference of the profiles near the step comes from the channel. A band of 11.48 to 12.20 therefore holds two different flows and can pass a code that is 3 % wrong in either.
So the acceptance's band is checked as written, and beside it each primary source is compared with a run that has *its* inlet.

These are computed values, not measured ones. Armaly's experiment (J. Fluid Mech. 127 (1983) 473) has ratio 1.942 and is three-dimensional above Re_D of about 400; no agreement with a measured case is claimed, and no row is of the kind "validation" in the sense of the rules' terms.

## Design

One new test file `crates/rcfd-api/tests/bfs_step_re800_f969.rs` using `validation_common` unchanged, its mutation patch, and a reference fragment `docs/reference-data.d/1379-F-969.part`. No library, schema, golden or existing test changes.

**Common set-up** (V2 of ADR 0060): h = h_i = 1, parabola of mean 1, no-slip walls, zero-gradient velocity and p = 0 at the outlet, nu = 1/400, start from rest. N is the number of cells per step height; uniform cells with dx = 4 dy (dx = 4/N), N = 16, 32, 64.
x_r is the last change from negative to positive u in the first cell row above the floor, linearly interpolated, from the step face. A run is **steady** when `max(res_u, res_p) < 1e-7` (ADR 0060's criterion).

| Name | Inlet channel | Outlet | Scheme | Solver |
|---|---|---|---|---|
| V (acceptance geometry) | 2 h | 40 h | van Leer | the candidates K1 to K3 below |
| E (Erturk's inlet) | 20 h | 60 h | van Leer | SIMPLEC, defaults |
| G (Gartling's inlet) | none: `box_2d` 60 h x 2 h, the parabola on the upper half of `xmin`, zero below | 60 h | van Leer | SIMPLEC, defaults |
| L (scheme study) | 2 h | 40 h | linear upwind, no limiter | SIMPLE 0.7/0.3, the pair that converged with this scheme here (`docs/bfs-convergence-findings.md`) |
| O (outlet study), N = 32 only | 2 h | 40 h, 60 h, 80 h | van Leer | SIMPLEC, defaults |

E, G, L and O may take up to 20000 iterations per mesh. An unsteady end is a miss of the steady row of that run; its x_r is then reported with the range over the last 1000 iterations.

**Numerical uncertainty.** For N = 16, 32, 64: observed order p, `gci_fine` (factor 1.25, p limited to 1 to 2) and the Richardson value f* = f_64 + (f_64 - f_32)/(2^p - 1) with the same limited p. The comparison error with a source is that of f*, not of the finest mesh;
the mesh error is the distance f* - f_64 and is printed beside it.

**The gate test.** It runs S1 to S3 on V with N = 16, 32, 64 in one test. Three solver paths are written, and the choice is made by this rule, which looks at convergence and time and never at x_r:

- K1: `CoupledSolver` with `segregated = {alpha_u of SIMPLEC's default, Simplec}`, own `alpha_u = 1`, linear tolerance 0.1 (ADR 1097 D2), at most 300 outer iterations a mesh.
- K2: the same with own `alpha_u = 0.9` (the coupled solver's default).
- K3: `SimpleSolver`, SIMPLEC, at most 8000 iterations a mesh (ADR 0060 itself).

All three run once on Windows and on Linux. The gate test is the first in the order K1, K2, K3 that is steady on all three meshes and takes at most 1800 s, on both systems. The `#[ignore]` of that one is then removed; the other two stay as ignored records with their results in the reason.
If none qualifies, (a5) is missed and the item is partial. K1 and K2 have the fixed point of K3 (ADR 1097), so their x_r also tests K3's independence of the path to the steady state.
Rule 7 asks that tests over about two minutes be ignored; (a5) asks the opposite and is the point of the item. The fast test F1 stands beside it.

**Steady state shown (g3).** Each run prints the residuals, the largest velocity change and x_r when the residual first falls below 1e-4, 1e-5, 1e-6 and 1e-7. That a steady two-dimensional solution exists and is stable at this Re is published: Erturk, p. 634, on Barkley et al. (linearly stable to two-dimensional perturbations up to Re 1500) and Fortin et al. (up to 1600).

## Checks (rule 14)

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a2, a3 | x_r/h of V at N = 64, by the chosen gate test, against the smallest and largest of the CSV | 11.48 to 12.20 | the acceptance (a2) | 11.797 | 0.32 inside | solution verification |
| S2 | a3 | V: p and GCI of x_r | p >= 0.9; GCI <= 3 % | ADR 0060 S2 | 1.80; 0.53 % | 2; 5.7 | solution verification |
| S3 | a3, g3 | V: steady on every mesh, within the path's cap | 3 of 3 | ADR 0060 S3 | 3 of 3 | 1 | solution verification |
| T | a5 | wall time of the chosen test, hosted, Windows and Linux | <= 1800 s, each | half of the gate's 3600 s per test (`scripts/gate_test.py`; the header of `scripts/gate_limits.tsv` asks for half); [tolerances](../process/tolerances.md), row "Run time or memory" | K1 300 s; K3 2000 s | 6; 0.9 | unchanged default output |
| G | a5 | after the choice: the test is in `--list` and not in `--list --ignored` | as stated | the acceptance (a5) | holds | exact | code verification |
| M1 | g1, g2 | E: f* against Erturk's 11.834 | relative error <= 5e-3 | tolerances, row "Agreement with a published value" | 1.1e-3 (f* of V, 11.847) | 4.5 | solution verification |
| M2 | g1, g2 | G: f* against MFIX-Exa's 12.194 (Gartling's 12.20 is 5e-4 from it) | relative error <= 5e-3 | the same row | not known | - | solution verification |
| M3 | g2 | E and G: p and GCI of x_r | p >= 0.9; GCI <= 3 % | ADR 0060 S2 | as V | 2; 5.7 | solution verification |
| M4 | g3 | E, G, L: steady on every mesh | 9 of 9 | ADR 0060 S3 | 9 of 9 | 1 | solution verification |
| L1 | g2 | L against V: the intervals f_64 (1 +- GCI) of the two schemes overlap; GCI of L <= 3 % (p of L is printed, not limited: two values that nearly agree give no order) | overlap; 3 % | the meaning of the GCI as an uncertainty band (ADR 0060); ADR 0060 S2 | overlap | - | solution verification |
| O1 | g2 | O: x_r at 40 h and at 60 h against 80 h, each steady | relative difference <= 5e-3 | the outlet must not decide M1 or M2, so their limit | 1e-3 | 5 | solution verification |
| F1 | a5 | fast gate test: V at N = 16 by SIMPLEC against the recorded 11.2393 | steady; absolute difference <= 1e-4 | tolerances, "the published digits where the same discrete problem is reproduced"; ADR 0060, results V2 | 0 to 5e-5 | 2 | code verification |
| N1 | a2 | negative control: the CSV has ten values with ends exactly 11.48 and 12.20; the band refuses 11.47, 12.21, NaN and the recorded coarse value 11.2393, and takes 11.48 and 12.20 | as stated | rule 16; the acceptance | holds | exact | code verification |
| D1 | a4 | `git diff --stat B..HEAD` | only the files of the design, ADR, brief, proposal; nothing under `crates/*/src`, no golden, no existing test | rule 3 | as stated | exact | unchanged default output |

**Records without a limit:** the upper-wall separation and reattachment of every run beside Erturk's 9.476 and 20.553 (E) and Gartling's 9.70 and 20.96 as Erturk's Table 8 quotes them (G); the inlet effect f*(G) - f*(E) beside 12.194 - 11.834 = 0.360; x_r of K1, K2 and K3 against each other; the wall times.

**Mutations (rule 16)**, each caught by F1: MU1 (committed as `bfs_step_re800_f969.mutation.patch`), the van Leer limiter returns 0, so the scheme is first-order upwind; MU2, the laminar momentum diffusion times 1.25. ADR 1022 measured 10.16 and 10.55 for them at N = 32.

**The registered run** is one hosted run of a temporary workflow on the branch `gate/f969-laminar-step`, at most 6 jobs at a time: K1, K2, K3 on both systems; E, G, L, O on Linux; one job with F1, N1, MU1, MU2, clippy of `rcfd-api --all-targets` with `-D warnings` and `docs_site`. A job that the service ends for a reason of its own (runner lost, no result printed) may be started again; a job that printed a
result is not. Here only `cargo check`, 2 jobs. After the choice: `--list` (G), and the chosen test runs once more in the gate after the merge. The workflow and the gate branch are removed at the end; the workflow is not part of what is merged.

Beside it: rustfmt of the new file, `git apply --check` of every tracked patch, `python scripts/roadmap_proposals.py check`, `python scripts/process_report.py --check`.

## Decision rule

Done if every row holds with no amendment. A missed row is recorded with its number, its limit intact, as an ignored `*_known_miss` test where it is a test, and the item is then partial, with the clause that is not met named. "On current main" (a4) is reached when the lead merges.

## Not covered

Other Reynolds numbers; the experiment of Armaly; three-dimensional flow; a perturbed transient run as a proof of stability in this code; the papers that Erturk's Table 8 quotes, which I did not read. The limit cycle of ADR 1022's 24-cell mesh is not diagnosed here.

## Open questions

None now.
