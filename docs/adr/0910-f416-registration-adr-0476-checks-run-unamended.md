# ADR 0910: F-416 registration: ADR 0476's checks of the flexible rotor on bearings, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-416 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: the files under "What was read" were read,
and the estimates below are the measured numbers of ADR 0476's addendum, not measured again. Results go in the addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f416-rotor-bearings-unamended.md` ([the brief](briefs/f416-rotor-bearings-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f416-rotor-bearings-unamended`,
at the brief's commit 06fe2c50 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f416-rotor-bearings-unamended-scratch`. This is a further registration of roadmap item F-416;
its parent is [ADR 0476](0476-f416-registration-flexible-rotor-on-bearings-stationary-frame.md), whose checks it runs
again. The form follows [ADR 0904](0904-f397-registration-adr-0404-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-416 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. At zero speed the frequencies equal those of the beam model of F-391 within 1e-10. Disc on a light shaft between two bearings: critical speed sqrt(k/m) and unbalance amplitude e r^2/sqrt((1 - r^2)^2 + (2 zeta r)^2) within 1e-3 at r = 0.5, 1 and 2. In the stiff-shaft limit the critical speeds and the response equal rotordyn::critical_speeds and rotordyn::response for the same rotor within 1e-6. Uniform shaft on pins with rotary inertia, 20 elements: forward and backward whirl of modes 1 and 2 equal the roots of E I k^4 - rho A w^2 - rho I k^2 w^2 +/- 2 rho I k^2 Omega w = 0, k = n pi/L, within 0.5 percent at three speeds. Overhung disc on a massless cantilever shaft: the four whirl speeds equal the roots of the two-unknown closed form (derived in the registration) within 0.5 percent. Anisotropic bearings split the critical speed into sqrt(kx/m) and sqrt(ky/m) within 1e-3. A cross-coupled stiffness k_c on a damped disc is stable below c w_n and unstable above, the threshold within 1 percent. Forward and backward are labelled by the sense of the orbit; an unstable speed is reported, never dropped.

Its gap: "Check L1 (labels against the orbit sense) missed on translation-free modes of the 20-element shaft, where the
translation orbit is rounding. It was met only with the tilt orbit after amendment 2. Follow-ups F-562, F-563 and F-564
are open."

The lead's decision of 2026-11-29 (in the brief): ADR 0476's checks are run again on main, with L1 registered from the
start in amendment 2's form (the tilt orbit on translation-free modes), its limit (equality of the labels) unchanged; the
follow-ups F-562, F-563 and F-564 are not this work's; no amendment; on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). Scope ADR 0476 names as not covered is not this work's.

ADR 0476's clauses are kept as it numbered them: c1 zero-speed frequencies against F-391; c2 the Jeffcott critical speed;
c3 the Jeffcott unbalance amplitude; c4 stiff-shaft critical speeds against `rotordyn`; c5 stiff-shaft response against
`rotordyn`; c6 the spinning Rayleigh shaft; c7 the overhung disc; c8 anisotropic bearings; c9 the cross-coupling
threshold; c10 forward and backward by the sense of the orbit; c11 an unstable speed reported, never dropped. Its readings
of each clause, its set-ups Z, J, X, K, R, O, A, U, S and its amendment 1 (Fujiwara's bound in the quartic scan of O,
written before any run) are taken unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0476 in full (clauses, D1 to D11, set-ups, arithmetic
1 to 5, the checks, controls and mutations, the decision rule, amendments 1 and 2, Addendum 1 and its questions and
roadmap entries); ADR 0904 in full, for the form. On main (06fe2c50): `crates/rcfd-fem/tests/sa_rotor.rs` (958 lines, in
full; last changed by c6029b1c, ADR 0476 amendment 2); `crates/rcfd-post/tests/sa_solid_rotor.rs` (276 lines, in full;
71091f70); the heads and test lists of `crates/rcfd-fem/tests/sa_rotor_default_bits.rs` and
`crates/rcfd-post/tests/sa_solid_rotor_default_bits.rs` (28fa70a7); in `crates/rcfd-fem/src/rotor.rs` (2071 lines; changed
since ADR 0476 by F-563, F-564 and F-562, up to 3cc06e66): lines 480 to 960 (`matrices_at`, `whirl`, `whirl_first_order`,
`whirl_core`, `assemble`, `critical_speeds_with`), 1060 to 1095 (`unbalance_response`, the head of `campbell`), 1415 to
1440 (`whirl_number`), 1555 to 1585 (`Condensation::new`); the `PENDING` lines of `rotor.rs` (line 33) and
`crates/rcfd-post/src/solid_rotor.rs` (line 18); in `crates/rcfd-fem/tests/sa_scaffold.rs` the X1 copies that name F-416
(the record at line 1904, the copy at line 1951, the current copy at line 3710); ADR 0476's mutation script
`w49i-work/f416-scratch/mutate.py` (the texts of MU1 to MU10); `verify_patch` of `scripts/push_main.py`; the tolerance
table [tolerances.md](../process/tolerances.md); the list of committed `*.mutation.patch` files (124; none beside
`sa_rotor.rs` or `sa_solid_rotor.rs`); the roadmap entry of F-416 (by a script).

Every replacement text of ADR 0476's `mutate.py` was looked for in `rotor.rs` on main and is found exactly once, at the
lines given in the mutation table below. Each site is on a path a registered test reaches: `matrices_at` (MU1 to MU4) is
called by `whirl` and, through `matrices`, by `critical_speeds` and `campbell`; `Condensation::new` (MU5) by `whirl_core`
and `critical_speeds_with` on the massless shafts of J, O, A and K; `assemble` (MU6, MU10's first site) by `whirl`;
`whirl_number` (MU7) by `assemble` and `critical_speeds_with`; the time scale (MU8) in `whirl_core`; the unbalance force
(MU9) in `unbalance_response`, called by J2 and J3; MU10's second site in `critical_speeds_with`, called by J1 and N3. The
later items changed none of these lines' texts; F-563's speed bearings enter `matrices_at` only when a model has one (none
of ADR 0476's set-ups has).

No arithmetic was done for this registration beyond the margins of the check table. No reference value is new: every
reference is ADR 0476's closed form, computed inside the test files (`jeffcott_constants`, `rayleigh`, `quartic_roots`,
`overhung_stiffness`, the closed forms of X3 and S2) or a value of `rotordyn` computed in the test, and K4's two recorded
numbers of ADR 0476 arithmetic 3. ADR 0476 derives each closed form from first principles in its set-ups; this
registration names no published source and uses none.

## What main holds of ADR 0476's checks

The line is that of the call that records the row (`c.holds`, `c.at_most`, `c.above`). In `sa_rotor.rs`:

- **Z1, Z2** (c1): `z1_z2_zero_speed_against_f391` (line 140): Z1 lines 151 and 162, Z2 lines 163 and 169.
- **J1, J2, J3** (c2, c3, c10): `j1_j2_j3_jeffcott` (line 218): J1 lines 224, 226, 233; J2 line 252; J3 line 254.
- **X1, X2, X3, N4** (c9, c11): `x1_x2_x3_n4_cross_coupling` (line 268): X1 lines 274 and 279, X2 line 294, X3 lines 303,
  306 and 309, N4 line 325.
- **R1, R2, N1** (c6, c10): `r1_r2_n1_rayleigh_shaft` (line 379): R1 lines 395 and 403, R2 line 413, N1 line 422.
- **O1** (c7): `o1_overhung_disc` (line 530): lines 540 and 547.
- **T1** (D9): `t1_overhung_campbell` (line 559): lines 565, 572, 575, 609, 610.
- **A1, A2, N3** (c8, c10): `a1_a2_n3_anisotropic_bearings` (line 635): A1 lines 639, 641, 642; A2 line 644; N3 line 653.
- **U1, U2** (c11): `u1_u2_unstable_band_reported` (line 682): U1 lines 689, 702, 723; U2 line 709.
- **L1** (c10), registered here from the start in amendment 2's form:
  `l1b_direction_is_the_sense_of_the_orbit_after_amendment_2` (line 823), the row at line 857, with the reference
  `orbit_sense_amended` (line 787: the translation orbit at the station of largest translation when the translational
  kinetic energy is at least `1e-6` of `x^H M x`, otherwise the tilt orbit `(theta_y, -theta_x)` at the station of largest
  tilt). The runs are ADR 0476's: J at `w_n`, R at three speeds, O at three speeds, U at nine speeds (16 runs). Its record
  `l1_direction_is_the_sense_of_the_orbit_known_miss` (line 750) is ignored and is not run.
- **G1** (D2): `g1_gyroscopic_matrix_skew` (line 869): line 891.
- **X0** (D1, D3, D6, D9): `x0_refusals` (line 900): line 903, through the closure called at lines 907 to 956 (11 keys).

In `sa_solid_rotor.rs`:

- **K1 to K4, N2** (c4, c5): `k1_to_k4_n2_stiff_shaft_limit` (line 130): K1 lines 136 and 137, K4 lines 147 and 150, K2
  line 168, K3 lines 183, 197, 198, N2 lines 201 and 202.
- **S1 to S3** (D10): `s1_s2_s3_join` (line 208): S1 line 220, S2 lines 231 to 235, S3 lines 236 to 270.

Default bits: **B1** `b1_default_beam_paths_unchanged` (`sa_rotor_default_bits.rs` line 93) and **B2**
`b2_rigid_rotor_unchanged` (`sa_solid_rotor_default_bits.rs` line 93), each against its `BASE` recorded at 57808e24 (lines
84 and 90); their `print_base_digests` tests are ignored and not run. **E1** (ADR 0476's scaffold row): the X1 copy with
`rotor` landed is now ignored as a record of later items (line 1951 and its successors); the current copy (line 3710)
lists no `rotor` row, so E1 is checked here as the file `sa_scaffold.rs` passing (T-3) and as `PENDING = None` read in
`rotor.rs` line 33 and `solid_rotor.rs` line 18 (S1 below).

No new test is written: every clause has its test on main.

## Design

No design of its own. The design is ADR 0476 D1 to D11 with its amendment 1; the code is the library on main and the
test files on main, none changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. T-1: `cargo test -p rcfd-fem --release --test sa_rotor --test sa_rotor_default_bits -- --nocapture --test-threads=1`.
2. T-2: `cargo test -p rcfd-post --release --test sa_solid_rotor --test sa_solid_rotor_default_bits --test w46c_rotordyn
   -- --nocapture --test-threads=1`.
3. T-3: `cargo test -p rcfd-fem --release --test sa_scaffold -- --test-threads=1`.
4. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0476's, unchanged; estimates are its measured numbers (ADR 0476 Addendum 1); margins are limit over
estimate (for a lower limit, estimate over limit), "exact" where the row is exact. Kinds by rule 14.

| Id | Clause | Check (file, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Z1 | c1 | `sa_rotor.rs` 151, 162: Z-a and Z-b, 8 lowest `whirl(0)` frequencies against `modal_analysis`, max relative difference | `<= 1e-10` each | the acceptance ("within 1e-10"); ADR 0476 Z1 | `1.06e-11` | 9.4 | code verification |
| Z2 | c1 | 163, 169: stable; max residual | stable; `<= 1e-12` | ADR 0476 Z2 | `4.8e-16` | `2.1e3` | code verification |
| J1 | c2 | 224, 226, 233: two critical speeds, each against `sqrt(k/m)`; one Forward, one Backward | `<= 1e-3`; labels | the acceptance ("within 1e-3"); ADR 0476 J1 | `7.8e-15` | `1.3e11` | code verification |
| J2 | c3 | 252: disc orbit semi-major axis against `e r^2/sqrt((1 - r^2)^2 + (2 zeta r)^2)` at `r = 0.5, 1, 2` | `<= 1e-3` each | the acceptance; ADR 0476 J2 | `9.8e-15` | `1.0e11` | code verification |
| J3 | c10 | 254: the disc orbit Forward, sense and minor over major `>= 1 - 1e-9` | each | ADR 0476 J3 | exact | exact | code verification |
| X1 | c9 | 274, 279: stable at `0.98 c w_n`, unstable at `1.02 c w_n` | each | the acceptance ("stable below c w_n and unstable above"); ADR 0476 X1 | growth `-/+ 0.606` | exact | code verification |
| X2 | c9 | 294: threshold by 40 bisections, `abs(k_c*/(c w_n) - 1)` | `<= 1e-2` | the acceptance ("within 1 percent"); ADR 0476 X2 | `2.0e-7` | `5.0e4` | code verification |
| X3 | c11 | 303, 306, 309: Unstable at `1.5 c w_n`, `abs(growth - g_cf)/w_n`; the growing mode reported, Forward | `<= 1e-8`; each | ADR 0476 X3 | `1.4e-16` | `7.1e7` | code verification |
| K1 | c4 | `sa_solid_rotor.rs` 136, 137: Forward critical speeds against `rotordyn::critical_speeds`, same count, max relative difference | `<= 1e-6` | the acceptance ("within 1e-6"); ADR 0476 K1 | `7.5e-9` | 133 | code verification |
| K2 | c5 | 168: response at the centre against `rotordyn::response` at `0.5, 1, 2 w_c1` | `<= 1e-6` each | the acceptance; ADR 0476 K2 | `1.4e-7` | 7.1 | code verification |
| K3 | c4 | 183, 197, 198: K0 at `w_c1`, four whirl modes against `rotordyn::natural_frequencies`, directions | `<= 1e-6`; each | ADR 0476 K3 | `6.2e-9` | 161 | code verification |
| K4 | D6 | 147, 150: two Backward critical speeds against `425.53`, `743.14` | `<= 1e-4` each | ADR 0476 K4 (its arithmetic 3) | `3.5e-6` | 29 | code verification |
| R1 | c6 | `sa_rotor.rs` 395, 403: forward and backward of `n = 1, 2` at `2, 10, 30 w_1R` against the Rayleigh roots, one mode each | `<= 5e-3` each | the acceptance ("within 0.5 percent"); ADR 0476 R1 | `7.9e-6` | 633 | solution verification |
| R2 | c10 | 413: whirl numbers of the identified modes `>= 1 - 1e-6` (Forward), `<= -1 + 1e-6` (Backward) | each | ADR 0476 R2 | `+-1.000000000000` | exact | code verification |
| O1 | c7 | 540, 547: four whirl modes at `0.5, 1, 2 w_ref`, signed and sorted, against the quartic's roots | `<= 5e-3` each | the acceptance ("within 0.5 percent"); ADR 0476 O1 | `1.1e-14` | `4.5e11` | code verification |
| T1 | D9 | 565, 572, 575, 609, 610: four tracks; `1 -` smallest MAC; one direction per track; the tracks against the quartic | 4; `<= 0.1`; each; `<= 5e-3` | ADR 0476 T1 | 4; `3.4e-3`; each; `1.25e-14` | exact; 29; exact; `4.0e11` | code verification |
| A1 | c8 | 639, 641, 642: two critical speeds against `sqrt(kx/m)`, `sqrt(ky/m)` | `<= 1e-3` each | the acceptance ("within 1e-3"); ADR 0476 A1 | `1.5e-5` | 67 | code verification |
| A2 | c10 | 644: both Neutral, `abs(kappa) <= 1e-6` | each | ADR 0476 A2 | 0 | exact | code verification |
| L1 | c10 | 857: every whirl mode of J (`w_n`), R (3 speeds), O (3 speeds), U (9 speeds): its direction equals the reference of amendment 2 (`orbit_sense_amended`, line 787) | equality, every mode of the 16 runs | the acceptance ("labelled by the sense of the orbit"); ADR 0476 L1, reference of its amendment 2 | met in ADR 0476's run of the copy (R: 3, 2, 3 modes judged by the tilt orbit) | exact | code verification |
| U1 | c11 | 689, 702, 723: `unstable()` exactly `j = 0 .. 4` by bits; the stability per speed equal by bits to `whirl`'s; the CSV rows | each | the acceptance ("an unstable speed is reported, never dropped"); ADR 0476 U1 | growth 9.96 to 1.68 at `j = 0 .. 4` | exact | code verification |
| U2 | c11 | 709: at every unstable speed a growing mode is in `modes`, Forward | each | the acceptance; ADR 0476 U2 | as registered | exact | code verification |
| G1 | D2 | 891: `max abs(G_ij + G_ji) == 0` and `max abs(G) > 0` | `== 0` | ADR 0476 G1; tolerance table, "Bit-identity of default output" (exact) | 0 | exact | code verification |
| X0 | D1, D3, D6, D9 | 903 (907 to 956): eleven refusals, each with its key | each | ADR 0476 X0 | each | exact | code verification |
| S1j | D10 | `sa_solid_rotor.rs` 220: K through `flexible_from_rigid` and `rigid_from_flexible`: mass, `it`, `ip`, bearings | `<= 1e-12` relative | ADR 0476 S1; tolerance table, "Same discrete problem by two routes" (`1e-12` where only rounding separates them) | 0 | exact | code verification |
| S2 | D10 | 231 to 235: `disc_from_solid` of the box: mass, `I_t`, `I_p`; centre | `<= 1e-12`; `<= 1e-15` m | ADR 0476 S2 | `8.9e-16`; `8.1e-19` | `1.1e3`; `1.2e3` | code verification |
| S3 | D10 | 236 to 270: refusals `"inertia"`, `"centre"`, `"eta"`, `"bearing"` | each | ADR 0476 S3 | each | exact | code verification |
| B1 | defaults | `sa_rotor_default_bits.rs` 93: the five digests equal `BASE` of 57808e24 | `==` | rule 3; ADR 0476 B1; tolerance table, "Bit-identity of default output" | equal | exact | unchanged default output |
| B2 | defaults | `sa_solid_rotor_default_bits.rs` 93: the three digests equal `BASE`; `w46c_rotordyn.rs` passes (T-2) | `==`; pass | rule 3; ADR 0476 B2 | equal; pass | exact | unchanged default output |
| D1 | defaults | T-3: `sa_scaffold.rs` passes (its ignored records not run) | pass | rule 3; ADR 0476 E1 | pass | 1 | unchanged default output |
| L | defaults | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| G0 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unchanged | passes | rule 3; the brief | passes | 1 | unchanged default output |
| S1 | defaults | `git diff 06fe2c50 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_rotor.mutation.patch`; `rotor::PENDING` and `solid_rotor::PENDING` are `None` (source lines 33 and 18) | as stated | rule 3; ADR 0476 E1 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (every reference is a closed form of
the model's equations or the code's own rigid-rotor path).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source changes), `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. ADR 0476's whole-crate run of `rcfd-fem` is not made (rule 7: the lead's push script and the full run do that);
T-1 to T-3 run the files of F-416.

## Negative controls and planned mutations

Controls, ADR 0476's, in T-1 and T-2:

| Id | Check (file, line) | Expected | Estimate |
|---|---|---|---|
| N1 | `sa_rotor.rs` 422: rest frequency of `n = 1` against `omega_F` at `30 w_1R` | `> 0.1` | 0.167 (margin 1.67) |
| N2 | `sa_solid_rotor.rs` 201: K1's measure with a steel shaft | `> 1e-6` | `2.74e-5` (margin 27) |
| N3 | `sa_rotor.rs` 653: A0 (`ky = kx`): two equal within `1e-12`, one Forward, one Backward | each | as stated |
| N4 | `sa_rotor.rs` 325: X at `k_c = 0`: stable, two modes, damping ratios within `1e-10` of `zeta` | each | `3.7e-16` |

The mutations are ADR 0476's MU1 to MU10 with the replacement texts of its `mutate.py`, each an exact replacement of a
single occurrence in `crates/rcfd-fem/src/rotor.rs` (lines of 06fe2c50). The catchers listed are those ADR 0476 measured;
a mutation is required to be caught by at least one registered check of the table above (a control alone does not
count):

| Id | Mutation (site) | Caught in ADR 0476 by |
|---|---|---|
| MU1 | lines 561 to 562 and 572 to 573: the sign of the whole `G` reversed (shaft and disc entries) | K1, K2, K3, K4, O1, R1, T1, U1 |
| MU2 | line 550: the shaft's polar inertia `rho I_y` instead of `rho (I_y + I_z)` | R1 |
| MU3 | lines 572 to 573: the disc's `I_p` dropped from `G` | K1, K2, K3, K4, O1, T1, U1 |
| MU4 | line 579: the bearing stiffness transposed | X3, U1, U2 |
| MU5 | line 1574: the condensation keeps `K_aa` only | J1, A1, A2, K1, K3, K4, O1, T1, U1, U2, X1, X2, X3 |
| MU6 | line 748: roots with `Re lambda > 0` dropped from `modes` | X3, U2, K3, O1, R1, T1, Z1 |
| MU7 (committed, rule 16) | line 1433: the whirl number's sign reversed (`-i` becomes `+i`) | L1 (the copy of amendment 2), K1, K3, K4, O1, R1, T1, U2, X3 |
| MU8 | line 721: the time scale not undone (`lambda = mu`) | Z1, R1, O1, K3, T1, X3 |
| MU9 | line 1084: the unbalance force rotating backward (`F_y = +i F_x`) | J3 |
| MU10 | lines 765 and 910: the cluster resolution of D5 skipped (whirl and critical speeds) | J1 (and N3) |

MU7 is the committed mutation because it is the one that L1 in amendment 2's form catches: it is committed as
`crates/rcfd-fem/tests/sa_rotor.mutation.patch` (made with `git diff`), first line `# expect-fail: cargo test --release -p
rcfd-fem --target-dir target/mutation --test sa_rotor l1b_direction_is_the_sense_of_the_orbit_after_amendment_2`, on one
line in the file. The test it names exists on main (line 823) and is not ignored.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, with a git repository made there; the source is restored before the next and the change
is checked with `git diff --stat` in the copy before each run; files are written with `open(p, "w", newline="")`. All
are built in the copy's `target/mutation`. The unmutated copy is run first. For each mutation, once: `cargo test -p
rcfd-fem --release --target-dir target/mutation --test sa_rotor -- --nocapture --test-threads=1` and `cargo test -p
rcfd-post --release --target-dir target/mutation --test sa_solid_rotor -- --nocapture --test-threads=1`. The rows that
print `MISSED` and the tests that fail are recorded. A mutation is caught by a row if that row prints `MISSED`, or if the
test stops (a panic, an `unwrap` of a refused call) inside the computation of that row's measure before the row prints.
MU7 is applied in the copy by `git apply` of the committed patch, and its first line's command is run there as well. A
mutant that does not compile is not a run and is reported. Separately, every committed `crates/*/tests/*.mutation.patch`
is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 180000

(Expected done: the library and the test files are those on main, and L1 is registered in amendment 2's form from the
start; every mutation was caught in ADR 0476. One heavy run: the first release build of the `rcfd-fem` and `rcfd-post`
test files, of `rcfd-api` for G0 and the mutation builds, in a fresh target folder. No question for the maintainer
expected. Bytes to read: the reading list 64662, the two test files 50000, the parts of `rotor.rs` 35000, ADR 0904
30000.)

## Decision rule

- **done** for F-416 (the brief's rule): every row Z1 to X0 and S1j to S3 holds in its single registered run with no
  amendment of this registration; the controls N1 to N4 as expected; the defaults bit-identical (B1, B2, D1, L, G0, S1);
  and each of MU1 to MU10 caught by at least one registered check.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit
  intact through an amendment), a row met only after an amendment, a row not run, or a mutation not caught.
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

None at registration. The scope questions of ADR 0476 (a case-file key; damped massless unknowns, speed-dependent
bearings and damped critical speeds, now F-562, F-563, F-564) are outside this work by the brief and are not reopened.
ADR 0476's question 1 (the reference of L1) was answered by the lead's decision: amendment 2's form, registered here from
the start.

## What is not covered

- What ADR 0476 lists under "Limits (not covered)": axisymmetric shafts and rigid discs only, linear speed-independent
  bearings given as inputs, no hysteretic or internal damping, no foundation, no axial or torsional motion, constant
  speed; undamped critical speeds; dense algebra; damped massless unknowns refused by `whirl`; no case-file key.
- The ignored records `l1_direction_is_the_sense_of_the_orbit_known_miss`, the two `print_base_digests` tests and the
  ignored tests of `sa_scaffold.rs`: not run.
- The tests of F-562, F-563 and F-564 (`sa_rotor_massless*.rs`, `sa_rotor_speed*.rs`, `sa_rotor_peaks*.rs`): not run;
  they are those items' records.
- ADR 0476's whole-crate run of `rcfd-fem`: not run, as stated under "Checks".

## Addendum 1: results (2026-11-30)

Commits: the registration b8df12a9 (alone); the committed mutation MU7, 21fc0cbe (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, T-2, T-3, L
and G0, with fmt, clippy, S1 and the patch check, were made once each at 21fc0cbe by one script (log
`f416-rotor-bearings-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| Z1 | each `<= 1e-10` | Z-a `4.3876e-12`, Z-b `1.0644e-11` (80 and 84 modes, 8 compared) | yes |
| Z2 | stable; `<= 1e-12` | stable; `1.9890e-16`, `4.8195e-16` | yes |
| J1 | `<= 1e-3`; labels | two speeds, each `7.7716e-15`; Forward and Backward (whirl `1.0`, `-1.0`) | yes |
| J2 | each `<= 1e-3` | `9.7700e-15`, `0`, `1.5543e-15` at `r = 0.5, 1, 2` | yes |
| J3 | each | Forward, sense and minor over major `1.000000000000` at each `r` | yes |
| X1 | each | Stable at 0.98; Unstable (growth `0.6062`) at 1.02 | yes |
| X2 | `<= 1e-2` | `2.0150e-7` | yes |
| X3 | `<= 1e-8`; each | `1.4321e-16`; the growing mode (`608.75 rad/s`, growth `15.12`) Forward | yes |
| K1 | `<= 1e-6` | `7.5103e-9`, two forward speeds | yes |
| K2 | each `<= 1e-6` | `2.2031e-8`, `1.4186e-7`, `2.6087e-8` | yes |
| K3 | `<= 1e-6`; each | `6.2132e-9`; directions as `rotordyn` | yes |
| K4 | each `<= 1e-4` | `425.528521` (`3.4754e-6`), `743.141177` (`1.5834e-6`) | yes |
| R1 | each `<= 5e-3` | 12 values, max `7.9489e-6` (n = 2 Backward at `30 w_1R`), one mode each | yes |
| R2 | each | `+1.000000000000` and `-1.000000000000` | yes |
| O1 | each `<= 5e-3` | four modes and four roots at each speed, max `1.0991e-14` | yes |
| T1 | 4; `<= 0.1`; each; `<= 5e-3` | 4; `3.4475e-3`; one direction per track; `1.2546e-14` | yes |
| A1 | each `<= 1e-3` | `6.7198e-6`, `1.5119e-5` | yes |
| A2 | each | Neutral, whirl 0, both | yes |
| L1 | equality, every mode of the 16 runs | no mismatch in any run: J 2 modes, R 80 modes each (3, 2, 3 judged by the tilt orbit), O 4 each, U 4 each | yes |
| U1 | each | `unstable()` exactly `j = 0 .. 4` (growth 9.959, 8.091, 5.998, 3.817, 1.681) by bits; Stable at `j = 5 .. 8`; 9 CSV rows | yes |
| U2 | each | a growing Forward mode at each of `j = 0 .. 4` | yes |
| G1 | `== 0` | `0`, `max abs(G) = 3.96e-2` | yes |
| X0 | each | 12 refusals with their keys (`"speed"` twice) | yes |
| S1j | `<= 1e-12` | 0 | yes |
| S2 | `<= 1e-12`; `<= 1e-15` m | `2.2204e-16`, `8.8818e-16`, `8.8818e-16`; `8.1143e-19` | yes |
| S3 | each | `"inertia"`, `"centre"`, `"eta"`, `"bearing"` | yes |
| B1 | `==` | five digests equal `BASE` | yes |
| B2 | `==`; pass | three digests equal `BASE`; `w46c_rotordyn` 12 passed, 2 ignored | yes |
| D1 | pass | `sa_scaffold`: 9 passed, 0 failed, 32 ignored (records, not run) | yes |
| L | passes | `rcfd-fem --lib`: 17 passed, 1 ignored | yes |
| G0 | passes | `baseline_hashes`: 3 passed, 1 ignored (its own), the file unchanged | yes |
| S1 | as stated | `git diff 06fe2c50 --stat -- crates`: `crates/rcfd-fem/tests/sa_rotor.mutation.patch`, 14 lines; `PENDING = None` at `rotor.rs` 33 and `solid_rotor.rs` 18 | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| N1 | `> 0.1` | `0.16715` | yes |
| N2 | `> 1e-6` | `2.7370e-5` | yes |
| N3 | each | two speeds `447.21059030863523`, equal by bits, Forward and Backward | yes |
| N4 | each | stable, 2 modes, `3.678e-16` | yes |

T-1: `sa_rotor` 11 passed, 1 ignored (the L1 record, not run); `sa_rotor_default_bits` 1 passed, 1 ignored. T-2:
`sa_solid_rotor` 2 passed; `sa_solid_rotor_default_bits` 1 passed, 1 ignored. `python scripts/fmt_check.py rcfd-fem`: 386
target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 125
committed `*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 21fc0cbe with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed `rotor.rs` changed before each run; one compile of
`rcfd-fem` in each log `mut_*.log`, no mutant failed to compile; the unmutated copy passed first; each run once; the
copy's target deleted afterwards):

| Id | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- |
| MU1 `G` reversed | K1, K2, K3, K4, O1, R1, T1, U1 (R2 not, as in ADR 0476) | yes |
| MU2 shaft polar inertia halved | R1 | yes |
| MU3 disc `I_p` dropped | K1, K2, K3, K4, O1, T1, U1 | yes |
| MU4 bearing stiffness transposed | X3, U1, U2 | yes |
| MU5 condensation without coupling | A1, A2, J1, K1, K3, K4, O1, T1, U1, U2, X1, X2, X3 (and N4) | yes |
| MU6 growing roots dropped | K3, O1, R1, T1, U2, X3, Z1 | yes |
| MU7 whirl number's sign (committed) | L1, K1, K3, K4, O1, R1, T1, U2, X3; the patch's own command failed (exit 101) | yes |
| MU8 time scale not undone | K3, O1, R1, T1, X3, Z1 | yes |
| MU9 unbalance force backward | J3 (K2 not: its load comes from `rotordyn`) | yes |
| MU10 cluster resolution skipped | J1 (and N3) | yes |

**Deviations.** None in the runs. No check was run more than once; no limit, test or golden was changed. X0 has twelve
refusal rows on main (`whirl(-1)` and `whirl(NaN)` both give `"speed"`); the registration said eleven keys, which is the
number of distinct keys. The MU5 and MU10 lists include the controls N4 and N3, which do not count for the rule; each has
registered catchers besides.

What was not run: nothing registered was left out. The ignored records were not run (as registered). `cargo test -p
rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py
--check` are run after this addendum is committed, and their results are in the report to the lead.

Size (actual): done; 0; 1; 0; 185000

**Decision by the registered rule: done.** Every row Z1 to X0 and S1j to S3 holds in its single registered run with no
amendment (L1 in amendment 2's form registered from the start: no mismatch in 16 runs); N1 to N4 as expected; the defaults
bit-identical (B1, B2, D1, L, G0, S1); each of MU1 to MU10 caught by a registered check, MU7 by L1.

### Open questions for the maintainer

None. Nothing came up in the runs. ADR 0476's question 1 is answered by this run: L1 holds in amendment 2's form in a
registered run with no amendment. Its question 2 (a case-file key) stays outside this work.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0910, 2026-11-30, done: ADR 0476's checks run again on main as registered, with L1 in amendment 2's form (the tilt orbit on translation-free modes) registered from the start, no amendment and no change of library or test; zero speed against F-391 within 1.06e-11 (limit 1e-10), Jeffcott critical speed 7.8e-15 and unbalance amplitude 9.8e-15 (limit 1e-3), stiff-shaft limit 7.5e-9 and 1.4e-7 (limit 1e-6), Rayleigh shaft 7.9e-6 and overhung disc 1.1e-14 (limit 5e-3), anisotropic split 1.5e-5, cross-coupling threshold 2.0e-7, labels equal to the orbit sense in all 16 runs, unstable speeds reported; defaults bit-identical; 10 of 10 mutations caught.
