# ADR 1391: F-798 registration: the hinged cylindrical roof of thickness 6.35 through its snap-back

Status: **REGISTERED 2026-12-23, written before any code of F-798 and before any run of its checks.** No probe was made: nothing in this repository has been run at this thickness. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f798-roof-snap-back.md` ([the brief](briefs/f798-roof-snap-back.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f798-roof-snap-back` at 90e3237ad. Scratch folder `E:/projects/cfd/w49i-work/f798-scratch`.

Size (agent): done; 0; 2; 0; 87682

## What F-798 asks

> Every limit not stated here is registered in the ADR before the run. The tabulated path of the isotropic hinged cylindrical roof of Sze, Liu and Lo (2004) for t = 6.35 recorded in docs/reference-data.md from the paper; the Shell4 and Shell3 quarter models traced by arc length through its limit points and its snap-back, the two limit loads within 2 percent of the tabulated values and the deflection of the rising branch at the tabulated loads within a registered limit.

It follows [ADR 0716](0716-f610-registration-hinged-cylindrical-roof-limit-load-against-a-published-reference.md) (F-610, `t = 12.7`, one limit point, no snap-back), on the arc length for corotated shells of [ADR 0522](0522-f585-registration-corotated-shells-in-arc-length-and-nonlinear-transient.md). Test-only work: no library line changes.

## The source

K. Y. Sze, X. H. Liu and S. H. Lo, "Popular benchmark problems for geometric nonlinear analysis of shells", Finite Elements in Analysis and Design 40 (2004) 1551-1569; the local copy the maintainer saved for this item (26 pages, SHA-256 `8aebd2176c8bddc038986ebbda790acc8c8fe368620a0c3b0ff4c35e0bf35fc9`; ADR 0716 read the same authors' manuscript as a file of 25 pages). Read: Section 3.8, Tables 9a and 9d, Figures 9a and 9c, as page images.

- **Figure 9a**, now seen as a drawing: `R = 2540`, `theta = 0.1` rad from the crown to the hinge, the length `L = 254` is marked on each side of the loaded point, so the straight edges are `2L = 508`. This confirms what ADR 0716 had to assume. `E = 3102.75`, `nu = 0.3`, `Pmax = 3000`, for both thicknesses. Straight edges hinged (all translations held), curved edges free.
- **Table 9d** (`h = 6.35`, isotropic, 24 x 24 S4R on the quarter, Riks): 36 pairs `(P/Pmax, -W_C)`. The text of Section 3.8 calls 16 x 16 reasonably accurate at this thickness; Figure 9c draws 16 x 16 as lines and 24 x 24 as points on them. The table's own caption is taken: 24 x 24.
- The reference is itself a finite-element solution, not a measurement, and its error is not stated.

**Transcription.** Two readings, the second from a 300 dpi rendering cut into rows and stacked in reverse order, typed separately and compared by a script: 36 of 36 pairs equal. The numbers of the PDF's text layer, whose order is scrambled, are the same set (72 values, none left over on either side).

    0.0517  1.846 | 0.1671 15.501 | -0.1001 14.520 | -0.0006 24.824
    0.1182  5.271 | 0.1323 16.145 | -0.1142 14.451 |  0.0626 26.565
    0.1583  8.257 | 0.0923 16.602 | -0.1247 14.862 |  0.1427 28.302
    0.1837 10.799 | 0.0504 16.915 | -0.1288 15.778 |  0.2403 30.023
    0.1914 11.904 | 0.0083 17.008 | -0.1271 16.961 |  0.3559 31.720
    0.1953 12.892 | -0.0312 16.697 | -0.1196 18.320 |  0.4898 33.388
    0.1950 13.752 | -0.0622 15.780 | -0.1055 19.817 |  0.6417 35.024
    0.1901 14.472 | -0.0739 15.206 | -0.0825 21.420 |  0.8114 36.626
    0.1806 15.050 | -0.0861 14.767 | -0.0484 23.100 |  1.0313 38.450

**References, by the rule of ADR 0716** (the extreme tabulated value, not a fit): upper limit load `P_U = 0.1953 x 3000 = 585.9`; lower limit load `P_L = -0.1288 x 3000 = -386.4`; largest deflection before the snap-back `W_1 = 17.008`; smallest deflection after it `W_2 = 14.451`. Parabolas through three tabulated points (numpy) put the table's own peaks at 586.8 (1.5e-3 beyond) at 13.247, and -387.4 (2.5e-3 beyond) at 16.114. These are records.

## Design

A new file `crates/rcfd-fem/tests/sa_roof_snap_back_f798.rs`. The model is the quarter roof of ADR 0522 D5 with `t = 6.35`, copied as in ADR 0716: held on `x = 0` `u_x, theta_y, theta_z`; on `y = 0` `u_y, theta_x, theta_z`; on the hinge the three translations; a quarter of `P_0 = 1000` on the crown. Shell4 `n x n`; Shell3 cuts each rectangle along the diagonal from its first to its third corner.

**Trace.** `arclength::trace` with `c = |u_lin|^2` and `Ds = 0.03 sqrt(2 c)` as in ADR 0716, at most 1200 points, stopped at the first point with `P >= 1.0313 x 3000`, the last load of the table. So the trace covers the whole table.

**Extraction**, with `w = -u_z` of the crown:

- upper limit: the first point whose successor carries less load; `P` is the vertex of the parabola through `(w, P)` of the point and its two neighbours;
- lower limit: the smallest load after it, by the same parabola;
- `W_1`: the first point after the upper limit whose successor deflects less, by the parabola through `(P, w)`; `W_2`: the first point after that whose successor deflects more;
- the deflection at a load of the rising branch: the root in `w` of the cubic through the four trace points around that load.

**Formal order.** Both elements have bilinear or linear fields and formal order 2 in displacement for a smooth load. Here the load is a point force. In a shear-flexible shell its deflection grows as `P/(2 pi kappa G t) ln(1/h)`: with `P = 586`, `kappa G t = 6315`, 0.010 per halving of the mesh, 8e-4 of the deflection at the limit. A local compliance in series with the load moves `w` and not the largest `P`. So the deflections have no clean order and no limit value, and a limit on the observed order would test nothing sound. What is registered is that the limit loads settle: the differences between meshes 12, 24, 48 shrink, and the last one is small beside the 2 percent of the acceptance. The observed order is a record.

**The inertia of the tangent.** The tangent at rest is positive definite, and along a path under one load factor its determinant changes sign where the load is stationary. It does not at `W_1` and `W_2`, where only the deflection turns back. So the factor has no negative pivot before the upper limit, at least one between the limits, and none after the lower one, unless the path crosses a bifurcation, of which the quarter can show only the doubly symmetric ones. The points next to a limit are left out, since the count comes from the last iterate and not from the converged point.

## Checks

"Table" is [the tolerance table](../process/tolerances.md); "acceptance" is that of F-798. Mesh 24 is the table's own mesh. Every relative error is taken against the tabulated value.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| R0 the constants: 36 pairs; `P_U = 585.9`, `P_L = -386.4` and `W_1`, `W_2` are the extremes of the typed table, not typed themselves | holds | acceptance | holds | | code verification |
| **U4, U3** upper limit load, Shell4 24, Shell3 24 | `<= 2e-2` | acceptance | 3e-3 (ADR 0716: 1.8e-3, 2.3e-3) | 7 | solution verification |
| **L4, L3** lower limit load, Shell4 24, Shell3 24 | `<= 2e-2` | acceptance | 6e-3 | 3 | solution verification |
| **D4, D3** deflection at the five tabulated loads below the limit (1.846, 5.271, 8.257, 10.799, 11.904), mesh 24, largest | `<= 2e-2` | acceptance (its number for the loads, applied to the deflection) | 1e-2, at the last one, 98 percent of the limit load, where the path is flat (ADR 0716: 1.0e-2 at the like place) | 2 | solution verification |
| **S4, S3** the snap-back, mesh 24: the order upper limit, `W_1`, `W_2`, lower limit along the path; the trace stopped by its rule | holds | acceptance | holds | | code verification |
| W4, W3 `W_1` and `W_2`, mesh 24 | `<= 2e-2` | acceptance (as D) | 5e-3 | 4 | solution verification |
| N4, N3 negative pivots, mesh 24: none before the upper limit, at least one between, none after the lower | holds | derivation above | holds | | code verification |
| C4, C3 mesh convergence of both limit loads on 12, 24, 48: `abs(P_48 - P_24) < abs(P_24 - P_12)` | holds | derivation above | ratio 0.25 to 0.5 | | solution verification |
| C4b, C3b `abs(P_48 / P_24 - 1)`, both limit loads | `<= 5e-3` | acceptance, a quarter of it | 2e-3 | 2.5 | solution verification |
| Q4, Q3 both limit loads on mesh 48 against the table | `<= 2e-2` | acceptance | 6e-3 | 3 | solution verification |
| H step size, mesh 12, both elements: both limit loads with `2 Ds` and `Ds / 2` against `Ds` | `<= 2e-3` | acceptance, a tenth of it | 2e-4 | 10 | code verification |
| F4, F3 fast test, mesh 16 (the text's own mesh): U, L, D, S, W, N as above | as above | as above | 1.5 times those of mesh 24 | | solution verification |
| NC1 `E x 1.05`, Shell4 12: both limit loads miss the table; both scale by 1.05 | `> 2e-2`; `<= 1e-3` | acceptance; table, closed form (statics scales with `E`; `Ds` in the same `w`, another `c`) | 4e-2 to 6e-2; 1e-5 | | code verification |
| NC2 hinge rotations held too (clamped), Shell4 12: no upper limit, or one that misses | `> 2e-2` | acceptance | above 0.5 | | code verification |
| B unchanged default output: `git diff 90e3237ad -- crates/*/src` and existing tests | empty | rule 3 | empty | | unchanged default output |

The meshes 24 and 48 (two ignored tests, one per element, run once each) are heavy. By ADR 0716 a trace on mesh 16 takes 10 to 12 s; mesh 48 has 9 times the elements and up to 81 times the factorisation work, so 3 to 15 minutes each. The rows F, H, NC are regular tests.

**Records**: the observed order and Richardson value of both limit loads; the largest distance of the 36 tabulated points from the traced polyline, in the plane `(w/17.008, P/585.9)`; the errors against the parabola peaks; points, halvings, wall times.

**If the table is the outlier.** Should Q4 and Q3 show a converged value more than 2 percent from the table, rows U, L or Q are missed and reported as missed.

## Planned mutations

Each is a patch beside the test, applied to an archive copy, and must fail the row named (on the regular tests).

| Patch | Change | Must fail |
|---|---|---|
| (plain) | `shell.rs`: bending `t^3/12` written `t^3/11` | F4, F3 rows U or L |
| `_membrane` | `shell_corot.rs`: the quadratic term `h_x . h_x` of the Green strain scaled by 0.45 for 0.5 | F4 rows U or L |
| `_root` | `arclength.rs`: the root of the smaller score taken | F4 (the trace fails or turns back) |
| `_table` | the lower limit `-0.1288` mistyped `-0.1388` | F4 row L or R0 |
| `_thickness` | `t = 6.5` for 6.35 | F4 row U |

## Decision rule

**done** if every row is met and both controls behave. **partial** if any row is missed or a control misbehaves: the miss becomes an ignored `*_known_miss` test with its limit intact, and is diagnosed. **todo** if the traces cannot be made at all.

## Not covered

- Only the doubly symmetric path: a quarter model cannot show an unsymmetric bifurcation, and the paper's model has the same restriction. Nothing here says that the path is stable, or that a real roof would follow it.
- Agreement with another finite-element solution is not validation; no measured case is claimed.
- The laminates of Tables 9b, 9c, 9e, 9f; drilling membranes; Hex20 (the singular hinge of ADR 0522).

## Open questions

None.

## Amendment 1 (2026-12-23): a diagnosis of the missed row C3, written before its run

The registered runs are made (addendum 1 will give them all). Every row is met but one. **C3 for the lower limit load of Shell3 is missed**: on meshes 12, 24, 48 it is -385.2532, -385.2860, -385.0407, so the differences are 0.033 and 0.245 and do not shrink. The limit stays, the miss stays, and by the decision rule F-798 is **partial** whatever this amendment gives.

**Suspected cause.** The fast row F3 gave -385.3114 on mesh 16. So the size of the load rises from 12 to 16 and falls from there: the sequence has a turning point near mesh 16, where two parts of the error of opposite sign balance, and mesh 12 stands by chance almost level with mesh 24. The first difference is then small for a reason that has nothing to do with accuracy.

**Prediction** (numpy, from the three meshes 12, 24, 48 only). `P_0 + a h + b h^2` through them gives 385.36 on mesh 16 (measured 385.31), and a step from mesh 48 to 96 of about 0.19, smaller than 0.245.

**Check C3d**, one run of Shell3 `96 x 96`, the same trace and extraction, ended when the load is positive again after the lower limit (about 145 points, about an hour on one thread). Kind: solution verification.

| id / check | limit | source | estimate |
|---|---|---|---|
| C3d-1 lower limit load: `abs(P_96 - P_48) < abs(P_48 - P_24) = 0.2453` | holds | row C3, on the next three meshes | 0.19 |
| C3d-2 `abs(P_96 / P_48 - 1)` | `<= 5e-3` | row C3b | 5e-4 |

If C3d-1 is missed, the suspected cause is not supported and the sequence is reported as not shown to settle. This is a third heavy run; the size line expected two. Test `c3d_shell3_mesh_96_lower_limit`, ignored; `heavy_shell3_meshes_12_24_48` is renamed `heavy_shell3_meshes_12_24_48_known_miss`, its body unchanged.
