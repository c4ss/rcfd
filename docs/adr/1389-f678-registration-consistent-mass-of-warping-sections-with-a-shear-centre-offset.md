# ADR 1389: F-678 registration: consistent mass of warping sections with a shear-centre offset

Status: **REGISTERED 2026-12-23, written before any code of F-678 and before any run of its checks.** The two existing test files that take a mass with an offset were run once on the unchanged base for the old values, and the new values were predicted with plain Python; both are disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f678-offset-section-mass.md` ([the brief](briefs/f678-offset-section-mass.md)) under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f678-offset-section-mass` at e9a48524f. Scratch folder `E:/projects/cfd/w49i-work/f678-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

[ADR 0597](0597-f673-registration-load-height-on-the-pre-stressed-modes-of-a-monosymmetric-warping-beam.md) missed its row M0: the lowest unloaded frequency of the monosymmetric I stood 5.2e-4 above the closed form at 16 elements, against a limit of 1e-4. Its amendment 1 names the cause. The stiffness interpolates the shear centre, the mass interpolates the centroid, and inside an element the two do not belong to the same motion.

**The maintainer's decision, 2026-11-18** (ADR 0597, "Answers of the maintainer"): the default change is approved; its registration lists the changed results case by case and the records it re-records. So this changes the default for sections with an offset. There is no switch back.

## Derivation

**Kinetic energy.** Local axes from the centroid `C`, shear centre `S = (y_0, z_0)`. The section turns in its plane by `phi` about `S`, whose displacements are `v_s`, `w_s`. A point `(y, z)` moves by `v = v_s - (z - z_0) phi`, `w = w_s + (y - y_0) phi`. At the centroid

    v_c = v_s + z_0 phi,    w_c = w_s - y_0 phi.                                             (1)

`int y dA = int z dA = 0`, so the energy per length splits into the translation of `C` and the rotation about it, and with the rotary terms of the bending rotations

    2 T = int rho [ A (u_t^2 + v_c,t^2 + w_c,t^2) + (I_y + I_z) phi_t^2 + I_y theta_y,t^2 + I_z theta_z,t^2 ] dx.   (2)

This is ADR 0597 D2 with both offsets. The warping inertia `rho C_w phi'^2` stays left out, as for every warping section here (ADR 0548 D4). In the unknowns of `S` the coupling is `rho A z_0 v_s phi - rho A y_0 w_s phi` and the polar term `rho (I_y + I_z + A (y_0^2 + z_0^2))`, the polar inertia about `S`. The same coupling, for one offset and without rotary inertia, is in Hashemi and Richard, *Computers and Structures* (2000), doi 10.1016/S0045-7949(00)00012-2, eqs. (1) and (2): `m w_tt - m x_a psi_tt` and `I_a psi_tt - m x_a w_tt`, `I_a` about the shear centre (read in the first author's copy, www.geocities.ws/sm_hashemi/CAS_paper.pdf; the axial force is not used here).

**Fields.** The stiffness of ADR 0553 D1 uses, with `xi = x/l`:

- `u` linear in `(u_0, u_1)`;
- `v_s`, `theta_z` from `q = (v_s0, theta_z0, v_s1, theta_z1)` by the exact Timoshenko functions `N_v`, `P_v` of ADR 0417 (shear parameter `12 E I_z/(k_y G A l^2)`), and `w_s`, `theta_y` in the other plane by `N_w`, `P_w`;
- `phi` by the cubic Hermite functions `H` of `(phi_0, chi_0, phi_1, chi_1)`.

At the nodes `v_s = v_c - z_0 phi`, `w_s = w_c + y_0 phi`. So over the 14 unknowns of the nodes, which are those of the centroid, the rows are

    v_s(xi)     = sum_a N_v,da (v_ca - z_0 phi_a) + N_v,ra theta_za        theta_z(xi) = sum_a P_v,da (v_ca - z_0 phi_a) + P_v,ra theta_za
    w_s(xi)     = sum_a N_w,da (w_ca + y_0 phi_a) + N_w,ra theta_ya        theta_y(xi) likewise with P_w
    v_c(xi)     = v_s(xi) + z_0 phi(xi)                                    w_c(xi) = w_s(xi) - y_0 phi(xi)          (3)

and the element matrix is (2) on the rows (3):

    M = int_0^l rho [ A (r_u r_u^T + r_vc r_vc^T + r_wc r_wc^T) + (I_y + I_z) r_phi r_phi^T + I_y r_ty r_ty^T + I_z r_tz r_tz^T ] dx.   (4)

Every product has degree 6 at most, so the four-point Gauss rule is exact.

**What the old mass did.** It used `N_v` on `(v_c, theta_z)`. The slope of the centroid line at a node is `v_s' + z_0 chi`, but `theta_z` is about `v_s'`: the slopes `z_0 chi` were lost. (1) held at the nodes only, an error of order `l^2`. The rotary terms had the same fault.

**Properties that follow.**

- *Symmetric* by the form of (4), to the bit when each product is formed once per pair.
- *Positive definite* for `rho, A, I_y, I_z > 0`: `T = 0` needs `phi = 0`, so its four unknowns are 0, then `v_s = v_c = 0` and `theta_z = 0`, the other plane and `u` likewise.
- *Exact for a rigid motion.* A translation, a turn about `x`, `y` or `z` is in the span of (3) (`v_s = theta_z x` with `theta_z` constant is an exact Timoshenko solution). So `R^T M R` is the closed 6 x 6 matrix: mass `rho A l`, centre of mass on the centroid line at `l/2`, polar inertia about the shear-centre line `rho l (I_y + I_z + A (y_0^2 + z_0^2))`, and about the other axes `rho (A l^3/3 + I l)` from node 0. The old mass has this too; the row does not tell old from new.
- *Frame.* (4) is local and goes to the global axes by the congruence of the stiffness. Turning the beam, or swapping its nodes (`e_1, e_3` change sign, `S` becomes `(y_0, -z_0)`), changes nothing.
- *No offset:* (3) is the old set of rows. The code then makes the old call, so the bits stay.

**Order.** The part that carries the coupling is now of order 4. What remains is the shear strain, constant in an element by construction: the lost energy is `V'^2 l^2/(12 k G A)` per length, a formal order of 2 with a small constant. Estimate at 16 elements in `omega`: `(k l)^2/12 = 3.2e-3` times the shear share `3.5e-3` times about 0.6 for the bending share, halved: 3.4e-6, plus 7e-7 of order 4 (ADR 0597). The model below gives 4.2e-6. So a new error about 120 times smaller at 16 elements, and an observed order that falls to 2 from above.

## Design

- `beam_warping::section_local_mass(length, section, material, ws)`, public, the companion of `section_local_stiffness`: without an offset the call `local_mass(length, section, material)`, with one the matrix (4).
- `mass_aug`, the only place where the library builds the mass of a warping model, calls it.
- `local_mass` and `element_mass` keep their arguments and bits. They know no shear centre; their text says so.
- No option. No other file of the library changes except that `beam::field_rows` becomes visible in the crate.

## Every use of this mass

| Path | Takes the mass of an offset section? |
|---|---|
| `modal_analysis`, `prestressed_modes` | **yes**, through `modes_impl` |
| `WarpingHarmonic`, without and with pre-stress | **yes**, through `reduced_dynamic` |
| `WarpingTransient`, without and with pre-stress | **yes**, through `reduced_dynamic`; Rayleigh `alpha M` too |
| `solve_static`, `matrices`, `buckling_factors`, `buckling_factors_with`, `negative_eigenvalues`, `load_vector`, the pre-stress | no, no mass in them |
| cyclic sectors, linear constraints, rigid sets | cannot: `entry_checks` refuses the transformation path (RF4) |
| rotating frame, Coriolis, whirl, gyroscopic terms | cannot: these paths build the twelve-unknown beam and never read a `Warping` |
| component mode synthesis, damped and random paths, mode superposition | cannot: none reads a `Warping` |
| cases from files, `rcfd-api`, CLI, MCP, Python, Studio | cannot: `beam_warping` is used in `rcfd-fem` only, and the case key is F-625, open |

**Stored results.** `rcfd-fem` writes no file. One object can outlive a program: `TransientState::to_bytes` (magic `RCFDTRS1`), which a user can take from `WarpingTransient::integrator()`. It holds the number of unknowns, the time, the step, the method and `u`, `v`, `a`, **and nothing of the model**: no hash of the stiffness, the mass or the settings. A state saved with the old mass therefore loads into the new one without a word, as a state of any other model with the same number of unknowns does today. `WarpingModalResult` and the responses carry no mark of the mass either. This item does not change the format (every transient uses it); it is written in the documentation and reported to the lead.

## Results that change

Old: the unchanged base, measured here (`base.log`, `base673.log`). New: predicted by `arith.py`, `prestress.py`, `pred.py`, `pred2.py`, which re-type the element from (3) and the second-order terms of ADR 0508 and 0553 in numpy, without rcfd code. With the *old* mass these scripts give the measured old eigenvalues to 1e-10, so the predictions should hold to 1e-8.

**The files.** Of all tests, those that take a mass with an offset are `sa_beam_warping_f627.rs` (V1) and `sa_beam_warping_f673.rs`. The other users of `monosymmetric_i` (f643, f663, f663_bits, ltb16_f850, f650, f642) buckle or solve statically and stay.

| Test, quantity | Old | New (predicted) | Its limit |
|---|---|---|---|
| f627 `v1`, lowest `omega^2` | 2.335870109196e4 | 2.333453717661e4 | |
| f627 V1 lowest against its Euler-Bernoulli value | 1.664e-3 | **2.696e-3** | 1e-2 |
| f627 `v1`, second `omega^2` | 7.176533509050e4 | 7.182275708795e4 | |
| f627 V1 second | 3.049e-3 | 2.251e-3 | 1e-2 |
| f673 `omega_0^2`, 16 elements | 2.335870109197e4 | 2.333453717677e4 | |
| f673 M0 (ignored record) | 5.219e-4 | 4.25e-6 | 1e-4 |
| f673 `omega_0^2`, 32 | 2.334038932665e4 | 2.333438206490e4 | |
| f673 `omega_0^2`, 64 | 2.333585151451e4 | 2.333434933380e4 | |
| f673 DM-1 `e_32/e_16` | 0.2484 | 0.217 | 0.15 to 0.35 |
| f673 DM-2 `e_64/e_32` | 0.2500 | 0.240 | 0.15 to 0.35 |
| f673 DM-3 | 3.24e-5 | 2.2e-7 | 1e-4 |
| f673 A-S, `omega` | 166.421467238 | 166.490009392 | |
| f673 A-S / C / F, error | 2.264e-3 / 2.263e-3 / 2.259e-3 | 1.853e-3 / 1.864e-3 / 1.852e-3 | 1e-2 |
| f673 A-C, `omega` | 160.989079494 | 161.053479098 | |
| f673 A-F, `omega` | 168.502381071 | 168.571223066 | |
| f673 S-S / C / F, shape | 1.98e-4 / 8.51e-4 / 3.84e-4 | **2.93e-3 / 2.51e-3 / 3.11e-3** | 3e-2 |
| f673 N3, C/S and F/S | 8.0e-7, 4.9e-6 | 1.10e-5, 1.6e-6 | 2e-3 |
| f673 N1-C, N1-F | 5.456e-2, 5.92e-3 | 5.407e-2, 6.27e-3 | above 2e-2, 4e-3 |
| f673 N4, coupling dropped | 0.2717 / 0.2408 / 0.2829 | 0.2722 / 0.2413 / 0.2835 | above 0.1 |
| f673 N4, mass at the shear centre | 0.2329 / 0.2112 / 0.2403 | 0.2334 / 0.2117 / 0.2408 | above 0.1 |
| f673 Y-S / C / F | 8.286e-4 / 8.562e-4 / 8.069e-4 | 8.305e-4 / 8.581e-4 / 8.087e-4 | 1e-2 |
| f673 Z | below 1e-12 | below 1e-12, a zero of the stiffness | 1e-2 |
| f673 B1 | bits of two runs equal | equal (both move) | equal |

The two in bold move away from their references. Those are Euler-Bernoulli and the model is shear-flexible: the true difference is 2.2e-3 in `omega^2` (ADR 0597 D5), and the old mass error hid part of it.

**Records re-recorded: none.** No existing test holds a mass with an offset as a digest or a literal of its own; they compare with closed forms inside limits that the new values keep. So no existing test file is edited. The ignored record `m0_unloaded_coupled_mass_known_miss` will meet its limit if it is run; it stays as it is, and row M0 below takes its place. `docs/reference-data.md` gets a new fragment with the new values, the old rows stay as history.

What a user sees beyond these: frequencies of a coupled mode with 16 elements over the span move by up to about 5e-4 (0.05 %), four times as much at 8 elements and 16 times at 4; static and buckling results do not move. A response near a resonance moves more: at 0.9 of the first frequency, 16 elements, 4e-3 to 5e-3.

## Checks

`crates/rcfd-fem/tests/sa_beam_warping_mass_f678.rs`. The section is that of ADR 0553, steel, `L = 3`; "two offsets" is the same with `y_0 = 0.03` as well and no Wagner coefficients. "Table" is [the tolerance table](../process/tolerances.md). The test has its own element (3), (4) with an eight-point rule, for the rows that name it.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| **M0** lowest unloaded `omega`, forks, 16 elements, against `omega_T = 152.755814868645` of ADR 0597 D5 | `<= 1e-4` | acceptance | 4.25e-6 | 23 | code verification |
| **A** the three pre-stressed `omega` against 166.799139498357, 161.354294924654, 168.883949617271 | `<= 1e-2` | acceptance | 1.86e-3 | 5 | code verification |
| M2 two offsets, forks, 16 elements: the lowest two `omega` against the closed 5 x 5 form (first sine; `omega^2 = 2.28723722481e4`, `6.40375122619e4`) | `<= 1e-4` | acceptance, same limit | 4.1e-6, 4.5e-6 | 22 | code verification |
| O order of the error of M0 between 8, 16, 32 and 64 elements | `>= 1.9` each | table, formal order 2 less 0.1 | 2.60, 2.20, 2.06 | | solution verification |
| V the predicted `omega^2` and `omega` in the table above: V1 lowest and second (f627's model), 16, 32, 64 elements, A-S, A-C, A-F | `<= 1e-8` relative each | table, same discrete problem by two routes | 1e-10 | 100 | code verification |
| E `section_local_mass` against the test's own (4): `l` 0.1, 0.7, 3; offsets `(0, z_0)`, `(0.03, 0)`, `(0.03, z_0)`, `(-0.05, -0.1)`; largest entry difference, each entry divided by `sqrt(M_ii M_jj)` | `<= 1e-12` | table, only rounding | 1e-15 | 1000 | code verification |
| R rigid motions: `R^T M R` against the closed 6 x 6, entries scaled by `rho A l` and `l` per rotation, the cases of E | `<= 1e-12` | table, only rounding | 1e-15 | 1000 | code verification |
| P the cases of E, and offsets `(0, 1)`, `(-1, 2)` with `l` 0.01 to 30: symmetric; least pivot of the Cholesky factor of the matrix scaled to a unit diagonal | bits equal; `> 0` | derivation above | equal; 1.8e-4 | | code verification |
| F two offsets, cantilever of 8 elements: along `x`; along `(1, 2, 2)/3` with the frame turned; nodes numbered backwards with `S = (y_0, -z_0)`; the lowest three `omega^2` against 3.572683186659e3, 1.421734541636e4, 3.399250662330e4 | `<= 1e-8` each | table, two routes | 1e-10 | 100 | code verification |
| H `WarpingHarmonic`, forks, 16 elements, force at node 5 and moment at node 8, `0.9 omega_T`: response against a dense solve with the test's own mass | `<= 1e-8` relative | table, two routes | 1e-11 | 1000 | code verification |
| HP the pre-stressed `WarpingHarmonic` (case S): the zero of the reciprocal response between `(1 -+ 1e-4) omega` of A-S, by a secant in `omega^2` | `<= 1e-6` of 166.490009392 | table, closed form | 1e-8 | 100 | code verification |
| T `WarpingTransient` from mode 1 at rest, 200 steps of `T/40`: against `cos(n theta)`, `tan(theta/2) = omega dt/2` (average acceleration, exact), `omega^2 = 2.333453717677e4` | `<= 1e-8` of the largest entry | table, two routes | 1e-10 | 100 | code verification |
| TP the same with the pre-stress of case S and its mode, `omega = 166.490009391631` | `<= 1e-8` of the largest entry | table, two routes | 1e-9 | 10 | code verification |
| B0 without an offset: `section_local_mass` has the bits of `local_mass`; the files `sa_beam_warping_f598_bits`, `_f626_bits`, `_f635_bits`, `_f661_bits`, `_f663_bits`, `_f667_bits` pass unedited | bits equal | acceptance; table | equal | exact | unchanged default output |
| B1 all other test files that use `beam_warping` (f598, f626, f627, f635, f643, f661, f663, f667, f668, f670, f673, hb_f850, ltb16_f850, f650, f642, `sa_hyper_structures_open_paths_adr0847`) pass unedited, the moved values as listed | pass; moved values within the last digit shown | the maintainer's decision | as listed | | unchanged default output |
| N negative control: the test's assembly with `local_mass`, the old mass, in M0 | `> 1e-4` | control of M0 | 5.2e-4 | | code verification |
| `baseline_hashes` | unchanged | rule 3 | no path to it | exact | unchanged default output |

**Mutations**, each a committed patch, each with the row that must fail:

| id | mutation | row |
|---|---|---|
| MU1 | the old mass for every section | M0 |
| MU2 | `z_0` with the wrong sign in `v_c = v_s + z_0 phi` (the unloaded forks cannot see it: M0 is even in `z_0`) | A |
| MU3 | the node values of `phi` left out of `v_s` | R |
| MU4 | `y_0` left out of `w_c` | M2 |
| MU5 | the rotary rows taken on the centroid unknowns, as before | E |
| MU6 | the harmonic and transient paths keep the old mass | H; T |

## Decision rule

**Done** if every row is met. **Partial** if a row other than M0, A, B0, B1 is missed, with the row named. **Todo** if M0, A, B0 or B1 is missed. If an existing test fails or `baseline_hashes` moves, nothing is edited: the file, line and text go to the lead.

## Not covered

Warping inertia; the case key (F-625); load height on the harmonic and transient paths of this section. The **axial-force part of the geometric stiffness** has the same fault as the old mass: ADR 0553 D2 keeps it "in centroid unknowns", so it takes `theta_z` for the slope of the centroid line. That changes buckling factors of offset columns, which the maintainer's decision does not name. It is left and reported.

## Open questions for the maintainer

None.

## Addendum 1 (2026-12-23): results

Local, Windows, release, 2 threads. Commits: b1f4c1014 (this registration), then the code and the tests, then one run of each row. Nothing above is changed, no limit was moved, no set-up had to be corrected.

| Id | Limit | Measured | Met |
|---|---|---|---|
| **M0** | 1e-4 | **4.247e-6** (`omega_0^2 = 2.333453717736e4`; before 5.219e-4) | yes |
| **A**-S / C / F | 1e-2 | **1.853e-3 / 1.864e-3 / 1.852e-3** (before 2.264e-3 / 2.263e-3 / 2.259e-3) | yes |
| M2 | 1e-4 | 4.10e-6, 4.45e-6 | yes |
| O, 8 to 16, 16 to 32, 32 to 64 | at least 1.9 | 2.604, 2.202, 2.055 (errors 2.58e-5, 4.25e-6, 9.23e-7, 2.22e-7) | yes |
| V | 1e-8 | 4.2e-10 at the most, over eight values | yes |
| E | 1e-12 | 1.33e-15 | yes |
| R | 1e-12 | 2.98e-16 | yes |
| P | bits; above 0 | symmetric to the bit; 1.81e-4 | yes |
| F, three set-ups, three modes | 1e-8 | 1.23e-11 at the most | yes |
| H | 1e-8 | 2.45e-12 | yes |
| HP | 1e-6 | 2.29e-9, the reciprocal changes sign | yes |
| T | 1e-8 | 2.48e-11 | yes |
| TP | 1e-8 | 5.44e-12 | yes |
| B0 | bits | equal; the six `_bits` files pass unedited | yes |
| B1 | pass, values as listed | all pass unedited; every moved value as in the table, to the last digit shown | yes |
| N | above 1e-4 | 5.219e-4 | yes |
| `baseline_hashes` | unchanged | 3 passed, 1 ignored (as before), nothing moved | yes |

**Moved results.** The table "Results that change" holds as predicted. Measured new values: V1 2.333453717735e4 and 7.182275708828e4; `omega_0^2` at 32 and 64 elements 2.333438206361e4 and 2.333434934362e4; DM-1 0.2174, DM-2 0.2406, DM-3 2.22e-7; A 166.490009392, 161.053479095, 168.571223065. **No record was re-recorded and no existing test file was edited.** The ignored record `m0_unloaded_coupled_mass_known_miss` meets its limit when it is run (4.247e-6).

**One sentence above is too narrow.** "Up to about 5e-4 with 16 elements over the span" holds for the first pair of modes. What counts is the number of elements per half-wave: the third lateral-torsional value of V1, two half-waves, went from 2.348774647e5 to 2.335202912e5, 2.9e-3 in frequency. The documentation says it that way.

**Mutations**, each on a `git archive` copy with its own target folder; the unmutated copy passes. Six of six caught by the row registered for them:

| Id | Patch beside the test | Registered row | Also |
|---|---|---|---|
| MU1 | `sa_beam_warping_mass_f678.mutation.patch` | M0 | A (V), M2, O, E, P (the old matrix is not symmetric to the bit), F, H, HP, T, TP |
| MU2 | `..._coupling_sign` | A (0.32 to 0.36) | E, R, H, HP, TP; not M0, as registered |
| MU3 | `..._no_node_shift` | R | all but B0, N, P |
| MU4 | `..._no_y_offset` | M2 (1.0e-2, 5.9e-2) | E, R, F |
| MU5 | `..._rotary_on_centroid` | E (7.7e-2) | A (V), M2, O, F, H, HP, T, TP |
| MU6 | `..._dynamic_paths` | H (5.1e-3), T (4.5e-4) | HP, TP |

**Other runs.** `rcfd-fem --lib` 17 passed, 1 ignored. `cargo clippy -p rcfd-fem --all-targets -- -D warnings`: one complaint about a type in the new test, corrected without a change of a value, then clean, and the 14 tests again pass. `scripts/fmt_check.py` over all crates: clean. `docs_site`: 2 passed. Every tracked mutation patch still applies. Not run: the rest of the `rcfd-fem` tests and the workspace.

**Left as they are, for the lead**

- *Saved states.* A `TransientState` made with the old mass is accepted by the new one, see "Stored results". Nothing in the repository saves one for a warping beam. The documentation tells users to start such a run again. A mark of the model in the file would touch every transient and is not done here.
- *Axial force.* The fault named under "Not covered" is of the same size: a numpy model of the fork-supported column (`axial.py`, made after the runs) gives the library's present load, 607505.8 N, which is 1.35e-3 below the coupled closed form with shear flexibility (608325.7 N) at 16 elements, and 8.5e-6 with the consistent slope. Proposed as a follow-up; it changes buckling results, so it needs the maintainer.

Size (actual): done; 0 further registrations; 0 heavy runs; 0 questions; the bytes read were not measured.

**Decision by the rule: done.** Every row is met.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1389, 2026-12-23, done: the mass of a warping element with a shear-centre offset is built on the fields of its stiffness (v_c = v_s + z_0 phi, w_c = w_s - y_0 phi inside the element), by default, on the maintainer's approval of 2026-11-18. The lowest unloaded frequency of the fork-supported monosymmetric I of ADR 0553 is 4.2e-6 above the coupled closed form at 16 elements (before 5.2e-4, limit 1e-4); the pre-stressed frequencies of ADR 0597 are 1.85e-3 to 1.86e-3 below their references (limit 1e-2). Modes, pre-stressed modes, harmonic and transient responses of offset sections change, by about 5e-4 in frequency with 16 elements per half-wave; static and buckling results and sections without an offset keep their bits. No record in an existing test had to be re-recorded. 6 of 6 mutations caught. A TransientState saved with the old mass carries no mark of it.

> Proposed new item: "Axial-force geometric stiffness of warping sections with a shear-centre offset on the element's own fields". Deps F-678. Acceptance: Every limit not stated here is registered in the ADR before the run. The axial-force part of the geometric stiffness of a warping element with a shear-centre offset takes the slope of the centroid line from v_c = v_s + z_0 phi inside the element (ADR 0553 D2 takes it from the centroid's nodal values and the section rotations); the lowest flexural-torsional buckling load of the fork-supported ADR 0553 monosymmetric I under axial force equals the coupled closed form with shear flexibility, derived in the ADR, within 1e-4 at 16 elements; sections without an offset bit-identical. It changes buckling results of offset columns, so it needs the maintainer's approval first.
