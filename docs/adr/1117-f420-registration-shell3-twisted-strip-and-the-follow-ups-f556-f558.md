# ADR 1117: F-420 registration: the Shell3 twisted strip (check E2) and what the follow-ups F-556 and F-558 still lack

Status: **REGISTERED 2026-12-16, written before any code of F-420 and before any run of its checks.** What was done before
this text: reading (below) and one plain Python script in the scratch folder, `restrained.py` / `restrained2.py` (closed
forms only, no rcfd code; disclosed, its numbers quoted in arithmetic 2), and the download of the logs of the base gate run
49646095945 to list its failed tests. No test or library code of this work is written in the worktree and no check of this
registration was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f420-shell3-twisted-strip.md` ([the brief](briefs/f420-shell3-twisted-strip.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f420-shell3-twisted-strip`, at the
brief's commit ed79c1f70 (`ed79c1f70e05d69b192ec6e3ed79a00903efbb80`), the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f420-shell3-twisted-strip-scratch` (named S below).

Size (agent): done; 0; 1; 1; 210000

## The item and the parts

F-420 is partial. Its gap (read from `docs/roadmap.json` by a script): "Check E2 (Shell3 twisted strip, 4 percent
supplementary limit) missed at 4.05e-2 on the first torsion track, already at rest (Shell3 rest stiffness, not stress
stiffening). Follow-ups F-556, F-557 and F-558 are open." F-557 is done (ADR 0880). The brief gives this work three parts,
each with its own proposal file:

- **Part A (F-420, the gap: check E2).** E2 of [ADR 0473](0473-f420-registration-stress-stiffening-of-beams-and-shells.md):
  the twisted strip of its arithmetic 7 as a Shell3 model, its Campbell table against the Hex20 model, tracks 1 to 4, speeds
  0, 120, 240, 360 rad/s, limit `4e-2`, with E3 (no loss of stiffness, every MAC above 0.9). It missed at 4.05e-2 on the
  default (constant-strain, CST) membrane.
- **Part B (F-556, its gap).** [ADR 0483](0483-f556-registration-shell3-twisted-strip-rest-stiffness-diagnosis.md) met every
  clause of the F-556 acceptance and stayed partial by its rule on three auxiliary checks: C3 (the AC and BD diagonal splits
  agree within `1e-8`; 3.69e-8 on modes 5 and 6, the pairs converged only to the backward error `1e-10`), C7 at twist 0 and
  N3 (the Hex20 first torsion against a closed form that leaves out the restraint of the clamped root, 9.29e-2 against
  `6e-2`; the ratio twist 30 over twist 0, 1.9414 against 2.0736, 0.132 against `0.1`); its mutation MU4 (the BD split
  written wrongly) went uncaught because BD entered only the known-miss C3.
- **Part C (F-558, its gap).** [ADR 0508](0508-f558-registration-beam-moment-shear-wagner-and-shell-rotation-geometric-terms.md)
  met every check but the I-section clause (a4): the lateral-torsional buckling moment of a simply supported I beam under
  uniform moment within 1 percent of `(pi/L) sqrt(E I_z G J) (1 + pi^2 E C_w/(G J L^2))^(1/2)` at 16 elements, missed at
  -19.2 percent because Beam2 had no warping unknown (record `ltb_i_section_known_miss`). The open question of its case-file
  key is the item F-625 (todo), not this work.

The acceptance of F-420, unchanged: "Every limit not stated here is registered in the ADR before the run. Beam: Euler loads
pi^2 E I/L^2 (pinned) and pi^2 E I/(4 L^2) (clamped-free) with the registered shear correction within 0.1 percent at 8
elements; under tension w_n^2 = (n pi/L)^4 E I/(rho A) + (n pi/L)^2 T/(rho A) within 0.5 percent for n = 1, 2. Rotating
radial beam of square section: w_flap^2 - w_lag^2 = Omega^2 within 1e-6 Omega^2 and the stiffening slope equal to the
Rayleigh quotient of F-396 within 1 percent. Shell: a simply supported square plate buckles at 4 pi^2 D/a^2 per width in one
direction and at 2 pi^2 D/a^2 under equal compression in both, within 2 percent at 16 x 16 Shell4 and 4 percent at 32 x 32 x 2
Shell3; a stretched strip has the tension frequencies above within 1 percent. Equivalence: a flat plate strip twisted by 30
degrees, thickness/chord 0.02, clamped at the root and rotating: the Campbell table of the first four modes as a shell equals
that of the solid model of F-396 (Hex20) within 2 percent at the registered speeds. Models of solid elements only keep their
bits." Every clause of it was met in ADR 0473 (the Campbell clause by Shell4, 5.92e-3); E2 is a supplementary check.

Readings, registered:

- **(A) E2 for Shell3.** ADR 0483 located the E2 excess in the CST membrane and named the opt-in ANDES membrane of
  [ADR 0466](0466-f539-registration-drilling-membrane-for-shell3.md) as its remedy (`BlockProperty::shell_with_membrane(t,
  Shell3Membrane::AndesOpt)`). This registration reads E2 as met for Shell3 when the ANDES Shell3 strip meets E2's rule and
  limit unchanged; the default CST strip keeps its record `e2_twisted_strip_shell3_known_miss` (4.05e-2). The default
  membrane is not changed (rule 3; that change is a maintainer's question, Q1).
- **(C) The I-section clause.** The warping unknown of Beam2 ([ADR 0546](0546-f598-registration-warping-degree-of-freedom-for-beam2-and-i-section-lateral-torsional-buckling.md),
  F-598, done) is opt-in and takes the pre-stress of ADR 0508's `Prestress::with_beam_resultants`, the moment, shear and
  Wagner terms F-558 added. Its check A1 is F-558's clause (a4) on ADR 0508's own I section (flanges 0.1 x 0.01, web 0.18 x
  0.006, `L = 3`, 16 elements, uniform moment, fork supports), limit `1e-2`, and it is a running test. This registration
  reads (a4) as met when that test passes in the registered run.
- **(B) What C3, C7 and N3 meant.** C3: the AC and BD meshes are congruent (ADR 0483 arithmetic 4), so their frequencies
  agree as far as the solver has converged them; C3' converges them further. C7 and N3: the Hex20 first torsion against the
  closed form of a clamped-free strip; C7' and N3' take the closed form with the root restraint (arithmetic 1).

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The entries of F-395, F-420, F-556,
F-557, F-558, F-574, F-598, F-625, F-626 and F-627 in `docs/roadmap.json` (by a script). ADR 0473 in full; ADR 0483 in full;
ADR 0508 lines 18 to 77 and 185 to 448 (the clauses, the readings, the arithmetic, the checks, the addendum). ADR 1101 lines
1 to 200 (the form of a registration). `docs/process/tolerances.md` in full. Of `scripts/process_report.py` lines 480 to 600
and 855 to 925; of `scripts/roadmap_proposals.py` its docstring; `.github/workflows/gate.yml` lines 136 to 240. Of
`crates/rcfd-fem/tests/sa_shell3_twist_diagnosis.rs` lines 1 to 330, 440 to 480, 735 to 855 and 1055 to 1093 (the builders,
the closed form, F1, the first torsion of amendment 1, the two known-miss tests); of `sa_beam_warping_f598.rs` lines 1 to 241
(the test `a_n_lateral_torsional_buckling_of_the_i_beam`); of `crates/rcfd-fem/src/shell3.rs` lines 570 to 625 and 1101 to
1112 (the membrane dispatch); of `crates/rcfd-linalg/src/eigen.rs` the definition of `ResidualTest`. The failed tests of the
base gate run 49646095945 (at c7260ba40), from its `gate-*` artifacts: `b_m_the_record_of_main`,
`view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` and `z3c_solid_files_accepted_and_no_violation` (twice); the two
existing tests this work registers, `f1_andes_shell3_twisted_strip_campbell` and
`a_n_lateral_torsional_buckling_of_the_i_beam`, are `ok` there. Bytes read: about 210 000.

No published source is used: the closed form of arithmetic 1 is derived here from first principles, from the plate energy
written out in ADR 0483 arithmetic 2 and addendum 1; the other limits come from the tolerance table, the earlier ADRs named
in each row, or the acceptance of F-558.

## Arithmetic done before the code (disclosed)

1. **The first torsion of a strip with the root warping restrained (derived).** A section of the strip of chord `c` turned
   by `phi(r)` has, as a plate, the deflection `w = phi(r) s` (`s` the chord coordinate). The plate energy per length is
   `(D/2) int (w_rr^2 + 2 (1 - nu) w_rs^2) ds = (1/2) (D c^3/12) phi''^2 + (1/2) (2 D (1 - nu) c) phi'^2`, with `2 D (1 - nu)
   c = G c t^3/3` the Saint-Venant stiffness of ADR 0483 arithmetic 2. So the warping-like stiffness is `EG = D c^3/12`, `D =
   E t^3/(12 (1 - nu^2))`, the value ADR 0483 addendum 1 names; the plate form `D` (not the beam form `E t^3/12`) is taken
   because the clamp holds `w_ss = 0` along the root, where the restraint acts (the two forms differ by 0.4 percent in the
   frequency below, arithmetic 2). With the pretwist stiffness of ADR 0483 arithmetic 2, `GJ = G c t^3/3 + E t c^5
   theta'^2/180`, and the polar inertia `rho I_p = rho c^3 t/12` (ADR 0483's), the equation of free torsion is `EG phi'''' -
   GJ phi'' - rho I_p omega^2 phi = 0`, with `phi(0) = phi'(0) = 0` (the clamp: no twist, no slope `w_r = phi' s` along the
   root), `phi''(L) = 0` (no bimoment at the free tip) and `GJ phi'(L) - EG phi'''(L) = 0` (no torque). Its roots: `m^2 =
   (GJ +- q)/(2 EG)`, `q = sqrt(GJ^2 + 4 EG rho I_p omega^2)`, so `alpha^2 = (GJ + q)/(2 EG)`, `beta^2 = (q - GJ)/(2 EG)`, and
   `phi = P e^(alpha (x - L)) + Q e^(-alpha x) + C cos(beta x) + D sin(beta x)` (exponentials scaled so that no entry
   overflows; `alpha L` is 12 to 46 here). The four conditions give a 4 x 4 matrix; the first torsion is the lowest `omega`
   at which its determinant changes sign, found by a scan of 4000 steps of `omega` from `0.5` to `3` times the free closed
   form `omega_0 = (pi/(2L)) sqrt(GJ/(rho I_p))` and 200 bisections. As `EG -> 0` it tends to `omega_0`.
2. **Numbers (`restrained2.py`, S).** Restrained closed form against the Hex20 first torsion recorded in ADR 0483 addendum 2
   (relative; the free form's in brackets, as ADR 0483 measured it): twist 0, 1 mm: 228.643 Hz, 2.44e-3 (9.29e-2); twist 15
   deg: 301.143 Hz, 1.04e-2 (5.71e-2); base (30 deg, 1 mm): 451.201 Hz, 1.86e-2 (2.32e-2); 0.5 mm: 402.099 Hz, 2.07e-2
   (1.43e-3); 2 mm: 602.287 Hz, 1.92e-2 (4.77e-2). The ratio base over twist 0: 1.97339 against the Hex20 1.94138, 3.20e-2
   (ADR 0483: 2.0736, 0.132). With `EG` times `1e-10` the form gives 208.69123 Hz against the free 208.69029 Hz (4.5e-6).
   These estimates use Hex20 numbers already recorded; the closed form is fixed by the derivation above, and the limits
   are those ADR 0483 registered, carried over unchanged (rule 2).
3. **C3 at a tighter tolerance.** ADR 0483 measured 3.69e-8 on modes 5 and 6 with the pairs converged to the backward error
   `1e-10` (`||K x - lambda M x|| / ((||K|| + |lambda| ||M||) ||x||)`, eigen.rs), the torsion within 4.7e-13. A frequency
   difference that is first order in the backward error falls to about 3.7e-10 at `1e-12`, one that is second order far
   below; the estimate is 3.7e-10. `1e-12` is the tolerance ADR 0473 used for its beams, plates and strips (Shell3 32 x 32 x
   2 among them).

## Design

No library code. One new test file, `crates/rcfd-fem/tests/sa_shell3_twist_restrained_f556.rs` (header: ADR 1117, F-556),
which copies from `sa_shell3_twist_diagnosis.rs` the set-up `Geo` (the strip of ADR 0483 D2: chord 0.05, span 0.15, the
twist and thickness parameters, the AC and BD splits), the CST Shell3 model, the Hex20 model (the mapped upgrade with the
thickness coordinate `-p[2]`), the tip nodes, the mode displacement and the first torsion of ADR 0483 amendment 1 (the
lowest mode of six with `tau >= 0.8`; every mode below it `tau < 0.5`), and adds the closed form of arithmetic 1. Parts A
and C add no file: their checks are the existing running tests named in the table, read in the registered run.
The committed mutation patch `crates/rcfd-fem/tests/sa_shell3_twist_restrained_f556.mutation.patch` (M1). The proposal
files `docs/roadmap/proposals/1117-F-420.json`, `1117-F-556.json` and `1117-F-558.json`.

## Checks (rule 14)

Modal options as ADR 0483 D2 (six modes, `ResidualTest::Backward`, tolerance `1e-10`) except where a row says otherwise.
Every value is printed.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C3' | B (ADR 0483 C3) | `c3p_ac_bd_congruence_converged`: base strip (12 x 36, 30 deg, 1 mm), CST Shell3, AC against BD, six frequencies, modal tolerance `1e-12`: `max abs(f_BD/f_AC - 1)` | `<= 1e-8` | tolerance table, "Same discrete problem by two routes"; ADR 0483 C3 | 3.7e-10 | 27 | code verification |
| C7' | B (ADR 0483 C7) | `c7p_n3p_hex20_against_the_restrained_closed_form`: Hex20 12 x 36 x 1 first torsion against arithmetic 1 at twist 0, 15 and 30 deg (1 mm) and 0.5 and 2 mm (30 deg): `abs(f_Hex20/f_closed - 1)` each | `<= 6e-2` each | ADR 0483 C7, carried over | 2.07e-2 (worst, 0.5 mm) | 2.9 | code verification |
| N3' | B (ADR 0483 N3) | the same test: `r = f_Hex20(30 deg)/f_Hex20(0)` against the closed form's ratio | `r > 1.5` and `abs(r - r_closed) <= 0.1` | ADR 0483 N3, carried over | 3.2e-2 | 3.1 | code verification |
| T1 | B | the same test, each Hex20 run: a mode with `tau >= 0.8` exists, and every mode below the first torsion has `tau < 0.5` | holds | ADR 0483 amendment 1 (C2, N1) | holds | exact | code verification |
| K1 | B | the same test: the closed form of arithmetic 1 with `EG` times `1e-10` against the free closed form, twist 0 | `<= 1e-3` | tolerance table, "Agreement with a closed form" (exact only in the continuum) | 4.5e-6 | 220 | code verification |
| E2' | A | `sa_shell3_twist_diagnosis.rs::f1_andes_shell3_twisted_strip_campbell` is `ok` in the registered run: the ANDES Shell3 strip's Campbell table against Hex20, tracks 1 to 4, four speeds, `max abs(omega_shell/omega_solid - 1)`; E3 (no loss, MAC above 0.9) | `<= 4e-2`; each | ADR 0473 E2, E3 | 2.98e-3 (ADR 0483 F1) | 13 | solution verification |
| I1' | C | `sa_beam_warping_f598.rs::a_n_lateral_torsional_buckling_of_the_i_beam` is `ok` in the registered run: its A1, the I section of ADR 0508 I1 at 16 elements, `abs(M/M_cr - 1)` | `<= 1e-2` | F-558 acceptance | 5.9e-4 (ADR 0546) | 17 | code verification |
| B1 | defaults | `git diff --name-only` B to the head: only the new test file, its patch, this ADR and the three proposal files; no file under `crates/*/src`, no golden, hash table or existing test | as stated | rule 3; the brief's owned files | as stated | exact | unchanged default output |
| G1 | the run | the registered run (below): every test of the new file `ok` in its test log, and its set of failed tests holds no test that is not failed in the base run 49646095945 | as stated | the brief | holds | exact | unchanged default output |
| L1 | rule 7 | `cargo fmt -p rcfd-fem --check`; `cargo clippy -p rcfd-fem --all-targets -- -D warnings` | clean | rule 7 | clean | exact | code verification |
| P | rule 7, 9 | `python scripts/roadmap_proposals.py check --start 1185` of the three proposal files; `python scripts/process_report.py --check` | exit 0; 0 failures except a generated file that is only not current | rules 7, 9 | as stated | exact | code verification |

No row is of kind validation: no part claims agreement with a measured case.

**Local runs, before the registered run.** With `CARGO_TARGET_DIR` `S/target`, `CARGO_BUILD_JOBS=2`, the free commit memory
read before each build (at least 12 GB): `cargo check -p rcfd-fem --tests`, L1, and one run of the new file at the code
commit (`cargo test -p rcfd-fem --release --test sa_shell3_twist_restrained_f556 -- --nocapture`), whose printed numbers are
the measured values of C3', C7', N3', T1 and K1. The values of E2' and I1' are those printed by the unmutated control runs of
the mutation copy (below). A local result that misses is recorded as a miss; nothing is changed after it but by an amendment
written before the registered run, and the decision rule then counts it as a miss.

**The registered run**, made once, on the final head: `git push origin HEAD:refs/heads/gate/f420-shell3-twisted-strip`,
`gh workflow run gate.yml --ref gate/f420-shell3-twisted-strip -f os=windows-latest -f shards=4`, waited for in the
background (`gh run watch <id> --interval 300`). Its jobs, `gate-*` artifacts and logs are read: the lines of the five tests
of the new file and of the two existing tests of E2' and I1' in `test.log`, the failed tests of each shard against the base's.
A failed test outside the base's set is this work's miss until shown otherwise, with the evidence. Then `git push origin
--delete gate/f420-shell3-twisted-strip`.

## Negative controls and mutations (rule 16)

Controls inside the rows: K1 (the restraint vanishes as `EG -> 0`); the base run's failed set (G1). Mutations, each on a
`git archive` copy of the code commit in `S/mut`, one at a time, applied by a scratch script with a guard that the replaced
text occurs exactly once, with `CARGO_TARGET_DIR` `S/target-mut`; for each target test the unmutated copy is run first, once,
as the control (it must pass; its printed numbers are recorded), then each mutation of that test, once; the copy restored
after each:

| Id | Part | Mutation | Must be caught by |
|---|---|---|---|
| M1 | B | the new test's BD split as `[a, b, d], [a, c, d]` (ADR 0483 MU4) | C3' (`c3p_ac_bd_congruence_converged`) |
| M2 | B | the new test's C7' and N3' reference replaced by the free closed form of ADR 0483 arithmetic 2 | C7' at twist 0 (9.29e-2) and N3' (0.132) |
| M3 | B | the new test's C3' modal tolerance `1e-10` in place of `1e-12` | C3' (3.69e-8 in ADR 0483) |
| M4 | A | `shell3.rs` line 1101: the model stiffness of a Shell3 element takes `Shell3Membrane::ConstantStrain` whatever the block's membrane | E2' (`f1_andes_shell3_twisted_strip_campbell`; expected about 4.05e-2, E2's miss) |
| M5 | C | `beam_warping.rs` line 548: the moment `my` read from the axial force `m(0)` | I1' (`a_n_lateral_torsional_buckling_of_the_i_beam`, A1) |

M1 is committed as `crates/rcfd-fem/tests/sa_shell3_twist_restrained_f556.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test --release -p rcfd-fem --test sa_shell3_twist_restrained_f556`.

## Decision rule

For each part: **done** if each of its rows (A: E2'; B: C3', C7', N3', T1, K1; C: I1') holds in the registered run with no
amendment, B1, G1, L1 and P hold, and each of its mutations (A: M4; B: M1 to M3; C: M5) is caught by its registered check;
**partial** otherwise, naming the row that missed or was not run. A row whose run was not made is not met; a missed limit is
recorded with its number (rule 2). The proposal of F-420 says what it still lacks after part A; F-420 itself is done only
when its whole acceptance is met (every clause was met in ADR 0473; with part A done, the supplementary E2 is met for Shell3
on the reading (A)).

## Not covered

- The default CST Shell3 on a twisted strip: its E2 record stays a miss (4.05e-2); only the opt-in ANDES membrane is
  checked. No default changes.
- The closed form of arithmetic 1 neglects the warping inertia, the coupling of the pretwist with the warping restraint and
  the anticlastic curvature away from the root; it is a reference for the Hex20 within the 6e-2 of ADR 0483, not an exact
  solution.
- C3' does not bound the frequency difference by the backward error a priori; it relies on the estimate of arithmetic 3.
- The case-file keys of F-558 (`geometric_terms`) and of the warping unknown are F-625 (todo), not this work.

## Open questions for the maintainer

- **Q1. The Shell3 membrane of a twisted thin shell (scope, default).** (a) keep the CST default; E2 is met with the opt-in
  ANDES membrane (reading (A)), the CST record stays, and the warning of F-574 names ANDES; (b) make ANDES the default
  Shell3 membrane, which moves every default Shell3 result and its hashes. Recommendation (a). It changes a default, so it
  is not taken here (rule 6); reading (A) is the registered reading and the lead may refuse it.

## Amendment 1: the registered run with 8 shards (2026-12-16)

Written after the registration and before any run of a check of it, the local runs included; nothing above is changed. On
the maintainer's instruction of 2026-12-16 ("use more shards to speed up the gates"), passed on by the lead, the one
registered run is dispatched with `-f shards=8` in place of `-f shards=4`: `gh workflow run gate.yml --ref
gate/f420-shell3-twisted-strip -f os=windows-latest -f shards=8`. Its failed tests are read over the eight shards and
compared, as registered, with the set of the base run 49646095945 (four shards). No check, limit, test or mutation changes.

## Addendum 1: results of the local runs and the mutations (2026-12-16)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: 5d2cf8ae7 (this
registration, alone), d2bc2b17e (amendment 1), 8aaede7e9 (the test file, the code commit). The registered run (the gate) is
read in addendum 2; the decision is made there.

**Local run** at 8aaede7e9, once, release, `cargo test -p rcfd-fem --release --test sa_shell3_twist_restrained_f556 --
--nocapture` (log `S/run_local.log`, 2 passed, 4.0 s):

| Id | Measured | Limit | Result |
|---|---|---|---|
| C3' | 1.53e-10 (mode 1; the others at most 2.1e-11; the torsion 6.2e-13) | `<= 1e-8` | met |
| C7' twist 0 | 2.444e-3 (Hex20 228.083803 Hz, closed 228.642627 Hz) | `<= 6e-2` | met |
| C7' twist 15 deg | 1.038e-2 (298.017251 against 301.143323 Hz) | `<= 6e-2` | met |
| C7' base | 1.863e-2 (442.797470 against 451.201431 Hz) | `<= 6e-2` | met |
| C7' 0.5 mm | 2.072e-2 (393.767835 against 402.098533 Hz) | `<= 6e-2` | met |
| C7' 2 mm | 1.916e-2 (590.749349 against 602.286646 Hz) | `<= 6e-2` | met |
| N3' | `r` 1.941381 against 1.973392, 3.20e-2 | `> 1.5`, `<= 0.1` | met |
| T1 | a mode with `tau >= 0.8` in every run (indices 1, 2, 2, 3, 2); every mode below it `tau` 0.000000 | holds | met |
| K1 | 4.50e-6 | `<= 1e-3` | met |

The Hex20 frequencies equal those of ADR 0483 addendum 2 to the printed digits. L1: `cargo clippy -p rcfd-fem --all-targets
-- -D warnings` clean (exit 0). `cargo fmt -p rcfd-fem --check` cannot run on this machine: it stops with "The filename or
extension is too long. (os error 206)" (the command-line limit ADR 0653 records for rustfmt on Windows, here from the length
of the worktree path); `rustfmt --edition 2021 --check` of the new file is clean after one formatting pass, and the gate's
fmt step (per package, on a short path) is the check of record.

**Mutations** (copy `S/mut` of 8aaede7e9, `S/mutate.py`, `S/run_mut.sh`, target `S/target-mut`; logs `S/mut_*.log`). The
unmutated controls passed: the new file; `f1_andes_shell3_twisted_strip_campbell` with 2.97876e-3 (limit `4e-2`; E3: no
loss, lowest MAC 0.999708), the measured value of **E2'**; `a_n_lateral_torsional_buckling_of_the_i_beam` with A1 5.8879e-4
(limit `1e-2`), the measured value of **I1'**.

| Id | Caught by | Measured |
|---|---|---|
| M1 BD split `[a,b,d], [a,c,d]` | C3' | 4.18e-2 |
| M2 free closed form as the reference | C7' twist 0, N3' | 9.293e-2; 0.1323 |
| M3 C3' tolerance `1e-10` | C3' | 3.686e-8 (ADR 0483's number) |
| M4 Shell3 stiffness always CST | E2' (F1) | 4.413e-2 |
| M5 `my` from `m(0)` in `beam_warping.rs` | I1' (A1) | 2.18e14 |

Five of five caught by their registered checks. M1 is committed as
`crates/rcfd-fem/tests/sa_shell3_twist_restrained_f556.mutation.patch` (`git apply --check` clean at the head).
Deviation, disclosed: the first call of `S/mutate.py` (to make the committed patch in the worktree) failed on this Python's
`Path.write_text` (no `newline` argument) before writing anything; the script was corrected before the background run
reached M1, and each mutation log follows an "applied" line in `S/mut_summary.log`.

## Amendment 2: the registered run with 4 shards again (2026-12-16)

Written before any test of the registered run; nothing above is changed. The maintainer's later word of the same day ("keep
four shards for the pending runs"), passed on by the lead, withdraws amendment 1: the one registered run is dispatched with
`-f shards=4`, as the registration first said. A run with 8 shards, 49815529671 at 6f3eabe2f, had been dispatched under
amendment 1; it was cancelled while queued, its job `decide` cancelled and its test matrix never started (no test of any
shard ran), so it is not a run of the checks. The registered run is the one dispatched at the commit of this amendment. No
check, limit, test or mutation changes.

## Addendum 2: the registered run and the decision (2026-12-16)

Written after the registered run was read; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`).

**The run.** Gate run 49816279666 at 76f62143d (amendment 2), `windows-latest`, 4 shards, made once. The run 49815529671 of
amendment 1 was cancelled while queued (amendment 2); its job `complete` stayed queued after the cancel and was force-cancelled
at the lead's request, so that only the registered run held runners. Fmt and clippy succeeded in every shard; the test step
failed in every shard (as in the base). The branch `gate/f420-shell3-twisted-strip` was deleted from origin after the run was
read.

| Id | Line in the run's `test.log` | Result |
|---|---|---|
| C3', T1 to the run | `test c3p_ac_bd_congruence_converged ... ok` | met |
| C7', N3', T1, K1 | `test c7p_n3p_hex20_against_the_restrained_closed_form ... ok` | met |
| E2' | `test f1_andes_shell3_twisted_strip_campbell ... ok` (2.98e-3, addendum 1) | met |
| I1' | `test a_n_lateral_torsional_buckling_of_the_i_beam ... ok` (5.89e-4, addendum 1) | met |
| B1 | `git diff --name-only` ed79c1f70 to the head: the new test, its patch, this ADR, the three proposals | met |
| L1 | fmt and clippy steps of the run: success in each shard; local clippy clean | met |

**G1, the failed tests.** Base run 49646095945: `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`z3c_solid_files_accepted_and_no_violation` (twice). This run: the same four, and one more,
`n3_negative_control_a_shared_plain_write_is_read_partially` (`crates/rcfd-project/tests/write_new_f998.rs`, shard 1), which
panicked with "N3: no partial read: Counts { full: 101, partial: 0, sharing: 0, absent: 1981, other: 0 }". G1 as written is
therefore **missed**. The registration says such a failure is this work's miss until shown otherwise, with the evidence. The
evidence: the test is the negative control of ADR 0834, which needs a concurrent reader to meet a plain write half-done (a
race on the runner's file system); `crates/rcfd-project` is byte-identical between the base run's commit c7260ba40 and this
head (`git diff --stat` empty); `rcfd-project` does not depend on `rcfd-fem`, and this work changed no file under any `src/`;
in the gate run 49816701176 of the same hour (branch `gate/f1051-mode-shapes-to-wall`, the same `rcfd-project`) the same
test is `ok`. The extra failure is a timing miss of that negative control, not a result of this work.

**Decision by the registered rule.** Every row of each part held in the registered run with no amendment of a check or a
limit (amendments 1 and 2 changed only the shard count, before the run); B1 and L1 hold; each of M1 to M5 was caught. G1
holds only through its registered proviso (the one extra failure shown not to be this work's, above); P is reported below.
On that reading each part is **done**: A (F-420, E2' on the ANDES Shell3), B (F-556), C (F-558). If the lead reads G1
without its proviso, every part is **partial** for that row alone. Rule 2 kept: no test of this work was run again, no limit
changed.

P (at the head of this addendum's commit): `python scripts/roadmap_proposals.py check --start 1185` of the three files exit 0;
`python scripts/process_report.py --check` one failure, the generated `docs/adr/index.md` not current (rule 9, the lead's).

What was not run: `cargo fmt -p rcfd-fem --check` locally (os error 206, addendum 1; the gate's fmt step passed);
`docs_site` locally (the gate ran it: no failure of it in the run); `baseline_hashes` (no shared solver file touched).

## Open questions for the maintainer

- **Q1** of the registration, unchanged: (a) keep the CST default and meet E2 with the opt-in ANDES membrane, or (b) make
  ANDES the default Shell3 membrane (moves every default Shell3 result and its hashes). Recommendation (a).

## For the lead: roadmap entries

Proposed status of F-420, F-556 and F-558: done (on the reading of G1 above; partial otherwise). No follow-up item.

> F-420: ADR 1117, 2026-12-16, done: check E2 of ADR 0473 (the twisted strip as Shell3, Campbell table against Hex20, four tracks, four speeds, limit 4e-2) is met with the opt-in ANDES membrane of ADR 0466, 2.98e-3 with no loss and lowest MAC 0.9997, in the full gate run unamended (the existing test f1_andes_shell3_twisted_strip_campbell; the mutation that forces the CST membrane is caught at 4.41e-2); the default CST strip keeps its record e2_twisted_strip_shell3_known_miss at 4.05e-2, and every clause of the acceptance was met in ADR 0473.

> F-556: ADR 1117, 2026-12-16, done: the auxiliary checks of ADR 0483 that missed hold with their set-ups corrected and their limits carried over: C3' AC against BD at the modal tolerance 1e-12 agree within 1.5e-10 (limit 1e-8; at 1e-10 the 3.69e-8 of ADR 0483 returns), C7' the Hex20 first torsion against a closed form of the strip with the root warping restrained (EG = D c^3/12, derived) within 2.4e-3 at twist 0 and 2.1e-2 at worst over five set-ups (limit 6e-2), N3' ratio 1.9414 against 1.9734 (limit 0.1); the BD-split mutation MU4 is now caught (5 of 5 mutations caught); no library change.

> F-558: ADR 1117, 2026-12-16, done: the I-section clause (a4) is met by the opt-in warping unknown of ADR 0546 with the resultant terms of ADR 0508: the lateral-torsional buckling moment of ADR 0508's I beam at 16 elements is 5.89e-4 of the closed form (limit 1e-2) in the full gate run unamended (the existing test a_n_lateral_torsional_buckling_of_the_i_beam; the mutation that reads the moment from the axial force is caught); the record ltb_i_section_known_miss of the element without warping stays; the case-file key is F-625.
