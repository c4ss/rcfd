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

## Addendum 1 (2026-12-23): results

Release profile, two test threads. The regular tests were run once at 76c5f83e5 (`run1-fast.log`, 155 s), the two heavy records once at the same test file (`run1-heavy.log`, 13 min), the check of amendment 1 once at b01f92c16 (`run2-c3d.log`, 27 min, one thread). No limit was changed and nothing was rerun for a better number. No trace needed a halving.

Limit loads and deflections, `P` for the whole roof:

| Mesh | Shell4 `P_U` | `P_L` | `W_1` | `W_2` | Shell3 `P_U` | `P_L` | `W_1` | `W_2` |
|---|---|---|---|---|---|---|---|---|
| Table 9d (24, S4R) | 585.9 | -386.4 | 17.008 | 14.451 | 585.9 | -386.4 | 17.008 | 14.451 |
| 12 | 589.454 | -384.526 | 16.964 | 14.400 | 585.761 | -385.253 | 16.983 | 14.523 |
| 16 | 587.317 | -384.933 | 16.991 | 14.420 | 585.235 | -385.311 | 17.003 | 14.491 |
| 24 | 585.749 | -385.072 | 17.012 | 14.433 | 584.839 | -385.286 | 17.017 | 14.465 |
| 48 | 584.739 | -384.871 | 17.025 | 14.441 | 584.535 | -385.041 | 17.026 | 14.450 |
| 96 | | | | | 584.415 | -384.758 | 17.028 | 14.447 |

| Row | Limit | Shell4 | Shell3 | Met |
|---|---|---|---|---|
| R0 | holds | 585.9, -386.4, 17.008, 14.451 | | yes |
| **U** mesh 24 | `<= 2e-2` | 2.6e-4 | 1.8e-3 | yes |
| **L** mesh 24 | `<= 2e-2` | 3.4e-3 | 2.9e-3 | yes |
| **D** mesh 24 | `<= 2e-2` | 4.5e-3 | 6.4e-3 | yes |
| **S** mesh 24 | holds | points 43, 92, 128, 139 of 249 | 43, 93, 129, 139 of 249 | yes |
| W mesh 24, `W_1`, `W_2` | `<= 2e-2` | 2.3e-4, 1.3e-3 | 5.6e-4, 9.5e-4 | yes |
| N mesh 24 | none, some, none | 0, 1, 0 | 0, 1, 0 | yes |
| C upper limit, differences | shrink | 3.70, 1.01 | 0.92, 0.30 | yes |
| C lower limit, differences | shrink | 0.546, 0.201 | **0.033, 0.245** | Shell4 yes, **Shell3 missed** |
| Cb upper, lower | `<= 5e-3` | 1.7e-3, 5.2e-4 | 5.2e-4, 6.4e-4 | yes |
| Q upper, lower, mesh 48 | `<= 2e-2` | 2.0e-3, 4.0e-3 | 2.3e-3, 3.5e-3 | yes |
| H worst of `P_U`, `P_L`, step 2 and 1/2 | `<= 2e-3` | 7.7e-5 | 8.2e-5 | yes |
| F mesh 16: U, L | `<= 2e-2` | 2.4e-3, 3.8e-3 | 1.1e-3, 2.8e-3 | yes |
| F mesh 16: D; W | `<= 2e-2` | 5.4e-3; 9.9e-4, 2.2e-3 | 9.8e-3; 2.8e-4, 2.8e-3 | yes |
| F mesh 16: S, N | holds | holds | holds | yes |
| NC1 against the table | `> 2e-2` | 5.6e-2, 4.5e-2 | | yes |
| NC1 scaling with `E` | `<= 1e-3` | 1.7e-5, 6.7e-6 | | yes |
| NC2 clamped | no upper limit, or a miss | no limit up to the last load | | yes |
| B library and existing tests | empty diff | empty | | yes |
| **C3d-1** (amendment 1), 24, 48, 96 | shrink | | **0.245, 0.283** | **missed** |
| C3d-2 | `<= 5e-3` | | 7.3e-4 | yes |

Records. Observed order: Shell4 1.87 and 1.44, Shell3 1.60 for the upper limit and none for the lower. Largest distance of the 36 tabulated points from the path, in the scaled plane: 7.8e-3 (Shell4), 1.15e-2 (Shell3) on mesh 24. Against the parabola peaks of the table, mesh 24: Shell4 -1.8e-3, -5.9e-3; Shell3 -3.3e-3, -5.3e-3. The converged limit loads lie 0.2 to 0.4 percent below the tabulated ones: the table's mesh is not the outlier the lead asked about.

### The miss

Row C of the Shell3 lower limit is missed, and **the cause given in amendment 1 is not supported**: it predicted a step of 0.19 from mesh 48 to 96, and the step was 0.28, larger than the one before. The sequence is not shown to settle. What is known:

- The steps are small: 6.4e-4 and 7.3e-4 of the load, against a limit of 2e-2. Should the drift go on at this rate, ten more halvings would leave the load 1.2 percent from the table. That is an extrapolation, not a bound.
- The upper limit of the same runs does settle: steps 0.92, 0.30, 0.12. So do both limits of Shell4, on its three meshes. Shell4 was not run on 96.

Two suspects, **neither tested**. (1) The shear stabilisation `t^2/(t^2 + alpha h^2)` of Shell3: the leg of the triangle is 10.6 on mesh 24, 5.3 on 48 and 2.6 on 96, beside a thickness of 6.35, so the factor changes most over just these meshes and the error is no power of `h` there. (2) The point load, whose field in a shear-flexible shell is singular, a logarithm giving equal steps per halving. The registration argued that this moves only the deflection; the argument treats it as a spring in series and may be too simple at the lower limit. Three runs would tell them apart: Shell4 on 96, Shell3 with the stabilisation removed, and a load spread over a fixed patch.

Both missed tests stay as ignored records, `heavy_shell3_meshes_12_24_48_known_miss` and `c3d_shell3_mesh_96_lower_limit_known_miss`, limits intact.

### Mutations

On an archive copy, one at a time, the two tests on mesh 16 (`runmut.sh`, `mut_*.log`); the copy without a mutation passes. Five of five caught, by both tests:

| Patch | Caught by |
|---|---|
| (plain) bending `t^3/11` | U 4.9e-2, L 2.4e-2, D 0.12 |
| `_membrane` | U 0.14, L 0.11, D, W |
| `_root` | the trace fails at point 1 |
| `_table` | R0; L 7.6e-2 |
| `_thickness` 6.5 | U 5.2e-2, D 0.11 (L not) |

The numbers are those of Shell4.

### Other checks and deviations

- Existing tests on the same path: `sa_roof_published_f610` 2 passed, 1 ignored; `sa_arclength` 2 passed. `baseline_hashes` was not run: no library line changed. The rest of `rcfd-fem` and the workspace were not run.
- After the runs only two names and two ignore texts changed in the test file; before the run of amendment 1 the stop of the trace was made an argument, with the same stop for all other rows.
  The regular tests were run again on the final file as a regression (`final-fast.log`): 4 passed, every printed point of every path equal to the first run.
- Actual size: partial; 0 further registrations (one amendment); 3 heavy runs; 1 question, to the lead; about 100000 bytes.

### Decision

**partial** by the registered rule: a row is missed. Clauses of the acceptance, each met: the tabulated path is recorded; both quarter models are traced through both limit points and the snap-back; both limit loads are within 2 percent (worst 3.4e-3); the rising branch is within its registered limit (worst 6.4e-3 of 2e-2). The convergence row is an addition of the registration, not a clause of the roadmap.

### Question to the lead

Should the open row keep F-798 partial? (a) Partial, with a registered diagnosis of the three runs above under this item; (b) done on the clauses, the diagnosis as an item of its own. Recommendation: (a), since the registered rule says partial, and the drift may concern Shell3 beyond this roof.

### For the lead: roadmap entries

> Proposed status: partial

> ADR 1391, 2026-12-23, partial: test-only. The path of the isotropic hinged roof of thickness 6.35 read from Sze, Liu and Lo (2004), Table 9d (36 pairs, two equal transcriptions), and traced by arc length through both limit points and the snap-back on quarter models. On the table's own 24 x 24 mesh: upper limit load Shell4 2.6e-4 and Shell3 1.8e-3 below 585.9, lower limit load 3.4e-3 and 2.9e-3 short of -386.4 (limit 2 percent); rising-branch deflections within 4.5e-3 and 6.4e-3 (limit 2 percent); the deflections at the two turns of the snap-back within 1.3e-3. Step-size and control rows met, 5 of 5 mutations caught. Every clause of the acceptance is met; one registered extra row is not: the differences of the Shell3 lower limit load do not shrink over meshes 12, 24, 48 (0.03, 0.25), nor over 24, 48, 96 (0.25, 0.28), and the cause is not found.

> Gap: Every clause of the acceptance is met, but a registered mesh-convergence row is missed: the lower limit load of Shell3 moves by 0.25 and 0.28 (7e-4 of it) over meshes 24, 48, 96 and is not shown to settle. The diagnosis of amendment 1 failed; the shear stabilisation of Shell3 (its scale crosses the thickness near mesh 48) and the point load are suspected, neither tested.

## Amendment 2 (2026-12-23): why the lower limit load drifts, written before its runs

The lead accepted F-798 as partial and asked for a registered diagnosis under this item, one change at a time. F-798 stays partial on rows C3 and C3d-1 whatever comes out; no limit moves. No element is fixed here.

**A correction to addendum 1.** It said that both limits of Shell4 settle. For the lower one that was too strong. Row C compares magnitudes, and the signed steps of `P_L` over 12, 24, 48 are -0.546 and +0.201 for Shell4, as -0.033 and +0.245 (then +0.283) for Shell3. **Both elements turn and then move the same way.** Row C stays met for Shell4 as it was written, but it does not show that the load settles.

**Measure of the drift.** If `P_L(h) = P_0 + b h^2 + c ln h`, two steps give the step that is left when the `h^2` part is taken out,

    D = (4 s_2 - s_1) / 3,    s_1 = P_24 - P_12,  s_2 = P_48 - P_24,

zero for pure second order, and `-c ln 2` per halving with a logarithm. From the recorded values `D = 0.338` (Shell3) and `0.449` (Shell4). The same fit predicts +0.315 for Shell3 from 48 to 96 (measured 0.283), and +0.387 for Shell4 (not run). Any error term that is not `h^2` enters `D`; it is a measure, not a proof of a logarithm.

**One change at a time.** All runs are the trace of this ADR, ended when the load is positive again after the lower limit.

| Id | Change from the recorded runs | Meshes |
|---|---|---|
| A0 | Shell3, point load, shear stabilisation off: `alpha = 0` | 12, 24, 48 |
| A2 | Shell3, point load, `alpha = 0.2` in place of 0.1 | 12, 24, 48 |
| L3 | Shell3 as it is, load spread over a patch | 12, 24, 48 |
| L4 | Shell4 as it is, the same patch | 12, 24, 48 |

*Route for `alpha`.* A model cannot reach it, and that stays so. The constant `shell3::SHEAR_STABILISATION` is edited in an archive copy in the scratch folder, as for a mutation: `0.1` becomes `0.0`, then `0.2`. Nothing of this is committed to the library. The value 0.2 is the one ADR 0454's audit found for triangles in the source; it serves here as a scaled value only.

*Patch.* A square of side `254/6 = 42.33` on the quarter (84.67 on the roof), measured along the arc and the axis: 2, 4 and 8 elements wide on the three meshes. The quarter load of 250 is spread evenly by the trapezoidal rule, all nodal forces vertical, the same for both elements. The limit loads differ from the point load's and are not compared with the table.

**What each outcome means.** `D` against its own element's recorded value: "removed" at or below a quarter, "kept" at or above three quarters, "partly" between. These two fractions are my choice for reading a diagnosis; no acceptance rests on them.

| Outcome on 12, 24, 48 | Reading | Mesh 96 |
|---|---|---|
| A0 removed, A2 larger than 0.338, L3 kept | the stabilisation is the cause for Shell3; the drift of Shell4, which has none, needs another | Shell3 `alpha = 0`; Shell4 point load |
| L3 and L4 removed, A0 kept | the point load is the cause, in both elements: a property of the problem, not of Shell3 | Shell3 patch; Shell4 point load |
| L3 removed, L4 not (or the reverse) | the load acts through one element only; no common cause | the one removed; Shell4 point load |
| A0 and L3 both removed | they act together: the stabilisation shapes the answer to the point load | Shell3 patch (the element users have); Shell4 point load |
| only "partly" anywhere | a contribution, not the cause; the largest is named with its share | Shell4 point load |
| none removed, none partly | **neither suspect**; the cause stays unknown, and is common to both elements if Shell4 goes on drifting on 96 | Shell4 point load |

Any other combination is reported as it is, without a cause.

**Confirmation on 96** (rows, kind solution verification; source: row C on the next meshes, as in amendment 1):

| id / check | holds if | estimate |
|---|---|---|
| K1 the case that removed the drift: `abs(P_96 - P_48) < abs(P_48 - P_24)` | shrinks | holds, if the reading is right |
| K2 Shell4, point load, the same check against 0.201 | shrinks | **fails**, with +0.39, if the drift is common to both elements; holds if it belongs to Shell3 |

A cause is called shown only if its row of the outcome table and K1 both hold. K2 is a comparison: either result is information.

**If the cause is the stabilisation**, the simply supported plate of ADR 0454 (check SS, uniform pressure) is also run with Shell3, `t/a = 0.025`, on 12, 24, 48, so that `h/t` runs from 3.3 to 0.83 as on the roof, against the Navier series with shear flexibility; `D` relative to the deflection is reported, and one sentence for users goes into `docs/structural-solver.md`. Otherwise the plate is not run.

**My expectation**: L3 and L4 removed, A0 kept, because the two elements drift alike and Shell4 has no such stabilisation. This would contradict the argument of the registration that a point load moves only `w`.

Cost: four short sets (about 5 min each on two threads) and at most two runs on 96 (30 to 60 min each), one at a time. Tests `diag_*`, all ignored.

## Addendum 2 (2026-12-23): the first stage of the diagnosis, written before the run on mesh 96

Each set run once at 1902d8ee1 (`diag_patch.log`, `diag_a0.0.log`, `diag_a0.2.log`), two threads; the two `alpha` sets on an archive copy with the constant edited.

| Id | `P_L` on 12, 24, 48 | steps | `D` | over the recorded `D` | reading |
|---|---|---|---|---|---|
| recorded, Shell3, point load | -385.253, -385.286, -385.041 | -0.033, +0.245 | 0.338 | 1 | |
| recorded, Shell4, point load | -384.526, -385.072, -384.871 | -0.546, +0.201 | 0.449 | 1 | |
| A0 Shell3, `alpha = 0` | -386.573, -385.707, -385.180 | +0.866, +0.528 | 0.415 | 1.23 | kept |
| A2 Shell3, `alpha = 0.2` | -384.247, -384.897, -384.908 | -0.650, -0.010 | 0.203 | 0.60 | partly |
| L3 Shell3, patch load | -396.365, -395.525, -395.031 | +0.841, +0.494 | 0.379 | 1.12 | kept |
| L4 Shell4, patch load | -395.614, -395.297, -394.850 | +0.318, +0.447 | 0.490 | 1.09 | kept |

**Neither suspect is the cause.** Switching the stabilisation off, or spreading the load, leaves the drift as large as before. My expectation (the point load) was wrong. The stabilisation does change the steps, and doubling it lowers `D` to 0.60 of its value; but with none at all `D` is the largest of the Shell3 runs, so it hides part of the drift and does not make it. By the table only Shell4 on 96 is run, and the plate is not.

What the sets do show: without the stabilisation, and with the patch load, the Shell3 steps have one sign and shrink, by 1.64 and 1.70. That is what an error of about first order gives, not a logarithm (ratio 1). `D` cannot tell the two apart, so the run on 96 is read for both. From the recorded Shell4 values, the step from 48 to 96 is

- +0.39 if the extra term is `ln h`,
- +0.22 if it is `h`.

Row K2 fails in either case (0.201 is the step before). This reading is made after the first stage and before the run; it adds no limit.

## Addendum 3 (2026-12-23): Shell4 on mesh 96, and the end of the diagnosis

One run at 3d5553e38 (`diag_s4_96.log`), 60 min with one test thread on a loaded machine. `P_L = -384.669`, `P_U = 584.457`.

| Row | Holds if | Measured | Met |
|---|---|---|---|
| K1 | shrinks | not run: no case removed the drift | |
| K2 Shell4, point load, steps 24 to 48 and 48 to 96 | second below 0.2005 | 0.2005, 0.2021 | **no** |

**Outcome: neither suspect, and the drift is common to both elements.** That is the last row of the table of amendment 2, with one part of it not as foreseen: A2 (`alpha = 0.2`) read "partly". The registered combination is therefore not met to the letter; what is stated here is only that A0, L3 and L4 all keep the drift, so that neither the stabilisation nor the point load makes it.

**What the drift looks like.** The step was foretold as +0.39 for a logarithm and +0.22 for a term of first order. It is +0.20, so for Shell4 the logarithm is out and first order fits. `P_0 + a h + b h^2` through the meshes 24, 48, 96 gives

| | `P_0` | from the table | still to go from mesh 96 |
|---|---|---|---|
| Shell4 | -384.40 | 5.2e-3 | 7e-4 |
| Shell3 | -384.37 | 5.3e-3 | 1.0e-3 |

Two elements with different steps arrive at the same load within 1e-4 of it. This was computed after the runs and is an observation, not a check. For Shell3 alone the evidence is weaker: from its first three meshes the first-order form foretold +0.19 and the run gave +0.28. If the form is right, the steps would begin to halve beyond mesh 96; no run shows that.

**What it means.** The converged lower limit load is about 0.5 percent from the tabulated one instead of the 0.3 percent seen on mesh 24, inside the 2 percent of the acceptance. The recorded rows U, L, D, S, W do not change. Shell3 needs no fix on this evidence, and none is proposed. As registered, the plate was not run, since the stabilisation is not the cause; so nothing is said here about other problems.

**The cause of the first-order term is not found.** Both elements share the flat facets, the penalty on the drilling rotation, the hinge, the free edge and its corner with the hinge. None of these was varied.

Deviations: none in the runs. Size of this part: four short sets, one run on 96 (two were allowed for).

### Question to the lead

(a) Stop here and leave F-798 partial with the gap below; (b) go on with the free edge and the drilling penalty as the next suspects. Recommendation: (a). What is left is about 1e-3 of the load, twenty times below the limit, in a comparison with another code whose own error is not stated.

### For the lead: roadmap entries

> Proposed status: partial

> ADR 1391, 2026-12-23, amendment 2, still partial: the drift of the lower limit load of the 6.35 roof is not special to Shell3. On mesh 96 the step of Shell4 is 0.202 after 0.201, that of Shell3 0.283 after 0.245. Neither suspect is the cause: with the shear stabilisation of Shell3 off the drift measure is 1.23 of its value, with the load spread over a patch 1.12 (Shell3) and 1.09 (Shell4). The steps are consistent with an error of first order in the mesh size, by which both elements extrapolate to -384.4, 0.5 percent short of the tabulated -386.4; what causes that term is not found.

> Gap: Every clause of the acceptance is met, but the lower limit load is not shown to settle: over meshes 24, 48, 96 it moves by 0.25 and 0.28 (Shell3) and by 0.20 and 0.20 (Shell4), 5e-4 to 7e-4 of it per halving. Neither the shear stabilisation of Shell3 nor the point load is the cause. The steps look like a first-order error common to both elements; its cause is not found.
