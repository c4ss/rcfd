# ADR 1115: F-396 registration: the gap as it stands, clause by clause, and the flap-lag miss shown to be the slenderness of the clause, not the code

Status: **REGISTERED 2026-12-16, written before any code of F-396 and before any run of its checks.** What was done before
this text: reading (below) and the arithmetic of the section "Arithmetic", by hand from numbers that the records quote.
No test of this work is written and nothing was run but `python scripts/process_report.py --check` on the base (0
failures). Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f396-rotating-modes-gap.md` ([the brief](briefs/f396-rotating-modes-gap.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f396-rotating-modes-gap`, at the
brief's commit ed79c1f70 (`ed79c1f70e05d69b192ec6e3ed79a00903efbb80`), the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f396-rotating-modes-gap-scratch` (S below).

Size (agent): done; 0; 0; 2; 120000

## The item and the part

The acceptance of F-396 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. At zero speed the result has the bits of the modal analysis of F-383. Radial bar clamped on the axis, nu = 0, axial modes: (omega_n,0^2 - omega_n^2)/Omega^2 = 1 within 1e-3 for n = 1, 2 at a speed with centrifugal stress below 1e-4 E. Radial beam of square section clamped on the axis (slenderness 20): the first out-of-plane (flap) and in-plane (lag) frequencies satisfy omega_flap^2 - omega_lag^2 = Omega^2 within 1e-4 Omega^2 on a symmetric mesh; the stiffening (omega_flap^2 - omega_0^2)/Omega^2 equals at Omega = 0.2 omega_0 the Rayleigh quotient of the centrifugal tension with the mode at rest (1.19, recomputed in the registration) within 2 percent and stays between 1 and that value up to Omega = 5 omega_0. Campbell table: on a synthetic family omega^2 = omega_0^2 + S Omega^2 the crossings with orders 1 to 4 equal omega_0/sqrt(k^2 - S) within 1e-8, and on the beam within 1 percent; a flap and a lag mode of a rectangular section that cross are tracked without exchange (modal assurance above 0.9). A speed at which K_eff is not positive definite is reported as a loss of stiffness with the speed, never as a non-finite frequency.

Its gap: "The flap-lag identity misses its limit: 1.9e-3 against 1e-4 Omega^2 on the beam. On a solid it is 1 - 2 f_x, which
is met only in that restated form (1.1e-8). Coriolis coupling is neglected. Follow-ups F-498, F-499 and F-500 are open." The
brief's part: state clause by clause what is met today and by which test, and what is missed with its number; then show
from the element and the mesh whether the flap-lag miss is one the code can close by an opt-in formulation on which the
identity holds to 1e-4 as written, or one of the acceptance itself; do the first if it can be shown, and put the second to
the maintainer.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The entries of F-396, F-498, F-499
and F-500 in `docs/roadmap.json` (by a script). [ADR 0408](0408-f498-registration-flap-lag-identity-of-a-rotating-solid-beam.md)
in full (F-498: the derivation D1 of `1 - 2 f_x`, its checks and addendum). Of
[ADR 0403](0403-f396-registration-rotating-part-modes-and-campbell-table.md): "What F-396 asks" (lines 25 to 69, the clauses
a1 to a9 and the readings of a2 and a3), "Arithmetic" (lines 229 to 273), the table of checks, and addendum 1 with its
questions and roadmap entries (lines 337 to 432); it has no answers heading. Of
[ADR 0473](0473-f420-registration-stress-stiffening-of-beams-and-shells.md) (F-420): design point 4 (lines 112 to 127, the
spin softening of Beam2 and the identity `1 - f_rot`), its checks R1 to R4 and their results (lines 248 to 251, 345 to
348). `crates/rcfd-fem/tests/si_rotating_flap_lag.rs` in full; of `crates/rcfd-fem/tests/si_rotating.rs` the list of its
tests and `a3b_n1_flap_lag_diagnosis`; of `crates/rcfd-fem/tests/sa_geometric_struct.rs` the names of its rotating tests;
of `crates/rcfd-fem/src/rotating.rs` the module comment (lines 1 to 64), `spin_softening_mass` (lines 108 to 150) and
`RotatingPart::operator` (lines 460 to 475); of `crates/rcfd-fem/src/beam.rs` the module comment (lines 1 to 26),
`local_spin_softening_mass` (lines 786 to 810) and the lines that put `rho I` in the mass (292 to 315, 789, 836 to 839);
of `.github/workflows/gate.yml` the inputs and the test, summary and artifact steps; of `scripts/process_report.py` the
checks of a registration (lines 360 to 570). For the scope the lead added (D4): the lead's message of 2026-12-16; of
ADR 0484 its acceptance (line 20), check N1 (line 94) and question 1 (lines 176 to 184); of `crates/rcfd-fem/src/gyro.rs`
`rest_quotients` (lines 387 to 417); of `rotating.rs` `RotatingOptions` (lines 167 to 282) and `RotatingPart::modes` (lines
487 to 595); of `crates/rcfd-fem/src/modal.rs` `ModalResult`, `from_parts` and `frequency` (lines 102 to 147, 189 to 191);
of `docs/process/tolerances.md` the rows found by a search for rounding and bit identity (lines 15, 16, 26). F-415's probe
in its scratch folder was not opened; its numbers are the lead's. No source outside the repository is used: every formula below is derived here
or in a record of the repository at the place named.

## Clause by clause, today (from the records; the tests named are run again in the registered run, row C1)

| Clause (ADR 0403's letter) | State today | Test (file::name) and number |
| --- | --- | --- |
| a1 zero speed: the bits of the modal analysis | met | `si_rotating::a1_zero_speed_has_the_bits_of_the_modal_analysis`: identical by `to_bits` (ADR 0403 A1, A1b) |
| a2 radial bar: `(omega_n,0^2 - omega_n^2)/Omega^2 = 1` within 1e-3 | met in ADR 0403's reading only (the stiffening off: 1.92e-9, 1.80e-9); as written, with the full operator, **missed**: the ratio is `1 - Q_n,h` = -0.0725 (n = 1), because the centrifugal stress stiffens the axial motion by `Q_n = k_n^2 L^2/3 + 1/4` per `Omega^2` at any speed | `si_rotating::a2_radial_bar_axial_modes` (A2a to A2d), `si_rotating_flap_lag::b1_b2_b3_n4_radial_bar_clause` (F-498's restated clause: B1 1.9e-9, B2 3.1e-5, B3 1.1e-3, N4 -7.25e-2) |
| a3 flap-lag identity within `1e-4 Omega^2`, slenderness 20 | **missed**: 1.922e-3 (ADR 0403 A3); met only as F-498's `1 - 2 f_x` (1.12e-8) and `1` within `3 f_x` (1.92e-3 against 2.88e-3) | `si_rotating::a3_flap_lag_identity_known_miss` (ignored record), `si_rotating::a3b_n1_flap_lag_diagnosis`, `si_rotating_flap_lag::s1_s2_s3_n1_to_n3_flap_lag_identity_of_the_solid_beam` |
| a4 stiffening at `0.2 omega_0` against 1.193336 within 2 percent | met: 2.18e-3 | `si_rotating::a4_a5_stiffening_of_the_flap_mode` (A4, A4b, A4c) |
| a5 between 1 and that value up to `5 omega_0` | met: 1.0885 to 1.1907 | same test (A5) |
| a6 synthetic crossings within 1e-8 | met: 2.2e-16 | `si_rotating::a6_synthetic_family_crossings` |
| a7 the beam's crossings within 1 percent | met: 8.7e-6 | `si_rotating::a7_a10_beam_campbell_table` |
| a8 flap and lag tracked through their crossing, MAC above 0.9 | met: 0.999991 | `si_rotating::a8_n3_tracking_through_a_flap_lag_crossing` |
| a9 loss of stiffness with the speed, never a non-finite frequency | met | `si_rotating::a9_loss_of_stiffness_with_the_speed` (with `a11_refusals`) |
| the gap's "Coriolis neglected" (not a clause) | closed by F-499 (ADR 0411, done) | the whirl tests of ADR 0411 |

So of the acceptance as written two clauses are missed today: a3 (1.922e-3 against 1e-4) and a2 in its literal reading
(-0.0725 against 1 within 1e-3). Both were read and put to the maintainer in ADR 0403 (questions 1 and 2), and F-498 (done)
checks both in restated form; neither question has a dated answer in ADR 0403.

## Design: is the flap-lag miss the code's or the clause's?

### D1. The term is continuum physics of a beam with a rotating section, not discretisation

ADR 0408 D1 derives, for the operator `K + Omega^2 (K_sigma,1 - M_perp)` on a solid, `(lambda_flap - lambda_lag)/Omega^2 = 1 -
2 f_x` to first order in `Omega^2`, `f_x = r_g^2 int w'^2 / int w^2`, `r_g^2 = h^2/12`: the flap mode's section rotation
`u_x = -z w'` lies in the plane of rotation and is spin-softened (`-f_x`), and the lateral centrifugal stress `sigma_yy`
stiffens the lag mode's section rotation (`+f_x`). Both terms belong to the continuum: `f_x` is a ratio of integrals of the
mode shape and the section, with no element size in it. A mesh that converges converges to `2 f_x = 1.937e-3` at `L/h = 20`,
not to 0. So no refinement and no other solid element closes the clause at slenderness 20; the checks G1 to G3 show it on a
mesh refined twice in every direction.

### D2. On the element: Beam2 carries the same physics

ADR 0473 design point 4: on Beam2 (Timoshenko, with rotary inertia `rho I` in the consistent mass, `beam.rs` lines 292 to
315) the flap subspace has `M_perp` equal to its rotary mass, so `(omega_flap^2 - omega_lag^2)/Omega^2 = 1 - f_rot`; measured
on the F-396 beam as Beam2 at `L/b = 20`: identity 0.999039 (R4, `sa_geometric_struct::r4_r5_rotating_f396_beam`), i.e.
`|d - 1| = 9.6e-4`, also above 1e-4. On a slender Beam2 (`L/b = 2000`) the literal identity holds within 9.69e-8 (R1). The
only formulation on which the literal identity holds at slenderness 20 is the Euler-Bernoulli beam without rotary inertia
(`f_rot = 0`), ADR 0403 arithmetic 3's model. In rcfd that is an option of Beam2's mass and spin-softening mass, in
`crates/rcfd-fem/src/beam.rs` (`local_mass` lines 292 to 315, the terms `rho * section.i_z()` and `rho * section.i_y()` at
304 and 312; `local_spin_softening_mass` line 789; `local_coriolis` line 839): a file of F-420's agent (the brief's list of
work running at once), and a formulation that drops a term the physics has. By the brief, this work stops at that point and
reports the lines; it is option (b) of question 1. `rotating.rs` cannot give it alone: it builds `M` and `M_perp` of a beam
from those element routines.

### D3. The clause holds as written on a solid of larger slenderness

`f_x` scales as `(h/L)^2` (D1, the mode shape of a clamped-free beam is that of `x/L`). The clause as written (`|d - 1| <=
1e-4`) therefore holds on the same solid model, with no change of code, once `2 f_x < 1e-4`: `L/h > 20 sqrt(1.937e-3/1e-4) =
88.0`. At `L/h = 200`: `2 f_x = 1.937e-5`. Checks G4 to G6 run it. This is what shows the miss is the slenderness written in
the clause, not a defect of the operator: the same code meets the literal limit where the physics lets it.

### D4. The rest eigenvalues as the Rayleigh quotients of their own vectors (scope added by the lead, 2026-12-16)

The lead added this to the part before this registration was committed: F-415's agent (F-415, `gyro`) stopped at this file
and reported that F-415's zero-speed clause ("equal those of F-396 within 1e-10") is missed at 4.6e-10 on the ring and
1.0e-10 on the beam because F-396's rest eigenvalues differ from the Rayleigh quotients of their own vectors by up to 9e-10,
and that a tighter eigensolver tolerance does not close it. The lead took option (b) of question 1 of
[ADR 0484](0484-f554-registration-zero-speed-split-rayleigh-quotients.md) (a final Rayleigh-quotient update inside F-396),
made opt-in so that no default changes, as the recommendation on the maintainer's standing instruction of 2026-11-26. The
F-415 check itself is not this work's; it is issued after this branch.

Design (first principles: the Rayleigh quotient `rho(phi) = phi^T A phi / phi^T B phi` of an approximate eigenvector of the
symmetric pencil `(A, B)` has an error quadratic in the vector's error, against linear for an eigenvalue that the iteration
did not recompute from its last vector). A new field `RotatingOptions::rayleigh_eigenvalues: bool` (default false) with the
builder `RotatingOptions::rayleigh_eigenvalues(self, on: bool) -> RotatingOptions`. In `RotatingPart::modes(omega)`, when it
is on, every eigenvalue `lambda_i` of the result (on the zero-speed return of `modal_analysis` and on the return after
`lowest_eigenpairs` alike) is replaced by `phi_i^T K_eff phi_i / phi_i^T M phi_i` of its own expanded mode `phi_i`, with
`K_eff = self.operator(omega)` (at zero speed `K`, the matrix `gyro::rest_quotients` of ADR 0484 uses) and `M = self.mass()`,
in the same arithmetic as `rest_quotients` (matrix-vector product, then the sum of the products in order); the frequency is
recomputed from it by `modal::frequency`. The modes, residuals, iterations, shift and Sturm record are not touched, nor the
order of the modes (a degenerate pair may then be out of ascending order by the difference of its quotients, 1e-10
relative). On the elimination path the full vector is zero at the fixed equations and on the transformation path it is the
expansion `T q`, so the full quotient is the quotient of the reduced pencil that was solved. With the option off the code
path is the one of before, bit for bit; `campbell` takes the option through `modes`.

### D5. What this work writes

A new test file `crates/rcfd-fem/tests/si_rotating_flap_lag_gap_f396.rs` (test code, its set-ups copied from
`si_rotating_flap_lag.rs` with the mesh and the section as parameters), its committed mutation patch, the option of D4 in
`crates/rcfd-fem/src/rotating.rs` (the field, its builder, one private helper and its two calls in `modes`), this ADR and the
proposal `docs/roadmap/proposals/1115-F-396.json`. No existing test, golden or hash table is changed. `rotating.rs` is a
solver file shared by the rotating paths, so `baseline_hashes` applies (rule 3); it is run as part of the gate (row BH).

## Arithmetic (by hand, before any code)

1. `f_x` (ADR 0403 arithmetic 3): `(h^2/12)(4.6478/L^2)`; `L/h = 20`: 9.683e-4, `2 f_x = 1.937e-3`; `L/h = 200`: 9.683e-6,
   `2 f_x = 1.937e-5`.
2. The base mesh (`20 x 2 x 2` Hex20, ADR 0403 A3): `1 - d = 1.922e-3`, `(1 - d)/(2 x 9.683e-4) - 1 = -7.5e-3`; ADR 0408 S3:
   `f_x,h = 9.610e-4`, `f_x,h/9.683e-4 - 1 = -7.5e-3`. The refined mesh `40 x 4 x 4` resolves the section's shear and the
   root better; its `1 - d` is expected within that `7.5e-3` of the continuum value.
3. The slender solid (`L = 1`, `h = 0.005`, `200 x 2 x 2` Hex20, element `0.005 x 0.0025 x 0.0025`): `|d - 1|` expected
   `2 f_x,h ~ 1.92e-5`; ADR 0403 arithmetic 3 bounds the second-order remainder of the Euler-Bernoulli model at `0.2 omega_0`
   by `3e-5` (measured 1.1e-8 on the solid in ADR 0403 A3b): estimate at most `4.9e-5`, margin 2.0 on 1e-4.
4. Sizes: refined `40 x 4 x 4` Hex20: 1025 corner and 2640 edge nodes, about 11 000 unknowns; slender `200 x 2 x 2`: about
   6000 nodes, 18 000 unknowns; each `RotatingPart` is one static solve and two modal solves of 4 modes: seconds in release.

## Checks (limits fixed now)

`E = 2e11`, `rho = 7850`, `nu = 0`, axis `e_z`, origin 0, the modal options of ADR 0403 (4 modes, backward residual test,
tolerance 1e-12), clamped at `xmin`, `omega_0 = sqrt(lambda_1)` of the rest solve, `Omega = 0.2 omega_0`; flap the lowest of
the four modes with a `z` kinetic share above 0.5, lag the lowest with a `y` share above 0.5 (ADR 0408's set-up);
`d = (lambda_flap - lambda_lag)/Omega^2`, `f_x,h` the `x` kinetic share of the flap mode at the speed. Beam R: `hex_box([0,
-0.025, -0.025], [1, 0.05, 0.05], [40, 4, 4])` upgraded to Hex20 (`L/h = 20`, refined twice in each direction from ADR 0403's
F). Beam F: ADR 0403's `[20, 2, 2]`. Beam T: `hex_box([0, -0.0025, -0.0025], [1, 0.005, 0.005], [200, 2, 2])` upgraded to
Hex20 (`L/h = 200`).

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| G1 | R: `abs(d - 1)`, the clause as written on the refined mesh | `> 1e-4` (the miss persists) | F-396 acceptance (`1e-4 Omega^2`) | 1.93e-3 | 19 | solution verification |
| G2 | F and R: `abs((1 - d)/(2 x 9.683e-4) - 1)`, the deviation against its continuum value (D1, arithmetic 1) | `<= 5e-2` each | ADR 0408 S3 (5e-2 on the share against the beam-theory value) | 7.5e-3 (F), at most that (R) | 6.7 | solution verification |
| G3 | R: `abs(d - (1 - 2 f_x,h))` | `<= 1e-4` | F-498 acceptance (`1e-4`) | 1e-8 (ADR 0408 S1 on F) | 1e4 | solution verification |
| G4 | T: `abs(d - 1)`, the clause as written at slenderness 200 | `<= 1e-4` | F-396 acceptance (`1e-4 Omega^2`) | 1.9e-5, at most 4.9e-5 (arithmetic 3) | 2.0 | solution verification |
| G5 | T: `abs(d - (1 - 2 f_x,h))` | `<= 1e-4` | F-498 acceptance (`1e-4`) | 3e-5 at most | 3.3 | solution verification |
| G6 | T: `abs(f_x,h/9.683e-6 - 1)`, the `(h/L)^2` scaling of D3 | `<= 5e-2` | ADR 0408 S3 (5e-2) | 7.5e-3 | 6.7 | solution verification |
| NC1 | T with `spin_softening(false)`: `abs(d)` (G4 is not met by an operator without the softening; predicted `d = -f_x`) | `< 1e-3` | F-396 acceptance (`1e-4`, ten times: N1 of ADR 0403 used `1e-2` on F) | 1e-5 | 100 | solution verification |
| Q1 | F, option on, at 0 and at `0.2 omega_0`: `max_i abs(lambda_i/rho_i - 1)`, `rho_i = phi_i^T K_eff phi_i/phi_i^T M phi_i` computed in the test from `operator(omega)` and `mass()` | `<= 1e-12` | tolerance table row "same discrete problem by two routes" (`1e-12` where only rounding separates the two) | 0 (same arithmetic) | n/a | code verification |
| Q1b | F, option on, at 0: `max_i abs(lambda_i/quotient_i - 1)` against `RotatingPart::rest_quotients` (ADR 0484, the reference F-415 uses) | `<= 1e-12` | same row | 0 | n/a | code verification |
| Q2 | F, option off, at 0 and at `0.2 omega_0`: every field of the result (eigenvalues, frequencies, modes, residuals, iterations, shift, Sturm, unknowns) by `to_bits` equal to that of `RotatingOptions::new(4)` with the same modal options; and at 0 equal to `modal_analysis` | identical | rule 3; tolerance table row "bit-identity of default output" | identical | n/a | unchanged default output |
| Q3 | F, option on against off, at 0 and `0.2 omega_0`: modes, residuals, iterations, shift by `to_bits` identical, and `max_i abs(lambda_on/lambda_off - 1)` | identical; `<= 1e-8` | tolerance table row "same discrete problem by two routes" (`1e-8`) | identical; 1.4e-10 (ADR 0484 on the beam) | 70 | code verification |
| NC2 | the same `max_i abs(lambda_on/lambda_off - 1)` (the option changes something on F) | `> 0` | the tolerance table's rule for a negative control (a stated size the other way round) and ADR 0484's measured 1.4e-10 | 1.4e-10 | n/a | code verification |
| D1 | `git diff --name-only ed79c1f70 <head>` names only this ADR, the new test file, its patch, the proposal and `crates/rcfd-fem/src/rotating.rs`; in that file only the lines of D4; no existing test, golden or hash table | exactly those | rule 3 and the brief's list of owned files | those | n/a | unchanged default output |
| BH | `baseline_hashes` (rcfd-api) and the existing rotating tests (`si_rotating`, `si_rotating_flap_lag`, `sa_gyro*`) `ok` in the registered run's `test.log` | `ok` each | rule 3 | ok | n/a | unchanged default output |
| C1 | the tests named in the table "Clause by clause" (`si_rotating`: a1, a2, a3b, a4_a5, a6, a7_a10, a8, a9, a11; `si_rotating_flap_lag`: both; `sa_geometric_struct::r4_r5_rotating_f396_beam`) each `ok` in the registered run's `test.log` | `ok` each | the brief (state what is met today and by which test) | ok | n/a | code verification |
| RUN | the registered run: every test of this work (`si_rotating_flap_lag_gap_f396`: three tests) `ok` in its `test.log`, and its failed tests a subset of those of the base run 49646095945 (at c7260ba40); a failed test outside the base's is this work's miss until shown otherwise, with the evidence | as stated | the brief, task 4 | met | n/a | code verification |

The tests: `g1_g2_g3_refined_mesh_slenderness_20` (G1 to G3, with G2 on F) and `g4_g5_g6_nc1_solid_of_slenderness_200`
(G4 to G6, NC1) and `q1_q2_q3_nc2_rayleigh_eigenvalues` (Q1 to Q3, NC2, on beam F). Each prints every measured value and fails at the end if any row is missed (the `Checks` helper of ADR
0408). Both are run once locally (rule 7, CARGO_BUILD_JOBS=2, own target directory) before the gate, which is the
registered run; the local numbers are reported beside the gate's.

### Planned mutations (rule 16; each alone, on a `git archive` copy of the head in S, after the local run, each against the one test named)

| Id | Mutation (in `rotating.rs` of the copy) | Expected to be caught by |
| --- | --- | --- |
| MU1 | `spin_softening_mass` without the projection (`p = I` for solids): the flap's `z` motion is softened too, `d = -f_x` | G2, G3 (`g1_g2_g3_refined_mesh_slenderness_20`); G4, G5 (`g4_..._200`) |
| MU2 | `operator` without the stress stiffening (`s = 0` always): the lag loses its `+f_x`, `d = 1 - f_x` | G2 (0.5), G3 (9.6e-4) of `g1_g2_g3_refined_mesh_slenderness_20`; not G4 (`1e-5`) |
| MU3 | `operator` with `2 c M_perp`: `d = 2 - 3 f_x` | G4, G5 of `g4_g5_g6_nc1_solid_of_slenderness_200` |
| MU4 | the quotient of D4 taken with `K` (`self.k`) in place of `K_eff = operator(omega)` at every speed: right at 0, off by the `Omega^2` terms (several percent) at `0.2 omega_0` | Q1 (at `0.2 omega_0`) and Q3 of `q1_q2_q3_nc2_rayleigh_eigenvalues` |

MU2 is committed as `crates/rcfd-fem/tests/si_rotating_flap_lag_gap_f396.mutation.patch`, first line `# expect-fail: cargo
test --release -p rcfd-fem --test si_rotating_flap_lag_gap_f396 g1_g2_g3_refined_mesh_slenderness_20`.

## Decision rule

- **done** (for this part): G1 to G6, NC1, Q1 to Q3, NC2, D1, BH, C1 and RUN met in the registered run with no amendment
  (the defaults bit-identical by Q2 and BH), and MU1 to MU4 each caught by a test named for it.
- **partial**: otherwise. A missed row is recorded with its number as a miss; it is not tuned away, and no limit is changed.

Whatever this part's outcome, F-396 itself stays **partial** until the maintainer answers question 1 (a3) and question 2
(a2) below: the clauses a2 and a3 as written are missed on the operator and the slenderness they name, by physics (D1 to
D3), and this work changes no acceptance.

## What is not covered

- No Euler-Bernoulli option of Beam2 (D2: a file of another agent, and a question for the maintainer).
- One speed (`0.2 omega_0`), `nu = 0`, a square section, as in ADR 0403 and ADR 0408.
- The option of D4 on `RotatingPart::modes` only: not on `RotatingSector`, the whirl paths or `modal_analysis` itself; F-415's
  own zero-speed check with it is F-415's (issued on top of this branch).
- The literal radial-bar clause a2 is not re-examined beyond its state (it is put to the maintainer as question 2, as ADR
  0403 put it).

## Open questions for the maintainer

(Written now because they follow from the design; the addendum restates them with the results. Rule 6: they change the
scope of an acceptance, so none is taken on the standing instruction.)

1. **Clause a3 of F-396 (the flap-lag identity at slenderness 20).** On the solid (D1) and on Beam2 with rotary inertia
   (D2) the difference is `1 - 2 f_x` and `1 - f_rot` by the physics of the rotating section, about `1.9e-3` and `9.6e-4`;
   the literal `1e-4` holds on the solid from slenderness 88 (D3). Options: (a) read a3 as F-498 restated it (`1 - 2 f_x`
   within 1e-4 and `1` within `3 f_x`, met by `si_rotating_flap_lag`), so the clause is met; (b) add an opt-in
   Euler-Bernoulli Beam2 without rotary inertia (`beam.rs` lines 292 to 315, 789, 839; F-420's file) and check the literal
   identity on it at slenderness 20; (c) change the slenderness of the clause to 200 (met by G4 if it holds). Recommendation:
   (a): it is the identity of the operator the acceptance names, already checked and done as F-498; (b) adds a model that
   drops a physical term only to meet a sentence; (c) moves the check away from the fan blade's proportions.
2. **Clause a2 (the radial bar).** As written, with the full operator, the ratio is `1 - Q_n` (-0.0725), not 1. Options:
   (a) read it as F-498 restated it (the stiffening off: 1 within 1e-3; with it the slope `Q_n,h - 1` within 1e-3), met;
   (b) keep it literal, missed by physics. Recommendation: (a), ADR 0403's own recommendation of its question 2.

With (a) to both, F-396's acceptance is met by tests that exist and F-396 can be closed as done by the lead.

## Amendment 1 (2026-12-16): the registered gate run with eight shards

Written and committed before the registered run and before the code commit. The lead's message of 2026-12-16, on the
maintainer's instruction of that day ("use more shards to speed up the gates"): the one registered gate run is dispatched
with `-f shards=8` in place of the brief's `-f shards=4`, that is `gh workflow run gate.yml --ref
gate/f396-rotating-modes-gap -f os=windows-latest -f shards=8`. Nothing else changes: the same rows, limits, rule of row RUN
(the base run 49646095945 at c7260ba40, four shards, stays the base; failed tests are compared by name, which the shard
count does not change) and decision rule.

## Amendment 2 (2026-12-16): back to four shards, as the brief says

Written and committed before the registered run. The lead's later message of 2026-12-16, on the maintainer's later word of
that day ("keep four shards for the pending runs"), withdraws the message that amendment 1 records: the one registered gate
run is dispatched with `-f shards=4`, as the brief says. Amendment 1 is superseded; nothing else changes. Disclosed: a run
with eight shards had been dispatched on the head 309902687 (run 49815710346) when that message came; it was cancelled while
still queued, before any job had started a step (its `decide` job cancelled with no step run, the gate jobs never created),
so no test of it ran and it gave no result. It is not the registered run.

## Addendum 1: results (2026-12-16)

Commits after the registration (2b2c2dfb6): amendment 1 (aaf4b0ccc), the code and tests (e7df05985), the committed mutation
(309902687), amendment 2 (cbfb1e820). Shared solver file: `crates/rcfd-fem/src/rotating.rs`, new lines 207 to 210 (the field),
229 (its default), 287 to 291 (the builder), 507 (the zero-speed return) and 604 to 625 (the last return and the helper
`quotients`); nothing else in it changed. No public signature changed; one field and one builder added.

Local run (once, release, CARGO_BUILD_JOBS=2, own target directory; 3 passed in 8.2 s). The registered run is the gate run
49816258867 on cbfb1e820 (Windows, four shards): the three tests of this work are `ok` in its `test.log`, so every row below is
met there; the gate captures the output of a passing test, so the numbers are those of the local run on the same code.

| Id | Measured | Limit | Met |
| --- | --- | --- | --- |
| G1 R `abs(d - 1)` | 1.9218e-3 (`d = 0.9980781955`, `Omega = 51.1481` rad/s) | `> 1e-4` | yes |
| G2 F, R `abs((1 - d)/(2 x 9.683e-4) - 1)` | 7.5175e-3, 7.6399e-3 | `<= 5e-2` | yes |
| G3 R `abs(d - (1 - 2 f_x,h))` | 5.53e-10 (`f_x,h = 9.609020e-4`) | `<= 1e-4` | yes |
| G4 T `abs(d - 1)` | 2.3734e-5 (`d = 0.9999762659`, `Omega = 5.1231` rad/s) | `<= 1e-4` | yes |
| G5 T `abs(d - (1 - 2 f_x,h))` | 4.41e-6 | `<= 1e-4` | yes |
| G6 T `abs(f_x,h/9.683e-6 - 1)` | 2.20e-3 (`f_x,h = 9.661697e-6`) | `<= 5e-2` | yes |
| NC1 T, no softening, `abs(d)` | 2.70e-5 | `< 1e-3` | yes |
| Q1 at 0 and `0.2 omega_0` | 0, 0 | `<= 1e-12` | yes |
| Q1b against `rest_quotients` | 0 | `<= 1e-12` | yes |
| Q2 option off: default and `modal_analysis` by bits | identical | identical | yes |
| Q3 on against off: all but the values by bits; values | identical; 3.22e-10 (0), 1.87e-10 (`0.2 omega_0`) | identical; `<= 1e-8` | yes |
| NC2 the option changes the values | 3.22e-10 | `> 0` | yes |
| D1 files changed from ed79c1f70 | this ADR, the test, its patch, `rotating.rs` (the lines above), the proposal | those | yes |
| BH `baseline_hashes`, `si_rotating*`, `sa_gyro*` in the run | `ok`; none in the failed set | `ok` | yes |
| C1 the clause tests | each `ok` (`a3_flap_lag_identity_known_miss` ignored, as recorded) | `ok` | yes |
| RUN failed set against base 49646095945 | five failed: the base's four (`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`, `rcfd-workspace view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`, `feature_registry_f1112` and `feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`) and `rcfd-project/write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` | subset of the base's, or shown not this work's | yes, by the rule's "shown otherwise" (below) |

The one failure outside the base's set, shown not this work's: `rcfd-project` depends on `rcfd-core` alone (its
`Cargo.toml`), and this work changed only `rcfd-fem` and docs, so the binary links none of the changed code. The test is a
negative control of a race (ADR 0834 N3: readers must see a partial file of a plain write; this runner gave `full: 101,
partial: 0, absent: 1683`). It passed in the base run, and the gate's own attribution step in this same run re-ran it with
the outcome "ok (flaky)" (artifact `gate-attribution-...-shard-1`). No test was re-run by this work.

At rest the option puts the degenerate flap/lag pair out of ascending order (65410.37331788 above 65410.37331574), as D4
said it might.

Mutations (a `git archive` copy of 309902687 in S, `mutate.sh`, logs `MU*-*.log`, each against the test named):

| Id | Caught by |
| --- | --- |
| MU1 no projection | G2 (515.9), G3 (0.999) in `g1_g2_g3_...`; G4, G5 (1.0) in `g4_g5_g6_...` |
| MU2 no stiffening (committed) | G2 (0.503), G3 (9.63e-4) in `g1_g2_g3_refined_mesh_slenderness_20`; G1 stays met, as registered |
| MU3 `2 c M_perp` | G4 (0.99995), G5 in `g4_g5_g6_nc1_solid_of_slenderness_200` |
| MU4 quotient with `K` | Q1 and Q3 (4.54e-2) at `0.2 omega_0` in `q1_q2_q3_nc2_rayleigh_eigenvalues` |

fmt and clippy: `cargo fmt -p rcfd-fem --check` cannot start on this machine (Windows "The filename or extension is too long",
os error 206, the crate's file list); `rustfmt --edition 2021 --check` of the two Rust files touched: clean; the gate's fmt
step passed in every shard. `cargo clippy -p rcfd-fem --all-targets -- -D warnings`: clean.

Deviations: a run with eight shards (amendment 1) was dispatched and cancelled while still queued, before any step
(amendment 2); the registered run is 49816258867. Not run locally: `baseline_hashes` and the other existing tests (the gate ran
them).

Actual size: done; 0; 0; 2; about 150000 bytes read.

**Decision by the registered rule: done for this part.** Every row is met in the registered run with no amendment of a limit
or a check (the two amendments change only the shard count), the defaults are bit-identical (Q2, BH), and MU1 to MU4 are
caught. F-396 itself stays partial: clauses a3 and a2 as written are missed by the physics they name (D1 to D3) until the
maintainer answers the questions below.

## Open questions for the maintainer

1. **Clause a3 (flap-lag identity at slenderness 20).** Measured: the solid's deviation is mesh-converged at 1.92e-3 (G1, G2,
   `2 f_x` within 7.6e-3), Beam2's is 9.6e-4 (ADR 0473 R4), and the literal limit is met on the same solid at slenderness 200
   (G4, 2.4e-5). Options: (a) read a3 as F-498 restated it (`1 - 2 f_x` within 1e-4, met); (b) an opt-in Euler-Bernoulli Beam2
   without rotary inertia (`beam.rs` lines 292 to 315, 789, 839, F-420's file) checked literally; (c) the clause at
   slenderness 200. Recommendation: (a).
2. **Clause a2 (radial bar).** Options: (a) read it as F-498 restated it (met); (b) keep it literal, missed by physics
   (`1 - Q_1 = -0.0725`). Recommendation: (a).

## For the lead: roadmap entries

Proposed status for F-396: partial.

> ADR 1115, 2026-12-16, partial: the flap-lag miss is the slenderness of the clause, not the code: on the solid the deviation from 1 is mesh-converged at 1.92e-3 = 2 f_x (refined 40 x 4 x 4 Hex20, within 7.6e-3 of 2 f_x, relation 1 - 2 f_x within 5.5e-10), and at slenderness 200 the literal identity holds on the same code (2.4e-5 against 1e-4); RotatingOptions::rayleigh_eigenvalues (opt-in) reports each eigenvalue as the Rayleigh quotient of its own mode (equal to rest_quotients bit for bit, defaults bit-identical); four mutations caught; gate run 49816258867.

> Gap: Clauses a3 (flap-lag identity at slenderness 20, 1.92e-3 against 1e-4) and a2 (radial bar, 1 - Q_1 = -0.0725 against 1) are missed as written by the physics of the solid; both are met in F-498's restated form. Open: the maintainer's reading of both (ADR 1115 questions 1 and 2, recommendation: F-498's form).
