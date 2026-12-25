# ADR 1541: F-1420 registration: a Spalart-Allmaras wall mode without the step at y+ 5

Status: **REGISTERED 2026-12-25, written before any code of F-1420 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1420-sa-wall-switch.md` ([the brief](briefs/f1420-sa-wall-switch.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1420-sa-wall-switch` on b9fa0f9fc ("the base").

Size (agent): done; 0; 2; 1; 163169

## The problem

In the wall mode `auto` of the Spalart-Allmaras (SA) model a wall cell above y+ 5 has its nuTilde fixed to the value whose eddy viscosity is that of Spalding's law, nut/nu = dy+/du+ - 1. At or below 5 the cell solves the transport equation. The two values differ. [ADR 1530](1530-f1396-registration-the-nutilde-residual-that-stalls-at-15-degrees.md) found one wall cell of the NACA 0012 at 15 degrees where neither state is consistent: free, it settles at y+ 5.0125, fixed, at 4.9427. The iteration cannot end there.

## How others treat SA at the wall

Read for this text:

- **G. Medic, G. Kalitzin, G. Iaccarino, E. van der Weide, "Adaptive wall functions with applications"** (aero-comlab.stanford.edu/vdweide/aiaa_submitted_revised.pdf; pages 4 to 6 and the conclusions). They do not blend. The value of the turbulence variable in the first cell is enforced at every y+, from a table of the model's own flat-plate solution. They report that the error in the friction is largest with the first cell centre at 5 < y+ < 11 "despite the use of correct boundary conditions", and trace it to the linear interpolation of the eddy viscosity to the face above the wall cell.
- **T. Knopp, "Model-consistent universal wall-functions for RANS turbulence modelling"** (num.math.uni-goettingen.de/bail/documents/proceedings/knopp.pdf; section 3.1, eqs. (4), (6) to (8), and section 3.2). He blends two laws of the *velocity*, not the turbulence variable: F_SA = (1 - phi) F_Spalding + phi F_Reichardt with phi = tanh((y+/24)^3), fitted to the model's own solution. He avoids a value for the turbulence variable off the wall and solves its equation with zero at the wall, because in flows with a pressure gradient the value of the flat plate is wrong there.
- **M. Padmanabha et al., "Boundary treatment algorithms for meshfree RANS turbulence modeling"** (arXiv 2601.10661v2, pages 6 and 7). It names the bounds: viscous sublayer y+ < 5, buffer layer 5 to 30, log layer above 30. It lists two ways to treat a point in the buffer layer: a switch at its middle, or a blending function.

So the literature enforces the value everywhere (Medic) or nowhere (Knopp). No source was found that blends the SA transport equation with a value of a law, as this item asks. The form below is therefore derived here. The first way exists in the code as `auto_sa_law` ([ADR 0168](0168-job49e-sa-wall-treatment-in-the-buffer-layer.md)). Kalitzin et al. (2005), the paper both build on, was not read.

## Design

**D1, the band: y+ 5 to 30.** Each of the two states of the switch has a range where it is founded. Below y+ 5 the cell lies in the viscous sublayer: its profile is linear, which is what the finite-volume scheme assumes, so the transport equation is resolved. Above 30 it lies in the log layer, where the law holds and the scheme cannot resolve the profile. The buffer layer between is where neither is founded, and there the passage belongs. The lower end is the place of today's switch, so below 5 and from 30 on nothing changes, bit for bit.

**D2, the weight.** The law's value matters as far as the cell is turbulent. The measure for that is the share of the shear stress that the law gives to the turbulence, in a layer of constant stress: s(y+) = 1 - du+/dy+. The weight is this share, stretched to run from 0 to 1 over the band:

    w(y+) = (s(y+) - s(5)) / (s(30) - s(5)), 0 below 5, 1 from 30 on.

It has no free constant. With the code's law (kappa 0.41, E 9.8) s(5) = 0.092 and s(30) = 0.889. w is 0.08 at y+ 6, 0.29 at 8, 0.48 at 10, 0.77 at 15, 0.90 at 20. Half of the stress is turbulent at y+ 10.3, which is also the middle of the passage. s increases with y+ and is smooth, so w is continuous, with a kink at each end. Knopp's phi is no alternative: it weighs two velocity laws, is 0.07 at y+ 10, and was fitted.

**D3, the equation of a wall cell in the band.** The transport equation R(x) = 0 gets a tie to the law's value v:

    R(x) + w/(1 - w) K (v - x) = 0,   K = (nu + v)/sigma |S_f| / y

K is the diffusive conductance between the cell centre and its wall face at the law's value, a coefficient the equation has anyway. At w = 0 the tie is gone; as w goes to 1 x goes to v. From 30 on the cell is fixed as today. The tie is linear in x, so it goes on the diagonal and the right side with the right sign.

The obvious choice, to weigh the matrix row by its own diagonal, is wrong: the diagonal contains the relaxation, the time step and the linearisation of the destruction, so the converged answer would depend on all three. Row C4 guards this.

**D4, the vorticity.** The switch changes a second thing: it replaces the vorticity of the wall cell by the law's strain. In the band the cell takes (1 - w) of the first and w of the second.

**D5, the key.** `turbulence.sa.wall_switch` = `step` (default) | `blend`, left out of the hash and of the written text at its default. `blend` with another model, or with a `wall_mode` other than `auto`, is refused with an error at the key.

**Why the stall should end, estimated beforehand.** In cell 28 of ADR 1530 nuTilde/nu falls from 4.79 to 2.48 when the cell is fixed, and y+ by 0.07. Near y+ 5 w rises by 0.071 per unit of y+. With the tie and the row of about the same size, a unit of y+ changes nuTilde/nu by about -0.16, and this changes y+ by -0.005. The loop gain is far below 1, so there is a solution and the iteration contracts to it.

**What is expected of the friction.** Probably worse in the lower buffer layer. ADR 0168 measured +20 % at y+ 5 to 8 with `auto` and traced it to the linear eddy viscosity at the first face. The free cell of ADR 1530 has more nuTilde than the law, so more eddy viscosity at that face, and more friction. This item smooths a step; it does not cure that error.

## Set-ups

**Channel**: that of ADR 1530 with its amendment 1 (8 by 12 cells, fixed linear profile, zero gradient on the far side, `newton`, settled when the change of nuTilde is below 1e-10 in at most 5000 sweeps, largest nuTilde below 1e5 nu).

**Points of the scan**: 120 intervals of equal ratio from y+ 1 to 30, and y+ 5 besides. At each point one pair, y+ (1 - 1e-6) and y+ (1 + 1e-6).

**Aerofoil**: the case text D-NW-a15 of ADR 1484 (SA-a15 of ADR 0760 with `newton`) and the same text without that key, which is SA-a15 itself. Mesh M1w-far500, at most 8000 iterations. The lift is cl_eff.

**Plate**: `Plate` of ADR 1476 with linear-upwind nuTilde and its stop, at most 14000 iterations, `newton` (the same solution, and ends the cycle on coarse grids). Nodes along the plate: the TMR axis of the 13056-cell grid. Across: first cell centre at y+ 1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 20, 25 and 30 at x = 0.97, by u_tau = sqrt(2.70565e-3/2); cells grow by a constant ratio near 1.15 up to the height 1, the number of cells rounded up and the ratio solved for it. Both settings on each of the 13 grids.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | no step | the channel with `blend`: relative change of the settled wall-cell nuTilde in every pair of the scan | 1e-4 | acceptance | 1e-5 | 10 | code verification |
| C2 | "at any y+" | the same scan: between neighbouring points, the change of ln nuTilde less the trapezoid of the slopes of the pairs; a step between two points would show here | 0.02 | the error of the trapezoid at a kink, h/4 times the change of slope (h = 0.028), taken at a change of slope of 3 | 0.003 | 7 | code verification |
| N1 | negative control | C1 at y+ 5 and C2 on the interval that holds 5, with `step` | 0.1 or more in both | ADR 1530, F1 (0.803) | 0.8; 1.6 | 8 | code verification |
| C3 | outside the band | settled channel at y+ 1, 3, 4.99, 30.01 and 40: nuTilde of every cell, `blend` against `step` | equal bit for bit | tolerances.md, "Bit-identity" | equal | exact | code verification |
| C4 | one solution | channel at y+ 6, 10 and 20 with `blend`: `newton` and `lagged`, relaxation 0.7 and 0.35 | 1e-8 relative | tolerances.md, "Same discrete problem by two routes" | 1e-10 | 100 | code verification |
| C5 | the weight | w at the ends, monotone between, and the formula at y+ 10.333, where s = 0.5 | 1e-9 | tolerances.md, "Agreement with a closed form" | 1e-14 | 1e5 | code verification |
| A1 | SA-a15 | the case itself with `blend` | meets its residual targets of 1e-6 within 8000 iterations; abs(cl_eff - 1.4932) <= 1e-3 | acceptance | 1500 iterations; 5e-4 | 5; 2 | solution verification |
| A2 | SA-a15, `newton` | the same with `newton` | as A1 | acceptance, read with ADR 1530 | 1500; 5e-4 | 5; 2 | solution verification |
| P1 | plate | both settings on 13 grids: Cf(0.97) against 2.70565e-3 and against the 13056-cell value 2.733625e-3, y+ there, iterations, converged or not | reported | acceptance | - | none (reported) | solution verification |
| K1 | the key | default and `step`: same hash, same text, same fields bit for bit; `blend` reaches the model; refused at the key with `k_epsilon`, with `resolved` and with `auto_sa_law` | as said | rule 3; the brief | met | exact | unchanged default output |
| D1 | defaults | `baseline_hashes`; the existing SA tests; diff of existing tests, goldens and patches | pass; pass; empty but for added rows | rule 3 | met | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings`, `--lib` of `rcfd-turb` and `rcfd-api`, `docs_site`, `case_schema_page`, every mutation patch applies, `process_report.py --check` | pass, but for a generated file that is not current | rule 7 | met | exact | code verification |

**Reading of P1, fixed now.** `blend` is called worse at a y+ if its error against 2.70565e-3 is larger in size by more than 0.5 percentage points, better if smaller by more than 0.5, equal otherwise. Whichever is better is reported, with the numbers. A run that does not converge is named and its Cf is given as the last value.

**Reading of A1 and A2.** The acceptance names "the case SA-a15 of ADR 0760", which is A1. The stall was diagnosed on A2. Both are asked for; if one fails, the item is partial.

**Tests.** `crates/rcfd-turb/tests/sa_wall_blend_f1420.rs`: C1 to C5, N1, fast; P1, an ignored heavy record. `crates/rcfd-api/tests/sa_wall_blend_key_f1420.rs`: K1, fast; A1 and A2, ignored heavy, with the mesh in `F1420_MESH_DIR`.

**Mutations.** V1 (committed): w is 1 everywhere above y+ 5, the old step; C1 must fail. V2: the tie takes the matrix diagonal in place of K; C4 must fail. V3: the key is not passed to the model; K1 must fail.

**Where.** Hosted, `windows-latest`, from a gate branch that is deleted afterwards: one job for the fast tests and the mutations, one for the plate, one for the aerofoil, at most two at a time.

**Decision rule.** Done if C1 to C5, N1, A1, A2, K1, D1 and Q1 hold, P1 is reported and V1 to V3 are caught. Partial otherwise. A missed limit stays, as a known miss.

**The default** is not changed. Whether a user should take `blend` is answered from P1.

**Not covered.** The error of the friction in the buffer layer itself. DES, transient runs, three dimensions, other angles. The wall mode `auto_sa_law`, which also stalls (ADR 1530, X2).

## Amendment 1 (2026-12-25, before the corrected runs): the strength of the tie

The first run of the fast tests (hosted run 51733371909, job "fast", on the code of the registered design) met N1, C3, C4, C5 and K1 and **missed C1 and C2**, both at the upper end of the band: the pair at y+ 30 changes by 4.85e-4 (limit 1e-4), and 1.33 of ln nuTilde is left unexplained in the last interval (limit 0.02). These misses stand as the record of the design as registered. When this was written, the runs of the aerofoil and the plate with that design were going and none of their results had been seen.

**The cause is the design.** K of D3 is the conductance at the law's value, about 11 nu here. In this channel the cells above have nuTilde of the order of 200 nu, so the transport equation holds the wall cell about ten times more strongly than K. The weight then says little: at w = 0.99 the cell is still far from the law's value, and it falls to it in the last bit of the band. The passage is continuous, but so steep that it is a step for the purpose of this item.

**D3, corrected.** The tie has to be as strong as the equation it competes with. Let D be the diagonal of the cell's steady equation in its plain form: convection, diffusion and the destruction divided by nuTilde. K = D. With N for everything else, the row D x = N becomes

    x = (1 - w) N/D + w v,

that is, the mean of the value the cell's own equation gives and the value of the law, weighed by w. The slope of the passage is then w' times the difference of the two, and cannot pile up at an end.

D is taken before the relaxation, the time term and the addition of `destruction = "newton"` go into the matrix. So the objection of the registration to "the matrix diagonal" does not apply, and row C4 still guards it: the converged answer depends on none of the three.

**What stays.** The band, the weight, the vorticity, the key, every set-up and every limit. **V2** becomes: the tie takes the diagonal after the addition of `newton`; C4 must fail. V1 and V3 are run again on the new code. All rows are judged on the corrected design; the values of the first design are reported beside them where they were run.

**Estimate.** At y+ 30 the slope of w against ln y+ is about 0.2 and N/D at most about 15 times v, so a pair changes by at most 6e-6 (limit 1e-4).

## Amendment 2 (2026-12-25, before the corrected run of C2): the measure at the end of the band

The run of amendment 1 (hosted run 51735099909, job "quick") met C1 (1.87e-5), N1, C3, C4, C5 and K1, and caught V1 to V3. **C2 missed again**: 0.129 (limit 0.02) in the last interval, y+ 29.16 to 30. The heavy jobs had not started, so no result of the aerofoil or the plate with the corrected design was known.

The measure is at fault here. Its limit rests on a change of slope of 3 at a kink. At y+ 30 the slope of ln nuTilde goes from about -19 to +0.6, and h/4 times 20 gives 0.14, which is what was found. The trapezoid takes the slope of a pair that straddles the kink, so it is wrong by an amount that shrinks with h. A step would not shrink.

**C2, corrected; the limit stays 0.02.** An interval in which more is left unexplained is halved, and its halves are judged in the same way, at most 10 times (a width of 3e-5). A step between two points stays in one of the halves at its full size and fails. **N1** gets the same for the default at y+ 5: 0.1 or more has to be left after the 10 halvings. The first measure stays as the ignored test `c2_first_measure_known_miss`.

## Amendment 3 (2026-12-25, before the runs it names): the cause of the miss of A1

The hosted run 51736967213 met A2 (`newton`: converged in 1163 iterations) and **missed A1**: SA-a15 with the default `destruction = "lagged"` and `blend` ends after 8000 iterations with momentum and pressure residuals near 1e-12 and a constant nuTilde residual of 3.0e-3. The lift is met in both. The limit stays and A1 becomes a known miss.

The two runs have the same discrete equations (row C4), and A2 ends in a solution of them. So a solution exists that `lagged` does not reach. **The hypothesis:** it is the cycle of the lagged destruction term, which ADR 1476 found on the flat plate and ADR 1484 ended with `newton`, not the wall switch. Three runs, reported, no limit:

| Id | Run | It tells |
|---|---|---|
| D1 | A1 again, 2000 iterations and 400 more | the cell with the largest change, its share, whether it is a wall cell, its y+ and weight, the last eight changes |
| D2 | A1 with `turbulence.relax` 0.35 in place of 0.7, at most 8000 iterations | the cure K9 of ADR 1476 changes the iteration and not the equations: if it converges, the iteration is at fault |
| D3 | A2 to its end, then `lagged` from that state, 2000 iterations | does `lagged` leave the solution? |

The hypothesis holds if D2 converges or D3 leaves the solution, and the cell of D1 is not a cell that goes in and out of the band. D3 uses the live change of the turbulence settings, which starts the new model from the eddy viscosity of the old one.

### Result of the three runs (hosted run 51741863301), and the hypothesis

| Id | Result |
|---|---|
| D1 | cell 147, a wall cell, has the largest change in 400 of 400 iterations; the changes alternate between 3.0509e-3 and 3.0417e-3 without decay; its y+ stays between 8.899934 and 8.900015, weight 0.383. No wall cell crosses y+ 5 or 30 |
| D2 | converged in 2064 iterations, cl_eff 1.493224060 |
| D3 | `lagged` leaves the converged state and ends in the cycle of D1, in the same cell |

The hypothesis holds: the iteration is at fault, not the equations, and no cell goes in or out of the band. But the wall switch has a share in it that the hypothesis left out. With `step` cell 147 is fixed and has no equation that could cycle. `blend` gives every wall cell of the band its own equation back, and with it the two-step cycle of the lagged destruction.

## Amendment 4 (2026-12-25, before the runs that judge it): the linearisation in the band

**D3, extended.** A wall cell with a tie always takes the addition of `destruction = "newton"` (ADR 1484), whatever the key `sa.destruction` says. The addition stands on the diagonal and, times the present value, on the right side, so it cancels at convergence: the settled answer is the same and only the way to it changes. K keeps the diagonal without it (amendment 1). Cells without a tie, and so every case with `step`, are not touched.

**What this makes of the rows.** No limit moves. A1 is run again and judged as registered; its miss with the code of amendments 1 and 2 stands in the record. A2 and P1 use `newton` everywhere, where this changes no operation; A2 is run again and has to print the same digits, and P1 is then not run again. The fast rows are run again. In C4 the tied cell now has the same linearisation in all four runs, so C4 tests the relaxation there and the linearisation only in the other cells. **V2** therefore becomes: the tie is divided by the relaxation factor; C4 must fail.

**Estimate.** The cycle of cell 147 ends. Whether another cell then cycles with `lagged` is not known: ADR 1484 saw such cycles away from the wall. If one does, A1 stays missed and the advice is `newton`.

The test that printed D1 to D3 is removed, because the code it measured is replaced; it is in the commit before this one.

### Result, and the design that stays

The hosted run 51745486748 on the code of amendment 4 met every fast row and caught V1, V2 (in its new form: C4 5.3e-2) and V3. A2 printed the same digits as before. **A1 missed again**: the nuTilde residual now stays at 1.72e-3, from iteration 1000 to 8000, with the same lift. Since the band cells no longer use the lagged term, the cycle must sit in another cell; which one was not looked at.

**Amendment 4 is withdrawn.** It was added to bring A1 home and does not. The code is again that of amendments 1 and 2, which run 51736967213 measured in full; `sa.rs` is that file unchanged. V2 is again the form of amendment 1, which that run caught.

## Addendum 1 (2026-12-25): results

All values are from the hosted run 51736967213 (`windows-latest`, commit 51675d358 with a workflow file) unless another run is named. The gate branch is deleted. The mesh has the sha256 `58edaa75...`, as in ADR 1530, addendum 1, and not that of ADR 0760.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 1e-4 | 1.87e-5, at y+ 29.16 | yes; the registered design missed (4.85e-4) |
| C2 | 0.02 | 1.84e-2, above y+ 29.16 | yes, by the measure of amendment 2, **with little margin**; the first measure gave 1.33 (registered design) and 0.129 (amendment 1) |
| N1 | 0.1 or more in both | 0.803; 1.62 | yes |
| C3 | equal bit for bit | equal | yes |
| C4 | 1e-8 | 3.7e-9 | yes |
| C5 | 1e-9 | 0.512074737091 on both sides | yes |
| **A1** | residuals of 1e-6 in 8000 iterations; lift within 1e-3 | **not converged, `res_nut` 3.0e-3**; cl_eff 1.493223902, 2.4e-5 off | **no** (lift: yes) |
| A2 | as A1 | converged in **1163** iterations; cl_eff 1.493224226, 2.4e-5 off | yes |
| P1 | reported | the table below; all 26 runs converged | reported |
| K1 | as said | as said | yes |
| D1 | pass; empty but for added rows | no existing test, golden or patch is edited; one schema key and one inventory row are added, with their counts. `baseline_hashes` runs in the pull request | by the pull request |
| Q1 | pass | fmt, clippy `-D warnings` of `rcfd-turb` and `rcfd-api`, every patch applies; `process_report.py --check` names only the index, which the lead writes. The rest runs in the pull request | by the pull request |

**Mutations.** All three caught: V1 (committed) by C1, 0.803; V2 by C4, 3.5e-2; V3 by K1.

**Why A1 misses.** The default `destruction = "lagged"` ends in a cycle of two iterations in one wall cell, at y+ 8.90, far from both ends of the band (amendment 3). It is the iteration and not the equations: half the relaxation (`turbulence.relax` 0.35) converges in 2064 iterations and `newton` in 1163, with lifts that agree to 4e-7. ADR 1476 and ADR 1484 describe this cycle. The step at y+ 5 has no part in it. With the step neither `newton` nor `lagged` converged (ADR 1530, addendum 1, table 2, rows C0 and R2); with `blend` one of the two does.

### The plate

Cf at x = 0.97 against 2.70565e-3 (CFL3D), in percent; the reading is the one fixed in the registration (0.5 points).

| y+ | `step` | `blend` | reading | iterations, `step` / `blend` |
|---|---|---|---|---|
| 1 | +1.98 | +1.98 | equal | 973 / 973 |
| 2 | +3.97 | +3.97 | equal | 765 / 766 |
| 3 | +6.20 | +6.21 | equal | 651 / 649 |
| 4 | +12.14 | +12.16 | equal | 529 / 537 |
| 5 | +18.45 | +18.26 | equal | 513 / 471 |
| 6 | +19.80 | +19.51 | equal | 504 / 518 |
| 8 | +17.68 | +17.24 | equal | 452 / 471 |
| 10 | +14.74 | +14.26 | equal | 409 / 423 |
| 12 | +12.32 | +12.19 | equal | 384 / 400 |
| 15 | +9.69 | +10.07 | equal | 348 / 348 |
| 20 | +6.98 | +7.32 | equal | 315 / 306 |
| 25 | +5.37 | +5.51 | equal | 298 / 287 |
| 30 | +4.27 | +4.27 | equal | 281 / 269 |

`blend` is up to 0.48 points better from y+ 5 to 12 and up to 0.38 points worse from 15 to 25. The registration expected it to be worse in the lower buffer layer; it is not. **The error itself stays**, up to 20 % at y+ 6 with either setting. Against the 13056-cell value (2.733625e-3) every error is about 1 point smaller and the order is the same.

**Deviations.** Four amendments. 1 changed the design after C1 and C2 had missed; 2 changed how C2 is measured, not its limit; 3 added three diagnostic runs; 4 was tried and withdrawn. No limit moved. Two heavy jobs of the first design were stopped when that design was replaced.

**Not proven.** That `blend` with `newton` converges at other angles, meshes or in three dimensions. That C1 holds in a flow other than this channel: the steepest place is just below y+ 30, where nuTilde falls to the law's value with a slope of about -19 per unit of ln y+. Which cell cycles in A1 after the band cells were cured. DES and transient runs. Any system but Windows, until the pull request's checks have run.

**Decision by the rule: partial**, because A1 is missed. The miss stands as the ignored test `a1_aerofoil_at_15_degrees_known_miss` with its limit.

Size (agent), actual: partial; 0; 3; 3; 163169 (three heavy hosted jobs that ran to their end, none on the shared machine; the bytes were not counted)

## Open questions for the maintainer

1. **Does A2 satisfy the acceptance, which names SA-a15 without saying which linearisation?** (a) No: the case of ADR 0760 has none, so it runs with `lagged`; F-1420 stays partial and the next step is question 2. (b) Yes: the item exists because of the stall that ADR 1530 found with `newton`, and that stall is gone. Recommendation: (b), with the restriction written in the note; the documentation of the key already says to use `newton`.
2. **Should `newton` become the default of `sa.destruction`?** It is the cause of what is left of A1, but a changed default moves results' bits. (a) A study first, as an item of its own. (b) Leave it. Recommendation: (a).
3. **Should `blend` become the default?** Recommendation: no. The friction is equal, and one aerofoil at one angle is little evidence.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1541, 2026-12-25, partial: turbulence.sa.wall_switch = "blend" (default step, same bits) ties the wall cell to the value of Spalding's law over y+ 5 to 30, weighed by the turbulent share of the stress that the law gives. The channel has no step from y+ 1 to 30 (1.87e-5 over a pair, limit 1e-4). SA-a15 with sa.destruction = "newton" converges in 1163 iterations where it stalled before, lift 1.493224. With the default lagged it does not converge. The flat plate at 13 y+ from 1 to 30: the wall friction with both settings is equal within 0.5 points. Hosted run 51736967213.

> Gap: SA-a15 with the default sa.destruction = "lagged" stays at a nuTilde residual of 3.0e-3 after 8000 iterations (limit 1e-6), its lift within 2.4e-5: a cycle of two iterations of the lagged destruction in a wall cell at y+ 8.9, not the step. relax 0.35 or newton ends it. The error of the wall friction with the first cell in the buffer layer, up to 20 % at y+ 6, is the same with both settings. One angle and one mesh.

> Follow-up: SA: newton as the default linearisation of the destruction. Deps: F-1420. Acceptance: The committed steady Spalart-Allmaras cases and SA-a15 of ADR 0760 with turbulence.sa.wall_switch = "blend" are run with sa.destruction = "lagged" and "newton"; iterations to the residual targets, runs that do not converge and the change of every reported force are tabled. Where both converge the forces agree within a limit registered before the run. The table ends in a recommendation to the maintainer on the default; the default itself is not changed by this item.
