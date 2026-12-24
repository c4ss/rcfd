# ADR 1502: F-1395 registration: why the LES of decaying isotropic turbulence loses energy too fast

Status: **REGISTERED 2026-12-24, written before any code of F-1395 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1395-les-decay.md` ([the brief](briefs/f1395-les-decay.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1395-les-decay` at 54cbbfdbe ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1395-scratch`.

Size (agent): partial; 0; 1; 2; 70972

## Acceptance, by clause

The roadmap has no entry F-1395 yet; the clauses are those of the lead's message.

- **a** a Smagorinsky constant from a source that was read, not tuned, registered before the run;
- **b** the model off as a control, with a budget of the resolved energy: model, molecular viscosity, scheme with pressure-velocity coupling;
- **c** the convection scheme, **d** the preparation of the start, **e** the box, each switched alone;
- **f** the meaning of every outcome is said beforehand.

## What is known

**The miss** ([ADR 1486](1486-f1218-registration-causes-of-the-decaying-turbulence-miss.md)), condition D: 64^3, developed start, eight seeds, mean difference from Comte-Bellot and Corrsin. Five numbers are outside the limits, and all are too low: E at 98, k 0.3: -25.2 %; at 171, k 0.2: -20.2 %, k 0.3: -38.6 %, k 0.7: -20.6 %; energy of shells 1 to 15 at 171: -21.0 %. I call them P1 to P5.

**The limits are not a set tolerance.** 20 % per point and 13 % on the energy are the values *recommended by* ADR 1182, question 1. The maintainer has not set a row (item 70 of the lead's list).

**The constant used now, 0.17, is Lilly's.** J. Meyers and P. Sagaut, "On the model coefficients for the standard and the variational multi-scale Smagorinsky model", J. Fluid Mech. 569 (2006) 287-319, doi 10.1017/S0022112006002850, open copy of KU Leuven (`https://lirias.kuleuven.be/retrieve/eb4ba42d-d644-4748-aa4b-05cf518941fa`, sha256 `d27b77d46d71d915ee19bedf514a03028d668a6627d1f1a1f6ac3306bac0ebec`), read pp. 287 to 299. P. 292, Eq. (2.8): with a sharp cut-off at pi/Delta, an endless inertial range and a Kolmogorov constant 1.5, the coefficient is (1/pi) (2/(3 x 1.5))^(3/4) = **0.173**. The same page lists values from the literature from 0.1 to 0.23. So the source confirms the present constant and does not by itself give a switch.

**But the same source says that this constant is too dissipative at a finite Reynolds number** and gives a replacement without a free parameter. P. 298, Eq. (2.29): `nu_t = sqrt(nu_Lilly^2 + nu^2) - nu`, with nu_Lilly from 0.173 and nu the molecular viscosity; pp. 297 to 298 say it is meant for any solver, and p. 298 that it is good for Delta/eta above 10. I read two more sources only in the search results (Lilly 1966, NCAR manuscript 281; Rozema et al. 2022); their servers did not give the files, and nothing here rests on them.

**Not blind.** ADR 1182 ran 32^3 without a model from random phases: at 171 its E(0.3) was *lower* than with the model (64 against 95), and energy piled up at high k. I expect the same here. I also expect (2.29) to change little: nu_t is about 1.2 cm2/s at the start against nu = 0.149, so (2.29) takes off about 12 %.

## Design

One new test file, `crates/rcfd-turb/tests/f1395_les_decay.rs`. No library source, no case key, no default changes. Case, data, seeds (207 to 214), shells and comparison points as in ADR 1486.

- **D1, one start for all.** For each seed the start of condition D is made once (random phases, 104 half steps with the spectrum held). Every switch that is not about the start decays from that same field, so the pairs differ in nothing else.
- **D2, budget.** With K the mean of u.u/2 over the cells, the work of the discrete viscous term is taken after every step from the face viscosities: `W = sum_f nu_f [ |u_n - u_o|^2 A/d + (u_n - u_o).((grad u)_f^T.S) ] / V`, face gradient from the cell gradients of Green and Gauss, and split into molecular (nu) and model (nu_f - nu). Integrated in time by the trapezoid rule. What is left of the loss of K, `K(0) - K(t) - (molecular + model)`, is the **scheme**: convection, pressure-velocity coupling with Rhie-Chow, time scheme. It can have either sign.
- **D3, budget by shell.** Every eighth step the viscous acceleration of the cells is transformed too; that gives the loss by viscosity and model of each shell. The rest of a shell's change is transfer to other shells, with the scheme's error in it.

| Condition | Mesh, box | What it switches | Pair |
|---|---|---|---|
| D | 64^3, L | nothing: D of ADR 1486 | - |
| M | 64^3, L | the viscosity law of (2.29) with 0.173, in the decay | D |
| N | 64^3, L | no subgrid model in the decay | D |
| Q | 64^3, L | QUICK for central convection | D |
| I | 64^3, L | central convection in the matrix (`central_implicit`, ADR 1471) | D |
| P | 64^3, L | no transient Rhie-Chow term (`ddt_correction` off) | D |
| R | 64^3, L | another preparation: 104 half steps of *free* decay from random phases, then the spectrum scaled to the data once | D |
| B | 32^3, L | nothing: B of ADR 1486 | - |
| X | 64^3, 2L | twice the box at the cell size of B, k0 = 0.05 cm-1 | B, not paired |

The box is tested on the coarse mesh because 128^3 cells for eight seeds do not fit the hosted machine's time. X has other modes than B, so its difference has the standard error sqrt(s_B^2/8 + s_X^2/8).

**The rule** is that of ADR 1486: a switch *acts* on P1 to P5 if the mean difference exceeds 2.365 standard errors; it *is a cause* if it acts towards the data; it *is enough* if the mean with it is inside the limit. For X the pair is B, whose own differences from the data are used.

**What each outcome would mean**

| Outcome | Meaning |
|---|---|
| M is a cause and enough for all five | the model without its low-Reynolds correction is the reason; propose (2.29) as an opt-in option |
| M is a cause, not enough | the model takes part; its share is the change M-D over the miss |
| N raises P1 to P4 | the model's direct drain of the large scales is a cause |
| N lowers or keeps P1 to P4 | the large scales lose their energy by resolved transfer, not to the model; no Smagorinsky constant can cure them |
| the scheme's share of the loss of K in D is above 10 % | the scheme or the coupling is a sink of its own; P and I say which part |
| Q acts away from the data | only that an upwind-biased scheme adds a sink, as expected; central is not the reason |
| I or P act towards the data | the deferred correction, or the Rhie-Chow term, takes part |
| R is a cause | holding the spectrum in the preparation makes a transfer stronger than that of a decaying flow; the developed start of ADR 1486 is then itself at fault |
| X is a cause | the box is too small for the large scales |
| none acts towards the data by more than half of the miss | the reason is outside these switches: the central scheme's dispersion (no other non-dissipative scheme exists here), the Smagorinsky form, or the unknown state of the experiment's flow at 42 |

## Checks

Release. Kinds by rule 14.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | a-d | condition D, seed 207 to 214, means of the twelve ratios against ADR 1486, addendum 1 | 1e-4 | the printed digits there | 5e-5 | 2 | code verification |
| S1 | a-e | every start: largest relative difference of the shell spectrum from the data, a NaN counting as infinite | 1e-12 | tolerances.md, "two routes" | 5e-15 | 200 | code verification |
| V1 | b | a shear wave (no convection, no pressure) on 32^3, 20 steps, constant viscosity, and with the Smagorinsky model: scheme's share of the loss of K | <= 1e-3 | tolerances.md, "closed form", continuum: the balance is exact but for the time integral | 1e-4 | 10 | code verification |
| V2 | b | start field, seed 207, 32^3: W from the faces against the sum over all modes of the shell budget | 1e-10 relative | tolerances.md, "two routes" 1e-8, tightened | 1e-13 | 1000 | code verification |
| V3 | a | (2.29): nu_t = 0 at nu_Lilly = 0; within 1e-12 of `sqrt(Q^2+1)-1` in units of nu at Q = 0.1, 1, 10; below nu_Lilly | 1e-12 | tolerances.md, "two routes" | 1e-16 | 1e4 | code verification |
| L1 | a | condition M, mean over the seeds, ten points | <= 0.20 | recommended by ADR 1182, question 1 | **0.35, a miss is expected** | - | validation |
| L2 | a | condition M, mean, energy at 98 and 171 | <= 0.13 | the same | **0.19, a miss is expected** | - | validation |
| N1 | b | (negative control) condition N, mean, at 171, k = 3.0: E over the data | >= 1.20 | ADR 1182, N1 | 3 | 2.5 | validation |
| Y | a-e | differences, standard errors and verdicts of every switch on P1 to P5; budget of D, M and N; budget by shell of D and N | none (reported) | - | - | - | solution verification |
| U | - | `git diff --stat` from the base names only new files | none | rule 3 | none | exact | unchanged default output |
| Z | - | fmt over all crates, clippy (this file), `docs_site`, `process_report.py --check`; every `*.mutation.patch` applies | pass | rule 7 | pass | exact | unchanged default output |

V1 to V3 and S1 on 32^3 are plain tests. The rest are ignored heavy records, run once, in two hosted jobs on a gate branch of my own that is deleted afterwards: D, M, N, Q; and D, I, P, R, B, X. A run stopped by a fault of the machine or by the time limit is started again unchanged, and that is said.

**Mutations**, committed: MU1 the model's part of W left out (V1); MU2 the transposed term left out of the face route only (V2); MU3 (2.29) without its last term, `- nu` (V3).

## Decision rule

**Done** if V1 to V3, S1, R1 and N1 are met, all conditions ran with eight seeds, every mutation is caught, *and* one switch is a cause and enough for all of P1 to P5. **Partial** otherwise, with what is excluded. L1 and L2 stay as ignored `*_known_miss` tests with their limits if missed.

## Not covered

Other subgrid models (WALE, dynamic). A tuned constant. A non-dissipative scheme of higher order, which the library does not have. 128^3. The box at the fine mesh. The preparation with model M.

## Open questions for the maintainer

None new. The tolerance row is with the maintainer already.
