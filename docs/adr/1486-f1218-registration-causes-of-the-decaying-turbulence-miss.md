# ADR 1486: F-1218 registration: causes of the ADR 1182 miss of decaying isotropic turbulence

Status: **REGISTERED 2026-12-24, written before any code of F-1218 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1218-decaying-turbulence.md` ([the brief](briefs/f1218-decaying-turbulence.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1218-decaying-turbulence` at 0e824fa76 ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1218-scratch`.

Size (agent): partial; 0; 1; 1; 72985

## Acceptance, by clause

- **a** every limit not stated in the item is registered before the run;
- **b** one registered run separates the random-phase start, the seed (at least 4) and the 64^3 resolution as causes of the miss;
- **c** the shell spectra at tU0/M 98 and 171 at k <= 0.7 cm-1 are within the tolerance row for a measured spectrum *that the maintainer sets* (ADR 1182, question 1).

## What is known

**The miss** ([ADR 1182](1182-f207-registration-decaying-isotropic-turbulence-against-comte-bellot-corrsin.md), addendum 1): one seed (207), 32^3 cells, one step per unit of tU0/M. Three numbers missed: E(0.5 cm-1) at 98, +22.3 % (limit 20 %); E(0.3) at 171, -24.0 % (20 %); the energy of shells 1 to 15 at 98, +14.9 % (13 %). I call them Q1, Q2 and Q3.

**The row of clause c does not exist.** `docs/process/tolerances.md` has for a measured case "to be set by the maintainer per measured case", and I found no answer to question 1 of ADR 1182. I use the values that question recommends, 20 % per point and 13 % on the energy, taken there from AGARD AR-345 pp. 3 and 11. They are not the maintainer's row, so this item can only end partial until the row is set.

**Time scheme.** The run used BDF2 with central convection at a largest Courant number of 0.29. F-1380 (ADR 1471, branch `f1380-bdf2-central-growth`, not merged here) measured Q3 again with three outer iterations (+14.9 %), implicit Euler (+15.1 %) and implicit central convection (+13.4 %). Its growth is therefore not the cause of Q3. It gives no numbers for Q1 and Q2 that I know of. The time step itself is switched below.

**The dependency F-207 is partial.** Of its open points the decaying-turbulence miss and the missing row are this item. The channel, the subgrid variants and the case keys do not touch it. No earlier commit works on F-1218.

**What the literature says of the start.** AR-345 p. 12 (read by ADR 1182's author and again by me): a random-phase field "does not dissipate energy significantly until the velocity develops short term correlations"; the skewness of the velocity derivative is initially zero and grows quickly to a maximum in size. It recommends a start with developed correlations.

**Scatter to be expected.** The energy of a shell with n modes of a Gaussian solenoidal field has 2n degrees of freedom, so a relative standard deviation of 1/sqrt(n): 13, 10, 7, 5 and 4 % for shells 2, 3, 4, 5 and 7. The start fixes every shell's energy, so the scatter has to grow from zero during the decay. A single seed can thus miss 20 % at shell 3 by scatter only in part.

## Design

One new test file, `crates/rcfd-turb/tests/f1218_decaying_hit_causes.rs`. No library source, no case key, no default changes. Everything not named here is as in ADR 1182: box, data, shells, solver settings, Smagorinsky with 0.17, comparison points (shells 2, 3, 4, 5, 7).

- **D1, seeds.** 207 to 214, eight. The same seed gives the same phases in shells 1 to 15 on both meshes: the modes of the 32^3 list are drawn first, in ADR 1182's order, and the modes of shells 16 to 31 after them.
- **D2, prepared start.** From the random-phase field, P steps of the same LES. After each step the cell field is transformed; every mode is made normal to its wave vector; modes outside the shells are set to zero; every shell is scaled to the tU0/M = 42 data; the solver is started anew from that field with the last pressure. Only the phases and the distribution inside a shell can change. The decay then starts from this field exactly as in ADR 1182 (pressure zero, new solver). P is 52 units of tU0/M: two turnover times 1/sqrt(k^3 E) at the peak of the spectrum, k = 0.5 cm-1, which is 26 units.
- **D3, 64^3.** Half the cell size, half the filter width, half the time step, start spectrum in shells 1 to 31 instead of 1 to 15.
- **D4, one thread per seed**, several seeds at a time.

| Condition | Mesh | Start | Step (tU0/M) | What it switches |
|---|---|---|---|---|
| A | 32^3 | random phases | 1 | nothing: ADR 1182, eight seeds |
| B | 32^3 | prepared, P = 52 | 1 | the start |
| B2 | 32^3 | prepared, P = 104 | 1 | the length of the preparation, against B |
| T | 32^3 | random phases | 0.5 | the time step, which D3 also changes |
| C | 64^3 | random phases | 0.5 | the resolution |
| D | 64^3 | prepared, P = 52 | 0.5 | start and resolution: **the run compared with the data** |

**How a cause is decided.** For each Q the paired differences B-A, T-A and C-A over the eight seeds give a mean d and a standard error s. The switch *acts* on Q if |d| > 2.365 s (two-sided 95 % point of Student's distribution with 7 degrees of freedom, integrated in the scratch). It *is a cause of the miss* if it acts and moves the mean of A towards the data. It *is enough* if the mean with the switch is inside the limit and the mean of A is not. The *seed* is the cause of a missed Q if the mean of A is inside the limit. These are statements to be reported, whichever way they come out; they are not limits.

## Checks

Release. Kinds by rule 14.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | b | condition A, seed 207: the ten spectrum ratios and the two energy ratios against those printed in ADR 1182 | 1e-4 (one unit of the last printed digit) | ADR 1182, addendum 1 | 5e-5 | 2 | code verification |
| R2 | b | the same field after 20 steps: mean kinetic energy 308.8372 | 1e-4 | ADR 1182, F1 | 5e-5 | 2 | code verification |
| S1 | b | every start (A, B, C and D, seed 207): largest relative difference of the shell spectrum from the data | 1e-12 | tolerances.md, "two routes" | 4e-15 | 200 | code verification |
| S2 | b | the same: largest abs(m.u) / (abs(m) abs(u)) over the modes, at 32^3 | 1e-12 | the same row | 6e-15 | 200 | code verification |
| S3 | b | skewness of the velocity increment over one cell, mean of the three directions, seed 207, 32^3: random start | abs <= 0.10 | four standard deviations, 4 sqrt(6 / 10343): 31028 degrees of freedom over three directions | 0.02 | 4 | code verification |
| S4 | b | the same after the preparation: at most -0.10 | <= -0.10 | S3 the other way round | -0.3 | 3 | code verification |
| L1 | c | condition D, mean over the eight seeds: abs(E/E_data - 1) at each of the ten points | <= 0.20 | ADR 1182, C1 and question 1 | 0.15 | 1.3 | validation |
| L2 | c | condition D, mean over the eight seeds: energy of shells 1 to 15 at 98 and 171 | <= 0.13 | ADR 1182, C2 and question 1 | 0.08 | 1.6 | validation |
| X | b | d, s and the verdicts for Q1 to Q3 of B, T, C; D-C and D-B; standard deviation over the seeds of every condition; B2-B | none (reported) | - | - | - | solution verification |
| N1 | c | (negative control) condition A, seed 207, fails L1 and L2 | fails both | ADR 1182 | 0.2395; 0.1493 | 1.2; 1.15 | validation |
| U | - | `git diff --stat` from the base names no library source, existing test, golden or mutation patch | none | rule 3 | none | exact | unchanged default output |
| Q | - | fmt over all crates, clippy (rcfd-turb), `docs_site`, `process_report.py --check`; every `*.mutation.patch` applies | pass | rule 7 | pass | exact | unchanged default output |

R2, S1 to S4 are plain tests; R1, L1, L2, N1 and X are ignored heavy records, run once on a hosted gate branch of my own, which is deleted afterwards. If a run stops for want of time or by a fault of the machine it is started again unchanged, and that is said.

**Mutations**, committed: MU1 the preparation does not make the modes normal to m (S2); MU2 the preparation makes no steps (S4); MU3 at 64^3 the shells 16 to 31 stay empty (S1).

## Decision rule

The diagnosis (a, b) is done when R1, R2, S1 to S4 and N1 are met, all six conditions ran with all eight seeds, and every mutation is caught. Clause c is met when L1 and L2 are met *and* the maintainer has set a row that they satisfy. The item is **partial** until then. A miss of L1 or L2 stays as an ignored `*_known_miss` test with its limit.

## Not covered

Other subgrid models and constants. Convection schemes. Shells above 0.8 cm-1. A box of another size. 128^3. The data's own scatter beyond AR-345's statement. The phases of the experiment, which nobody knows: the prepared start has developed correlations, not the measured ones.

## Open questions for the maintainer

1. **The tolerance row for a measured spectrum** (ADR 1182, question 1, still open). (a) 20 % per compared point and 13 % on the resolved energy, from AR-345 pp. 3 and 11, for the mean over an ensemble. (b) Other values. Recommendation: (a), decided before anybody looks at the results here, if that is still possible.

## Amendment 1: S1 and S2 did not see a NaN (2026-12-24)

Written while the hosted run was going and before any of its numbers were read. No limit changes.

MU3, as first run, was **not caught**: an empty shell divides 0 by 0, and the largest value was taken with `f64::max`, which drops a NaN, so S1 read 0 and passed. S1 and S2 now count a value that is not a number as infinite. MU3 is run again against the corrected check; MU1 and MU2 were caught the first time (S2 0.896; S4 -0.0093).

The hosted run (51549162984, commit 7093ac6b9, which is bc4458088 with a temporary workflow file) uses the check as it was. It asserts that every velocity at the end is finite, which a start with a NaN cannot meet, and its spectra are printed, so it stays the registered run and is not repeated.
