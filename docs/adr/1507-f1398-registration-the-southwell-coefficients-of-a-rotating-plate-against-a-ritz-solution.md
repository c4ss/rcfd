# ADR 1507: F-1398 registration: the Southwell coefficients of the rotating plate of NASA TP-2304 against an independent Ritz solution

Status: **REGISTERED 2026-12-24, written before any code of F-1398 and before any run of its checks.** Done before this text: the
reading below. The solver's values are known from [ADR 1490](1490-f1205-registration-a-measured-rotating-plate-from-nasa-tp-2304.md);
no Ritz value and no fit of Table II exists. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [the brief](briefs/f1398-rotating-plate.md);
rules: [agent-rules.md](../process/agent-rules.md), version 7. Branch `f1398-rotating-plate`, base B =
`eb8795799` (the merge of F-1205 into batch 20).

Size (agent): done; 0; 0; 1; 150000

## The item

The item is not in `docs/roadmap.json` at B. Its text is the lead's message, quoted in the brief, and the follow-up of ADR 1490:

> The coefficients of the first two torsion modes of a rotating cantilever plate from the solid solver agree with an independent solution (a published one that is read, or a Ritz solution written for the test) within a limit registered in the ADR before the run, so that the miss of 2T in ADR 1490 is assigned to the solver or to the measurement.

The lead adds bending (1B) and, as a registered row, a new fit of the source's Table II with its scatter. Clauses: **c1** an independent
solution with its own convergence shown; **c2** solver against it; **c3** the new fit; **c4** the assignment of the two misses.

## What was read

ADR 1490 with its addenda; NASA TP-2304 pp. 12 to 15 (as there). The equations of D1 are derived here from the energies. A
published numerical value: O. G. McGee, NASA TM-89906 (July 1987), NTRS 19870016952, "Finite Element Analysis of
Flexible, Rotating Blades", pp. 14 and 15 and Table XVIII (p. 31), read as images: frequencies of a flat cantilever plate of aspect ratio
3 at a setting angle of 90 degrees (in the plane of rotation) from five investigators A to E, at non-dimensional speeds 0, 2 and 6, for
1B, 1T, 2B, 3B and 1E. It has no 2T. Two things about it are not as printed or not said:

- p. 14 says the axis is at the root. The numbers do not fit that: 1B of A gives `(9.5^2 - 3.42^2)/36` = 2.18, and a beam with its root on the
  axis has about 1.2; 2.2 belongs to a root radius of 2/3 of the length, that of TP-2304. That radius is used here. **It is an inference.**
- Thickness ratio and Poisson ratio are not given with the table. 1/20 of the chord and 0.3 are assumed.

F-971 (partial): its open point is an extrapolation in slenderness for a beam; it does not touch this.

## Design

**D1. The Ritz solution** (test code; it uses no function of `rcfd-fem` or `rcfd-linalg`). First-order shear plate, `u = z psi_x`, `v = z psi_y`,
`w`, on `0 <= x <= L`, `-c/2 <= y <= c/2`, root at radius `R`, rotation about `z` (normal to the plate).

- Membrane stress at unit speed: plane stress, in-plane displacements `U, V` zero at the root, minimising the plane-stress strain energy less the work
  of the body force `rho ((R + x), y)`. Then `N = h sigma`.
- Bending: strain energy of bending with `D = E h^3/(12 (1 - nu^2))`; shear energy with `kappa G h`, `kappa = 5/6`; `Omega^2/2` times the integral of
  `N_ij w,i w,j + (h^2/12) N_ij (psi_x,i psi_x,j + psi_y,i psi_y,j)`; less the spin softening `Omega^2/2 (rho h^3/12)(psi_x^2 + psi_y^2)`; kinetic
  energy `rho h w^2 + (rho h^3/12)(psi_x^2 + psi_y^2)`. No Coriolis term, as in the solver.
- Basis: `x` times a Legendre polynomial in `x`, times a Legendre polynomial in `y`. Modes split by symmetry in `y` into bending and torsion.
  `I` terms in `x` and `J` terms of each parity in `y`, the same for the membrane problem. Gauss quadrature exact for the products.
- Eigenvalues by a Cholesky factorisation and subspace iteration written in the test.

**D2. `S`** as in ADR 1490 D3: the least-squares slope through the origin over the 13 speeds of Table II; plate, `nu` = 0.31, density and scale of
the modulus (1B at rest = 94.2 Hz) as there. **The solid's values:** those of the registered run of ADR 1490, 2.2191, 3.1742, 12.2026, 15.0758, and,
live in the test, those of the fast control's mesh of 24 x 8 x 1 cells.

**D3. The new fit of Table II.** For each mode, `S = sum (f^2 - f0^2) Omega^2 / sum Omega^4` over its rows. `f` is the engine order times the speed, as the
table's footnote says. Its band is the lowest and highest `S` with `f0` at the lowest and highest measured rest value and the speeds shifted
together by -0.25, 0 and 0.25 Hz (half a unit of the print), widened at both ends by the standard error of the fit from its residuals (at the
mean `f0`, no shift; one parameter). 2T has one row, so no standard error; both 1837 and the printed 1840 Hz are used.

## Checks (rule 14)

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | c1 | membrane force across the chord at `x = L/2` against `rho h c Omega^2 int (R + x) dx` from there to the tip | relative <= 1e-3 | tolerance table, closed form exact for the continuum | 1e-5 | 100 | code verification |
| C2 | c1 | change of `S` from `(I, J)` = (10, 4) to (14, 6): 1B; 1T, 2B, 2T | <= 0.005; <= 0.05 | half a unit of the last digit of TP-2304 Table III (row M1 of ADR 1490) | 0.001; 0.01 | 5 | solution verification |
| C3 | c1 | the Ritz frequencies `w L^2 sqrt(rho h/D)` of 1B, 1T, 2B, 3B at speeds 0, 2, 6 (`nu` = 0.3) | inside the range of investigators A to E of Table XVIII, widened by half a unit of its last digit | TM-89906 Table XVIII p. 31 | inside | 1 | solution verification |
| A1 to A4 | c2 | `S` of 1B, 1T, 2B, 2T: solid (registered run of ADR 1490) against Ritz | relative <= 5e-3 | tolerance table, agreement with a published value; the plate theory's own error is of order `(h/c)^2` = 2.5e-3 | 2e-3 | 2.5 | code verification |
| B1 to B4 | c2 | the same with the solid on 24 x 8 x 1 cells, live | relative <= 5e-3 | the same | 3e-3 | 1.7 | code verification |
| R1 to R4 | c2 | rest ratios 1T, 2B, 3B, 2T over 1B, Ritz against the converged diagnosis of ADR 1490 addendum 2 (6.0545, 6.2408, 17.5033, 19.0223) | relative <= 5e-3 | the same | 2e-3 | 2.5 | code verification |
| F1 to F4 | c3 | the Ritz `S` of 1B, 1T, 2B, 2T | inside the band of the new fit (D3) | TP-2304 Tables I to III, their print and scatter | 1B, 1T inside; 2B at the edge; 2T outside (one row alone gives about 23) | - | validation |
| D | - | files changed from B | this ADR, the brief, the test, its patch, the fragment and the page generated from it, the proposal; `si_rotating_measured_plate_f1205.rs` and ADR 1490 addendum 4 (the small job) | rule 3 | as stated | exact | unchanged default output |

**Reported without a limit:** the band of the new fit beside the source's stated `S`; `S` of a Ritz plate whose root is 0.1 in further out or in.

**The assignment (c4), fixed now.** For 1B and for 2T:

1. If rows C1 to C3 are met and A of that mode is missed: the solver is suspect, the item is partial and the next step is a diagnosis.
2. If they are met and A of that mode is met: the solver solves the ideal plate (clamped, homogeneous, nominal size) correctly and the miss is **not the
   solver's**. If F of that mode is met too, the source's raw resonances allow the computed value, and the miss belongs to its fit or its stated
   uncertainty. If F is missed, the miss lies between the real plate (clamp, dimensions) and the measurement, and this item cannot split those two.

**Decision.** Done if C1 to C3, A1 to A4, B1 to B4 and R1 to R4 are met. A missed F row does not prevent done, since it is a finding on the source; it is kept as
an ignored known-miss test. The limits of ADR 1490 do not change and its two misses stay on record whatever comes out here.

**Mutations**, on a copy with its own build folder: X1 the chordwise body force `y` left out of the membrane problem (committed as
`si_rotating_plate_ritz_f1398.mutation.patch`); X2 the root of the Ritz plate on the axis; X3 in `RotatingPart::operator` the geometric stiffness times
0.97. Each must fail a row of A, B or C that the real run meets.

## Addendum 1: results (2026-12-24)

**Registered run**, commit 9d855406b, 5.5 s, one run, no amendment. Ritz `(14, 6)`:

| | Ritz | Solid, registered run of ADR 1490 | difference | Solid 24 x 8 x 1, live | difference | TP-2304 stated | New fit of Table II (band) |
|---|---|---|---|---|---|---|---|
| 1B | 2.2185 | 2.2191 | 2.8e-4 | 2.2204 | 8.6e-4 | 2.16 +- 0.03 | 2.28 (2.162 to 2.424) |
| 1T | 3.1737 | 3.1742 | 1.8e-4 | 3.1769 | 1.0e-3 | 3.15 +- 0.1 | 3.08 (2.800 to 3.360) |
| 2B | 12.1993 | 12.2026 | 2.7e-4 | 12.2166 | 1.4e-3 | 12.3 +- 0.1 | 12.65 (12.092 to 13.150) |
| 2T | 15.0738 | 15.0758 | 1.3e-4 | 15.1190 | 3.0e-3 | 13.9 +- 0.1 | 22.0 (18.6 to 25.7), one row |

| Id | Limit | Measured | |
|---|---|---|---|
| C1 | 1e-3 | 8.9e-5 | met |
| C2 1B; 1T, 2B, 2T | 0.005; 0.05 | 0.0001; 0.0005, 0.00002, 0.0117 | met |
| C3, 12 rows | the published ranges | 11 inside; 1T at rest **20.775** against 20.875 to 21.25 | **one missed** |
| A1 to A4 | 5e-3 | 1.3e-4 to 2.8e-4 | met |
| B1 to B4 | 5e-3 | 8.6e-4 to 3.0e-3 | met |
| R1 to R4 | 5e-3 | 4.0e-4, 2.4e-4, 8.3e-4, 1.2e-5 | met |
| F1 to F3 | the band of the fit | inside | met |
| F4 2T | 18.6 to 25.7 | 15.07 | **missed** |

**The miss of C3** is 0.5 % below the lowest published value, at rest, where no centrifugal term acts. Diagnosis without a limit: at half the
assumed thickness the same solution gives 20.99, inside the range; 1T is the mode most sensitive to shear at the free edges. The table states
neither thickness nor Poisson ratio, so an assumption of this ADR is the likely cause, but that cannot be shown from the source. (The same try at a
fifth of the thickness did not converge in the test's own eigensolver.) The published rows at speed 6, where the centrifugal term matters, are all met:
1B 9.501 against 9.5, 9.49, 9.48 of A, B, C; 2B 29.86 against 29.8, 29.8, 29.6. There is no published value for 2T.

**What the misses of ADR 1490 are.** The rule for the assignment asks for C1 to C3 met, and one row of C3 is not, so it does not apply by its letter. The evidence:

- **Not the solver's.** Two methods without common code, a 3D solid and a shear plate, give the same four coefficients within 3e-4. The gap to the
  measured value is 2.7 % in 1B and 8.4 % in 2T, 90 and more times larger.
- **1B:** the source's raw resonances allow the computed 2.2185. The stated 2.16 lies just below the band that its own Table II gives. The miss
  belongs to the source's fit or its stated uncertainty. Its fit rests also on shaker points that it prints only as figures, so the
  fit itself is not reproduced here.
- **2T:** neither the stated 13.9 nor the one row of Table II (about 22) agrees with the ideal plate, nor do they agree with each other. The miss lies between
  the measurement and the real plate (clamp, dimensions); this item cannot split those two. A root radius 0.1 in smaller moves the coefficients only to 2.193,
  3.146, 12.056, 14.903 (0.1 in larger: 2.244, 3.201, 12.342, 15.245), so it does not explain 2T.

**Mutations**, on a copy with its own build folder, one run each: X1 (no chordwise body force; committed) fails A2, A4, B2, B4, F2; X2 (root of the Ritz plate on the
axis) fails A1 to A4, B1 to B4, C2, F1 to F3 (C2 because its other solution kept the true radius); X3 (geometric stiffness of the solver times 0.97) fails B1 to B4.
So the fast gate now notices a 3 % error of the centrifugal stiffness in all four modes, 1B and 2T included.

With X1 the 2T coefficient is 14.10, near the stated 13.9. That is no explanation: the same change takes 1T to 2.18, far from its measured 3.15.

**Size, actual:** partial; 0; 0; 1; 150000 (estimate).

**Decision by the registered rule: partial**, for the one row of C3. The two misses are ignored known-miss tests with their limits.

### Open questions for the maintainer

1. Is F-1398 done in spite of the missed row C3, 1T at rest? (a) Done: its purpose, the assignment, is answered, and the row compares with a table that does not state
   its thickness; (b) partial until a published case with stated thickness is found. Recommended: (a).

### For the lead: roadmap entries

> Status: partial.

> ADR 1507, 2026-12-24, partial by the letter of its rule: a Ritz solution of the rotating shear plate, written without the solver's code, gives the Southwell coefficients of the solid solver within 3e-4 (1B 2.2185, 1T 3.174, 2B 12.199, 2T 15.074), so the two misses of ADR 1490 against NASA TP-2304 are not the solver's.

> Gap: One published frequency of 12 is missed: 1T at rest 20.775 against 20.875 to 21.25 (TM-89906 Table XVIII, whose thickness is not stated; ignored known-miss record). The miss of 2T against TP-2304 (15.07 against 13.9 +- 0.1) lies outside the solver, but clamp, dimensions and measurement are not separated. No published value of 2T at speed was found.
