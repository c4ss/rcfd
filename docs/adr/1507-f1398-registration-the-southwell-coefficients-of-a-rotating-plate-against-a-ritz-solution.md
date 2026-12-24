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
