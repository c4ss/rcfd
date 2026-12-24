# ADR 1504: F-972 registration: the Campbell table of the bladed hub at speed, one sector against the full rotor

Status: **REGISTERED 2026-12-24, written before any code of F-972 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f972-cyclic-campbell.md` ([the brief](briefs/f972-cyclic-campbell.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f972-cyclic-campbell` on a301e221b ("the base"), scratch folder `E:/projects/cfd/w49i-work/f972-scratch`.

Size (agent): done; 0; 2; 0; 190000

## The problem

[ADR 1118](1118-f406-registration-fan-rotor-campbell-bladed-hub-blade-passing.md) (F-406) took one clamped blade to speed and compared the bladed hub with its full rotor at rest only. The bladed hub at speed, with and without the Coriolis term, was not computed. The maintainer made it a headline item ([ADR 0779](0779-f875-registration-a-simulation-milestone-for-the-structure-and-vibration-of-a-fan-rotor.md), question 2, option (b)).

**Do the open points of F-406 touch this item?** F-406 is partial for one row, the response at a tenth of the first frequency (BP2): a forced response, not used here. Its control NC2 missed because the stiff hub hardly couples the blades. That does touch this item: the frequencies of one blade mode at the four indices lie close together, so a comparison of sorted lists alone would say little about the index. Row IX below answers it. The Coriolis term, neglected in F-406, is the second table here. That there is no measured blade stays open (F-1205).

## Design

No library code is planned. `RotatingSector` (F-500, [ADR 0407](0407-f500-registration-rotating-modes-of-a-cyclic-sector.md)) gives the table without the Coriolis term, its `whirl_campbell` (F-499, [ADR 0411](0411-f499-registration-coriolis-gyroscopic-whirl-modes.md)) the table with it. `WhirlSolver::Sparse` (F-506, [ADR 0427](0427-f506-registration-sparse-whirl-lanczos.md)) has no size limit. If a defect of the library shows, it is reported, and repaired only by an amendment.

**D1, the model.** The sector of ADR 1118 D3, copied into the new test: 7 sectors, a Hex8 hub ring held at its bore, the Tet10 blade tied to it, E 2.5e9 Pa, nu 0.38, density 1300 kg/m3. The heavy record uses F-406's coarse mesh: blade [12, 2, 8], hub [2, 12, 16]. The fast test uses blade [6, 1, 4], hub [1, 6, 8]. The full rotor is `full_rotor` of the sector with the same materials, bore and tie.

**D2, the equations.** Table A: (K + Omega^2 (K_s - M_p) - omega^2 M) phi = 0, K_s the stress stiffness of the centrifugal pre-stress at 1 rad/s and M_p the spin softening. Table B adds i omega G, G = 2 Omega C (ADR 0411 D1). The full rotor computes its own pre-stress.

**D3, speeds.** Heavy record: 0 to 4000 rpm in steps of 500 rpm, 9 speeds; 4000 rpm is the maximum of F-406. Fast test: 0, 2000 and 4000 rpm.

**D4, options.** Three modes per index, tolerance 1e-12, backward residual test, as in F-406; in table B `coriolis` on and the sparse solver.

**D5, what is compared.** As in F-406: at each speed the cut-off f_c is the smallest third sector frequency over the indices (in table B the lower of the two waves of a pair), and every sector frequency below f_c (1 - 1e-6) counts: once for k = 0; in table A twice for k = 1 to 3; in table B each wave once. The full rotor is solved for two modes more than that number n.

**D6, the index of a full mode.** With v_j the mode on sector j turned back by j 2 pi/7, the part of index m is c_m = 7^(-1/2) sum_j exp(-2 pi i j m/7) v_j; the shares |c_m|^2 / sum |v_j|^2 add up to 1 (Parseval). The share of diameter k is that of m = k and m = -k together. A full mode belongs to the diameter with the largest share. So each diameter has its own full list, compared with the sector's list of that index.

**D7, crossings.** Engine orders 1 to 7, by the library's `crossings` of each family. The list gives the nodal diameter (the index), track, order, speed, frequency and whether the order excites that diameter (order mod 7 is k or 7 - k, ADR 0407 D3). By hand: orders 1 to 7 excite the diameters 1, 2, 3, 3, 2, 1, 0. The comparison list comes from the full rotor: its frequencies of each diameter, sorted at each speed, joined over the speeds, with the same crossing formula.

## Checks

Rows with "A, B" hold for both tables. The fast test makes them on its mesh, the two ignored heavy tests (one per table) on the coarse mesh of F-406.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S0 | the sector | the blade root lies inside the hub sector and every root node is projected | as said | ADR 1118, HB0 | met | exact | code verification |
| A1 | sector against full rotor, table A | every speed: equal count below the cut-off; per diameter equal counts and the largest relative difference of the frequencies | equal; 1e-6 | acceptance | equal; 5e-10 (ADR 1118, HB1) | 2000 | code verification |
| B1 | the same, table B | as A1 | equal; 1e-6 | acceptance | equal; 1e-9 | 1000 | code verification |
| IX | every index | A, B: the smallest largest share of D6 over all full modes compared | >= 0.9 | first principles: above 0.5 the diameter is unique | 1 - 1e-6 | 1e5 in the remainder | code verification |
| R1 | bits at rest | sector eigenvalues of `RotatingSector` at speed 0, tables A and B, and of the first column of table A, against `modal_analysis_harmonic` called as F-406 calls it | bit for bit | acceptance | met | exact | unchanged default output |
| R2 | the sector is F-406's | heavy: f(k = 0), f(k = 1) and the cut-off at rest against 185.798880, 185.799444 and 1269.207986 Hz | 1e-6 Hz | the digits printed in ADR 1118, addendum 1 | 5e-7 (rounding) | 2 | code verification |
| L0 | from rest to the maximum | no loss of stiffness at any speed, and every track has a frequency at every speed | none | acceptance | met | exact | code verification |
| X1 | every crossing listed | A, B: the sector's list against the full rotor's list of D7, per diameter and order: count, speeds | equal; 1e-6 relative | acceptance, carried through the crossing formula | equal; 1e-9 | 1000 | code verification |
| X2 | nodal diameter | A, B: the flag "excites" against the hand list of D7 for every crossing | equal | first principles | met | exact | code verification |
| X3 | report | the sector solved at each listed crossing speed with an excited diameter: its frequency against order times speed | reported | interpolation error, no limit in the acceptance | A 1e-6, B 5e-4 | none (reported) | solution verification |
| N1 | negative control | the sector without spin softening against the full rotor with it, 4000 rpm, table A: largest difference | >= 1e-5 | ten times A1 | 1e-2 | 1000 | code verification |
| N2 | negative control | the sector without the Coriolis term against the full rotor with it, 4000 rpm, table B: largest difference | >= 1e-5 | ten times B1 | 1e-4 to 1e-2 | 10 | code verification |
| P1 | the page | `docs/structural-solver.md` names the test, both tables, the crossings and the limits below | present | the lead's brief | met | exact | code verification |

Arithmetic made beforehand: 4000 rpm is 418.88 rad/s, Omega^2 = 1.755e5; the first mode has omega^2 = 1.363e6. Leaving out the softening changes omega^2 by Omega^2 times the in-plane share of the mode, so f by up to 6 %. Coriolis couples different modes only (phi^T C phi = 0 for a real mode), so its effect is of second order: with coupling c and a second mode at about three times the frequency, about 0.03 c^2 in f. The index splits at rest are 3.0e-6 between k = 0 and k = 1 and 1.5e-5 over all indices (ADR 1118), above the limit 1e-6. So a wrong index is seen by A1 as well as by IX.

## Mutations

On a scratch copy, each against the fast test. M1 is committed as `crates/rcfd-api/tests/si_fan_rotor_speed_f972.mutation.patch`.

- M1: `RotatingSector::modes` uses the operator at rest: A1 must fail.
- M2: the whirl solve of a sector uses the harmonic rows of index k - 1 for k >= 2: B1 must fail.
- M3: `engine_order_excites` without the case e + k = N: X2 must fail.

## Heavy runs

Two, on a hosted gate branch of my own (Windows), one per table, each made once. Estimated from the 22 s of F-406's test at rest: A under half an hour, B one to two hours.

## Decision rule

Done if S0, A1, B1, IX, R1, R2, L0, X1, X2 and P1 hold in the fast test and in both heavy records. A missed N1 or N2 is recorded with its limit and does not change the acceptance, but is named in the note. Otherwise partial.

## Not covered

No measured blade, so nothing is validated (F-1205). The mesh is coarse; mesh convergence is not studied. The hub is tied, not meshed conformingly. No damping, no forced response, no mistuning, no bearing or shaft flexibility: the bore is held. The material is nominal.

## Amendment 1 (2026-12-24): row R2 compared with the wrong quantity

Written after the fast test and the first hosted run of both heavy records (run 51570717119), and committed before the corrected run.

In that run R2 missed in both records: 1.2692e-3 Hz against the limit 1e-6 Hz. Every other row was met. The cause is in this registration, not in the solver. R2 takes 1269.207986 Hz as the smallest third sector frequency f_c. The test of F-406 prints under the name "cut-off" the value f_c (1 - 1e-6) (`let cut = f_c * (1.0 - 1e-6)`), and ADR 1118 copied that. The run gave f_c = 1269.2092551507 Hz, and 1269.2092551507 (1 - 1e-6) = 1269.2079859 Hz, which rounds to the recorded number. The difference of 1.2692e-3 Hz is that factor.

**R2, corrected:** heavy: f(k = 0), f(k = 1) and f_c (1 - 1e-6) at rest against 185.798880, 185.799444 and 1269.207986 Hz; limit 1e-6 Hz as before; source as before; estimate 5e-7 by rounding. The outcome is known from the arithmetic above, so the corrected row is a check of the record, not a prediction.

The comparison as first registered stays as the ignored test `f406_cut_off_reference_known_miss`, with its limit. Both heavy records are run once more on the hosted runner with the corrected row, since a record that fails at its end is no record; the numbers of the first run are reported beside the second. No other row, limit or computation changes.

Heavy runs: three to four in place of two.
