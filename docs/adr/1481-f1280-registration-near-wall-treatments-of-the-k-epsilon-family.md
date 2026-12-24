# ADR 1481: F-1280 registration: near-wall treatments of the k-epsilon family on the flat plate

Status: **REGISTERED 2026-12-24, written before any code of F-1280 and before any run of its checks.** The existing library was run for diagnosis first; those runs are listed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1280-keps-near-wall.md` ([the brief](briefs/f1280-keps-near-wall.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1280-keps-near-wall` at 9d6fb50ff. No earlier commit names the item.

Size (agent): done; 0; 0; 2; 178811

## Acceptance, by clause

- **a1** Non-equilibrium wall functions exist as an opt-in with a case key.
- **a2** Their attached-flow limit equals the standard wall function on a zero-pressure-gradient plate within a registered limit.
- **a3** Smooth plate, y+ near 30: skin friction within 5 % of Prandtl-Schlichting for standard, scalable and non-equilibrium.
- **a4** Smooth plate, y+ near 1: the same for scalable and enhanced; enhanced converges to a registered residual.
- **a5** Fully rough plate: k-epsilon within 10 % of the fully rough correlation.
- **a6** A treatment that misses is recorded with its cause; the documentation names the y+ range of each.
- **a7** Defaults stay bit-identical. SST is not part of the item (F-043).

**Open points of the dependencies.** F-203 (partial) lacks exactly a1, a3 for standard and a4 for enhanced; its SST part stays with F-043. F-042 (partial) misses the reattachment window on the step: this item does not touch it, and no separated flow is checked here.

## Diagnosis with the existing library

Scratch program on the plate of [ADR 0015](0015-turbulence-finishing.md), check C2 (Re 5e6 per unit length, 140 cells along the plate, free stream k = 1.5e-4, epsilon = 1e-3). No library file was changed.

**Standard at y+ 30 misses because of the first 3 cm.** The result of ADR 0015 is reproduced: -6.15 % (L = 1) and -4.42 % (L = 2); scalable gives -4.01 and -3.10 %. In the first seven cells (x below 0.034) the wall cell has `y*` about 5, since `y*` comes from k and k is still that of the free stream. Below `y*` = 11.53 the standard function takes a laminar wall layer and switches the production off, so the friction there is half that of scalable (0.0021 against 0.0050 at x = 0.024). From x = 0.05 on it recovers, and at x = 0.53 the two agree to 0.1 %. The correlation is for a plate that is turbulent from the leading edge. So the set-up, not the log law, makes the miss: the free stream is too weak to start the wall cell in the log layer.

**Enhanced at y+ 1 does not converge because of the linear solve of epsilon.** In 24,000 iterations the change of `nu_t` falls to 2e-5 and jumps back to 2e-3, again and again. With `relax_nut` = 1 the cycle repeats every 75 iterations to all printed digits. At a jump, k and u stand still and epsilon moves by 0.4 % over a whole band of cells in one iteration. The cause: epsilon of the wall cells is imposed by a diagonal 1e8 times larger. These rows rule the residual norm. The solver stops when the norm has fallen by 1e-6, which the wall rows alone achieve, and the other cells are left unsolved until their error is large enough. With the solver tolerance at 1e-11 and nothing else changed, there is no jump, and the run converges in 1,626 iterations: -0.38 % (L = 1) and -1.13 % (L = 2). So the numbers of row P5 are expected, not blind; its limit is the acceptance's.

## Design

**D1. Exact wall rows** (`turbulence.wall_epsilon_rows` = `penalty`, the default, or `exact`). With `exact`, the row of a wall cell becomes `diag * eps = diag * eps_w`, with its off-diagonal coefficients zero. The same value is imposed, and the row weighs as much as any other. The default stays, because `f294_default_bits.rs` pins the bits of an `enhanced` case (question 1).

**D2. Non-equilibrium wall function** (`turbulence.wall_function` = `non_equilibrium`), derived here. Near a wall the total shear stress is `tau(y) = tau_w + P y`, all per unit density, with P the driving pressure gradient along the wall: Shih, Povinelli, Liu, Potapczuk and Lumley, "A Generalized Wall Function", NASA/TM-1999-209398, Eq. (14) (read). P is `(grad p - f) . t`, with f the body force and t the direction of the wall-parallel velocity of the cell. The two zones and the length scale are those of the standard function: `u* = C_mu^(1/4) sqrt(k)`, `nu_t = 0` below `y_v = y*_lam nu / u*`, and `nu_t = kappa u* y`, with nu neglected, above.

Integrating `dU/dy = tau / nu_eff` from the wall to the cell centre `y_P > y_v`:

`U_P = tau_w ln(E y*) / (kappa u*) + P X`, with `X = y_v^2 / (2 nu) + (y_P - y_v) / (kappa u*)`,

because `y_v / nu = ln(E y*_lam) / (kappa u*)` at the intersection. Hence `tau_w = kappa u* (U_P - P X) / ln(E y*)`: the standard law with a corrected velocity. For `y_P <= y_v`, `tau_w = nu U_P / y_P - P y_P / 2`.

The production of k in the wall cell, of height `y_n = 2 y_P`, is the cell average of `tau^2 / (kappa u* y)` over the turbulent zone. The part with `tau_w` alone is left as the standard function has it, so that the limit P = 0 is exact. The rest is added:

`G = G_std(tau_w) + w [2 tau_w P (y_n - y_v) + P^2 (y_n^2 - y_v^2) / 2] / (kappa u* y_n)`, for `y_n > y_v`, not below zero.

w is the factor that the chosen `wall_treatment` puts on the standard production. The dissipation depends on k and y only and stays standard. Two safeguards: `(U_P - P X) / U_P` is kept within [0, 2], since a linear correction larger than the velocity itself has left its range; and the wall viscosity is at least 0.05 nu, as in the scalable function.

**What this is not.** Cell-averaged production and dissipation of a two-layer wall cell, the idea of Chieng and Launder (described in Launder and Sindir's final report to NASA, NTRS 19830002110, section 2.2, read; the paper of 1982 was not), would also average the dissipation of the viscous layer. For the plate cell of y* = 35 my arithmetic gives 6 % less wall shear at the same velocity, so that form could not equal the standard function in attached flow. A search for sources also showed a hit in a vendor's manual; the page was not opened.

**D3. Scope of D2.** Steady algorithms, smooth walls. With `pimple` or a roughness it is a located error. `realizable` and `rng` may use it.

**D4. Set-up T, a tripped plate.** As ADR 0015 C2, but the free-stream k is such that the first cell starts at the intersection: `k = (y*_lam nu / (C_mu^(1/4) y_P))^2` with `y_P` the centre of the first cell, and `epsilon = C_mu k^2 / (10 nu)`, the viscosity ratio 10 of ADR 0015. That is k = 6.4e-4, an intensity of 2.1 %. At that point the standard production is about 3 times the dissipation, so k grows from the first cell. The value follows from the diagnosis; nothing was run with it. The old set-up stays on record with its miss.

## Checks

Plate rows: average skin friction over L = 1 and L = 2 against `0.455 / (log10 Re_L)^2.58`, as in ADR 0015 C2, valid only if the first-cell y+ for x in [0.5, 2] lies in [20, 60] or [0.3, 2]. Converged: velocity change below 1e-9 and `nu_t` change below 1e-6 within 8,000 iterations. P rows and N4 are in `crates/rcfd-turb/tests/keps_plate_f1280.rs`; U rows are unit tests in the same file or in `src`; S rows are in `crates/rcfd-api/tests/keps_near_wall_f1280.rs`.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a3 | standard, y+ 30, set-up T | 5 %, converged | acceptance a3 | 4 % | 1.2 | validation |
| P2 | a3 | scalable, y+ 30, set-up T and set-up of ADR 0015 | 5 %, converged | acceptance a3 | 4 % | 1.2 | validation |
| P3 | a3 | non-equilibrium, y+ 30, set-up T | 5 %, converged | acceptance a3 | 4 % | 1.2 | validation |
| P4 | a4 | scalable, y+ 1, set-up of ADR 0015 (the existing test) | 5 %, converged | acceptance a4 | 4.6 % | 1.1 | validation |
| P5 | a4 | enhanced with exact rows, y+ 1, set-up of ADR 0015 | 5 %, converged | acceptance a4; the residual of ADR 0015 | 1.1 % | 4 | validation |
| P6 | a5 | rough plate, standard with roughness (the existing test) | 10 % | acceptance a5 | 6.3 % | 1.6 | validation |
| P7 | a6 | standard and non-equilibrium, y+ 30, set-up of ADR 0015 | recorded, no limit | none | -6 % | none | validation |
| N1 | a2 | P = 0: wall viscosity, G and epsilon against the standard function, y* from 1 to 1,000 | 0 difference | D2 | 0 | exact | code verification |
| N2 | a1 | `tau_w` and the added part of G against numerical integration of the two-zone layer, both signs of P, y* from 12 to 500 | 1e-8 relative | D2, the error of the integration | 1e-10 | 100 | code verification |
| N3 | a1 | adverse P lowers the wall shear, favourable raises it; the two safeguards hold for any input | as stated | D2 | as stated | 1 | code verification |
| N4 | a2 | plate, set-up T: average friction of non-equilibrium against standard, L = 1 and 2 | 1 % | a fifth of the 5 % of a3 | 0.3 % | 3 | solution verification |
| R1 | a4 | exact rows: after one sweep every wall cell has its imposed epsilon, and the interior rows meet the solver tolerance; with `penalty` they do not | 1e-12 relative; 1e-6 | D1; the tolerance of the solver | as stated | 1 | code verification |
| S1 | a1 | the case keys: accepted values; located errors for non-equilibrium with roughness, with `pimple`, with another model; for `exact` with another model | as stated | D1, D3 | as stated | 1 | code verification |
| S2 | a1 | a run from the case tree against a library run, 60 iterations, for both keys | 1e-12 | ADR 0015 C5 | 0 | large | code verification |
| B1 | a7 | `baseline_hashes`, `f294_default_bits`, `f300_default_bits`, `wall_options`, `restart` of the turbulence state, unit tests of `rcfd-turb`; diff of existing tests | pass as on the base; 0 bytes | acceptance a7 | as stated | 1 | unchanged default output |

**y+ ranges (a6)** go into `docs/case-schema.md` from these rows alone.

## Mutations

- **M1** (committed): the sign of P X is reversed. N2 and N3 must fail.
- **M2**: the added part of G is left out. N2 must fail.
- **M3**: with `exact`, the off-diagonal coefficients stay. R1 must fail.
- **M4**: the case value `non_equilibrium` is read as `standard`. S2 must fail.

## Decision rule

Done if every row with a limit meets it. Partial if a plate row (P or N4) misses, with the miss recorded and its cause given. Todo if N1, N2, R1, S1, S2 or B1 is missed.

## Not covered

- Any flow with a real pressure gradient or separation: D2 is verified against its own derivation, not validated against a measured flow.
- Transient runs, moving walls, roughness and heat transfer with the non-equilibrium function.
- That the solution of `enhanced` depends on the relaxation factor: its epsilon is blended after a relaxed solve. The size of this is not known.
