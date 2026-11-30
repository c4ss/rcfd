# ADR 0907: F-635 registration: ADR 0574's checks of the warping unknown on the harmonic and transient paths, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-635 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0574's Addendum 1 (its run 1 and, for H3' and HW', its
run 2), not measured again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f635-warping-paths-unamended.md` ([the brief](briefs/f635-warping-paths-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f635-warping-paths-unamended`,
at the brief's commit 1837464f (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f635-warping-paths-unamended-scratch`. This is a further registration of roadmap item F-635;
its parent is [ADR 0574](0574-f635-registration-warping-unknown-on-the-harmonic-and-transient-paths.md), whose checks it
runs again. The matrices are those of
[ADR 0548](0548-f626-registration-warping-unknown-on-the-static-solve-modes-and-pre-stressed-modes.md). The form follows
[ADR 0904](0904-f397-registration-adr-0404-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-635 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The harmonic response of a fork-supported I beam under a harmonic end torque, and the transient twist of the same beam under a step torque, use the 14-unknown stiffness and mass of ADR 0548. The first torsional resonance equals sqrt((G J k^2 + E C_w k^4)/(rho I_p)) within 1e-3 at 16 elements; every result without the option bit-identical.

Its gap: "The resonance search against the modal eigenvalue missed its 1e-8 limit (1.1e-8 and 1.8e-8) because it stops
at the 1e-8 resonance pivot; with the pivot off it gives 1e-12 (amendment 2). Not built: warping inertia, pre-stress
(F-661), mode superposition and a case-file key."

The lead's decision of 2026-11-29 (in the brief): ADR 0574's checks are run again on main, with the resonance search
against the modal eigenvalue registered from the start in amendment 2's set-up (`resonance_pivot(0.0)`), its limit `1e-8`
unchanged, and no amendment, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). Warping inertia, pre-stress (F-661), mode superposition and a case-file key are not this work's; nor is any scope
ADR 0574 names as not covered.

ADR 0574's clauses and readings are taken unchanged: **a0** every limit registered (here, by this text); **a1** a
harmonic response on the 14-unknown stiffness and mass of ADR 0548; **a2** a transient twist under a step torque on the
same matrices; **a3** the first torsional resonance of the harmonic path within `1e-3` of `sqrt((G J k^2 + E C_w
k^4)/(rho I_p))`, `k = pi/L`, at 16 elements; **a4** every result without the option bit-identical. The readings of ADR
0574 ("What F-635 asks"): the full fork beam of ADR 0548 F4 (the I section `doubly_symmetric_i(0.1, 0.01, 0.18, 0.006,
5/6)`, steel, `L = 3`, 16 Beam2 elements); the torque at midspan (an end torque at a fork support goes into the reaction,
checked by HE; ADR 0574 Q1 option (a)); the resonance located by the secant search D5 on the harmonic solve; the option
being the functions `WarpingHarmonic` and `WarpingTransient` of `rcfd_fem::beam_warping`; the default paths B0 with B0r
of amendment 1 (the plain harmonic and transient paths refuse beams).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0574 in full (clauses and readings, D1 to D7,
arithmetic 1 to 4, the checks, the mutations, the decision rule, amendments 1 and 2, Addendum 1 and its questions, the
roadmap entries); ADR 0904 in full, for the form. On main (1837464f): `crates/rcfd-fem/tests/sa_beam_warping_f635.rs`
(560 lines, in full) and `crates/rcfd-fem/tests/sa_beam_warping_f635_bits.rs` (167 lines, in full). In
`crates/rcfd-fem/src/beam_warping.rs` (2577 lines; changed since ADR 0574 by later items, last by fd3cdee3, F-670):
lines 437 to 470 (`embed`), 1436 to 1485 (`augmented`, `stiffness_aug`, `mass_aug`), 1940 to 1980 (`reduced_dynamic`,
called by `WarpingHarmonic::new` at line 2154 with `what` = `"a harmonic analysis"` and by `WarpingTransient::new` at
lines 2422 and 2460 with `"the transient integrator"`), 2300 to 2330 (`WarpingHarmonic::response`: the undamped and
damped entries, line 2322, on the branch without a pre-stress, `gv` = `None`). The refusal of beams by
`harmonic_direct.rs` (line 634, `check_supported`) and `transient.rs` (line 454) and the text `beam::FOLLOW_UP`
(`beam.rs` line 39). ADR 0574's mutation script `w49i-work/f635-scratch/mutate.py` (the texts of Z1 to Z9). `verify_patch`
of `scripts/push_main.py`; the tolerance table [tolerances.md](../process/tolerances.md); the list of committed
`*.mutation.patch` files (122; none beside `sa_beam_warping_f635.rs`); the roadmap entry of F-635 (by a script).

Every mutation site of ADR 0574's `mutate.py` was looked for on main: the block `let k = stiffness_aug(model, &lay,
threads)?;` ... `let zero = vec![0.0; lay.dofs.n_equations()];` (lines 1964 to 1967, the sites of Z1, Z2, Z6, Z7 and Z8)
and the line `let v = C64::new(k - w2 * m, self.eta * k + omega * (self.alpha * m + self.beta * k));` (line 2322, the
sites of Z3, Z4, Z5 and Z9) are each found once with their old text. The strings that Z1, Z2 and Z6 to Z8 test
(`what.starts_with("a harmonic")`, `what.starts_with("the transient")`) still match the callers' `what`. The replacement
texts of Z1, Z2 and Z8 use `augmented`, `point_stiffness`, `crate::mass::consistent_with`, `embed`,
`beam::local_stiffness` and `beam::local_mass`, all on main with the signatures they had.

No arithmetic was done for this registration beyond the margins of the check table. No reference value is new: C3 and the
continuous modal series are computed inside the test file (ADR 0574 arithmetic 1 and 2).

## What main holds of ADR 0574's checks

All in `sa_beam_warping_f635.rs` unless named otherwise; the line is that of the call that records the row.

- **H2, H1, HB, H4, H5, H6, H6b, H7', H8, HE** (a1, a3): `h_harmonic_response` (line 273): H2 line 288, H1 line 294, HB
  line 307, H4 lines 318 and 319, H5, H6 and H6b line 358 (the three cases of lines 328 to 344), H7' line 367, H8 line
  378, HE line 385.
- **H3', HW'** (a1, a3; amendment 2's set-up, registered here from the start): `h3_hw_amended_search` (line 266, options
  `WarpingHarmonicOptions::new().resonance_pivot(0.0)` at line 268), through `h3_hw`: H3' line 224, HW' lines 241 and
  246. Its record `h3_hw_known_miss` (line 258, ignored, the default pivot) is not run.
- **TR1, TR2, TR4, TR3, TR3b, TR5'** (a2): `tr_transient_twist` (line 394): TR1 line 432, TR2 line 437, TR4 line 442,
  TR3 and TR3b line 465 (the cases of lines 449 to 454), TR5' line 479.
- **R** (the nine refusals): `r_refusals` (line 484), lines 497 to 557.
- **B0 with B0r** (a4): `sa_beam_warping_f635_bits.rs`, `b0_default_paths_keep_their_bits` (line 153): the ten digests of
  `BASE` (line 139), compared at line 166.

No new test is written: every clause has its test on main.

## Design

No design of its own. The design is ADR 0574 D1 to D7 with amendments 1 and 2; the code is the library on main and the
test files on main, none changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. T-1: `cargo test -p rcfd-fem --release --test sa_beam_warping_f635 --test sa_beam_warping_f635_bits --test
   sa_beam_warping_f598_bits --test sa_beam_warping_f626_bits -- --nocapture --test-threads=1` (the four tests of
   `sa_beam_warping_f635.rs` that are not ignored, the bit record of ADR 0574, and the bit records of ADR 0546 and ADR 0548
   that ADR 0574's Addendum 1 also ran).
2. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0574's, unchanged (H3' and HW' as amendment 2 set them, equal to H3's and HW's); estimates are its
measured numbers (Addendum 1); margins are limit over estimate (for a lower limit, estimate over limit; for TR2 the
nearer end of the band), "exact" where the row is exact or the estimate is zero. Kinds by rule 14. "Twist" is component 3
of node 8 under the midspan torque `T = 1000` N m.

| Id | Clause | Check (line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H2 | a1, a3 | line 288: the search D5 on `WarpingHarmonic` (undamped, default options), `abs(omega_r / sqrt(C3) - 1)` | `<= 1e-3` | the acceptance ("within 1e-3 at 16 elements"); ADR 0574 H2 | `3.56e-7` | 2.8e3 | code verification |
| H3' | a1, a3 | line 224: D5 with `resonance_pivot(0.0)`, `abs(s_r / lambda - 1)` against the torsional eigenvalue of `modal_analysis` | `<= 1e-8` | ADR 0574 H3 and amendment 2 H3'; tolerance table, "Same discrete problem by two routes" | `9.7e-13` | 1.0e4 | code verification |
| HW' | a1 | lines 241, 246: as H3' with the warping held at both ends, against the held eigenvalue; the held eigenvalue over the free | `<= 1e-8`; `> 1.2` | ADR 0574 HW and amendment 2 HW'; as H3' | `8.6e-14`; `2.601` | 1.2e5; 2.2 | code verification |
| H1 | a1 | line 294: undamped twist at `0.5 sqrt(C3)` against the continuous series, relative | `<= 1e-5` | ADR 0574 H1 | `1.36e-6` | 7.4 | solution verification |
| H4 | a1 | lines 318, 319: `omega = 0` against `solve_static`, `max abs(X - u) / max abs(u)`; every imaginary value 0 | `<= 1e-10`; exact | ADR 0574 H4; tolerance table, "Same discrete problem by two routes" | `2.7e-13`; exact | 3.7e2; exact | code verification |
| H5 | a1 | line 358: loss factor `0.02` at `sqrt(C3)`, `abs(X / X_c - 1)` against the series | `<= 2e-4` | ADR 0574 H5 | `3.62e-5` | 5.5 | solution verification |
| H6 | a1 | line 358: Rayleigh `zeta = 0.02` at `sqrt(C3)`, as H5 | `<= 1e-4` | ADR 0574 H6 | `1.82e-5` | 5.5 | solution verification |
| H6b | a1 | line 358: both at `0.5 sqrt(C3)`, as H5 | `<= 1e-5` | ADR 0574 H6b | `1.36e-6` | 7.4 | solution verification |
| H7' | a1 | line 367: control, D5 with `WarpingSection::saint_venant()`, `abs(omega_r / sqrt(C3) - 1)` | `> 0.1` | ADR 0574 amendment 1 H7' | `0.194` | 1.9 | code verification |
| H8 | a3 | line 378: H2 at 8 elements | `<= 1e-4` | ADR 0574 H8 | `5.79e-6` | 17 | solution verification |
| HB | a1 | line 307: bending components of the H1 response over the largest twist | `<= 1e-10` | ADR 0574 HB | 0 | exact | code verification |
| HE | a1 | line 385: the torque on the end node `xl` at `0.5 sqrt(C3)`, every value of the response | exact zero | ADR 0574 HE | exact | exact | code verification |
| TR1 | a2 | line 432: Newmark, `dt = T_1/400`, 800 steps from rest, `max_n abs(phi_n - phi_c(t_n)) / phi_c,static` against the series | `<= 1.5e-2` | ADR 0574 TR1 | `5.37e-3` | 2.8 | solution verification |
| TR2 | a2 | line 437: the largest twist of TR1 over the continuous static twist | in `[1.9, 2.05]` | ADR 0574 TR2 | `1.9775` | 1.04 | solution verification |
| TR3 | a2 | line 465: mass-proportional damping `alpha = 2 sqrt(C3)`, 1592 steps, the final twist against `solve_static` | `<= 1e-5` | ADR 0574 TR3 | `3.26e-7` | 31 | code verification |
| TR3b | a2 | line 465: TR3 with the warping held at both ends | `<= 2e-5` | ADR 0574 TR3b | `2.07e-6` | 9.7 | code verification |
| TR4 | a2 | line 442: TR1, `max_n abs(E_n / E_0 - 1)` | `<= 1e-9` | ADR 0574 TR4 | `3.1e-13` | 3.2e3 | code verification |
| TR5' | a2 | line 479: control, TR1 with `saint_venant()` | `> 0.5` | ADR 0574 amendment 1 TR5' | `3.27` | 6.5 | code verification |
| R | a1, a2 | lines 497 to 557: nine refusals, each with its key (`"warping"`, `"constraint"`, `"damping"`, `"frequency"`, `"harmonic load"`, `"frequency"`, `"load pattern"`, `"constraint"`, `"initial state"`) | exact | ADR 0574 R | exact | exact | code verification |
| B0 | a4 | `sa_beam_warping_f635_bits.rs` line 166: the ten digests (three refusals of the plain paths, plain modes, the ADR 0548 static solve and modes) against `BASE` | equal (bit) | ADR 0574 B0 with B0r (amendment 1); tolerance table, "Bit-identity of default output" | exact | exact | unchanged default output |
| B1 | a4 | T-1: `sa_beam_warping_f598_bits.rs` and `sa_beam_warping_f626_bits.rs` pass | pass | ADR 0574 Addendum 1 (the ADR 0546 and ADR 0548 bit records); rule 3 | pass | exact | unchanged default output |
| L | a4 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | exact | unchanged default output |
| G1 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unchanged | passes | rule 3; the brief | passes | exact | unchanged default output |
| S1 | a4 | `git diff 1837464f --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_beam_warping_f635.mutation.patch` | as stated | rule 3 | as stated | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (C3 and the series are closed forms of
the Vlasov model).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again. The whole `rcfd-fem` suite of ADR 0574's
"Other runs" is not run (rule 7: the lead's push script and the full run do that).

## Negative controls and planned mutations

Controls, ADR 0574's, all in T-1: H7' and TR5' (the Saint-Venant section on the same element misses C3 and the series:
the checks see the warping stiffness), HW' second part (the restraint acts), HE (the end-torque reading), HB (no spurious
coupling). They are rows of the table above.

The mutations are ADR 0574's Z1 to Z9 with the replacement texts of its `mutate.py`, each an exact replacement of the
single occurrence of its site in `crates/rcfd-fem/src/beam_warping.rs` (lines of 1837464f):

| Id | Mutation (site) | Must be caught by (at least one of) |
|---|---|---|
| Z1 | lines 1964 to 1965: the harmonic mass without `M14 - M12` (the six-unknown mass embedded, when `what` starts with `"a harmonic"`) | H1, H2, H3', H8, or a refusal inside one of their computations |
| Z2 | the same site: the harmonic stiffness without `K14 - K12` | H1, H2, H3', H4 |
| Z3 | line 2322: `+ omega^2 M` in `A` | H1, H2 |
| Z4 | line 2322: the loss factor on the mass term (`self.eta * w2 * m`) | H5, H6b |
| Z5 (committed, rule 16) | line 2322: the Rayleigh `beta K` term omitted (`0.0 * self.beta * k`) | H6, H6b |
| Z6 | line 1966: the restrained warping equations not eliminated in the harmonic solve | HW' |
| Z7 | line 1966: the restrained warping equations not eliminated in the transient solve | TR3b |
| Z8 | lines 1964 to 1965: the transient on the six-unknown mass embedded | TR1, or a refusal inside its computation |
| Z9 | line 2322: the sign of the imaginary part flipped | H5, H6 |

ADR 0574's run found Z4 caught by H6b only and Z6 by HW' (its amended check); HW' is registered here from the start, so
a catch by HW' counts. Z5 is committed as `crates/rcfd-fem/tests/sa_beam_warping_f635.mutation.patch` (made with `git
diff`), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
sa_beam_warping_f635 h_harmonic_response`, on one line in the file (the test exists, is not ignored, and holds H6 and H6b).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and the change checked with `git diff --stat` in the
copy (a git repository made there for that), all built in the copy's `target/mutation`. The unmutated copy is run first.
For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --test sa_beam_warping_f635 --
--nocapture --test-threads=1`. The rows that print `MISSED` and the tests that fail are recorded. A mutation is caught by
a row if that row prints `MISSED`, or if the test stops (a panic, an `unwrap` of a refused call) inside the computation of
that row's measure before the row prints. Z5 is applied in the copy by `git apply` of the committed patch, and its first
line's command is run there as well. A mutant that does not compile is not a run and is reported. Separately, every
committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 2; 0; 150000

(Expected done: the library and the test files are those on main, and the resonance search is registered on amendment
2's set-up from the start. Two heavy runs: the first release build of `rcfd-fem`'s test files and of `rcfd-api` for G1 in
a fresh target folder, and the mutation series of ten builds in the copy. No question for the maintainer expected. Bytes
to read: the reading list 48505, the two test files 32000, the parts of `beam_warping.rs` 15000, ADR 0904 30000, the
mutation script and the scripts.)

## Decision rule

- **done** for F-635 (the brief's rule): every clause a0 to a4 holds in its single registered run with no amendment of this
  registration, that is every row H1 to H8, H6b, H3', HW', HB, HE, TR1 to TR5', TR3b, R met and the controls H7', TR5'
  as expected; the defaults bit-identical (B0, B1, L, G1, S1); and each of Z1 to Z9 caught by at least one registered
  check of its list.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the test files do not compile on main), or H2, TR1 or B0 missed.

## Open questions for the maintainer

None at registration. The scope questions of ADR 0574 (Q1 the reading of "end torque", taken as (a); Q2 a pre-stress on
the warping harmonic path, now F-661; Q3 a library search without the pivot) are outside this work by the brief and are
not reopened.

## What is not covered

- What ADR 0574 lists under "Limits (not covered)": no warping inertia, no mode-superposition harmonic, no base motion,
  dashpots, per-material loss factors or viscoelastic material, no pre-stress on the warping harmonic path in ADR 0574's
  checks, no nonlinear transient, no transformation path, the skyline factor only, no case-file key.
- The ignored record `h3_hw_known_miss` (the default pivot): not run.
- ADR 0574's whole-crate run (`cargo test -p rcfd-fem --release`): not run, as stated under "Checks".

## Addendum 1: results (2026-11-30)

Commits: the registration 9c1c818b (alone); the committed mutation Z5, 5489b3cf (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, L and G1, with fmt,
clippy, S1 and the patch check, were made once each at 5489b3cf by one script (log
`f635-warping-paths-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| H2 (acceptance) | `<= 1e-3` | `3.5623e-7` (`241.07708` against `241.07699` rad/s, 2 secant steps) | yes |
| H3' | `<= 1e-8` | `9.6678e-13` (3 steps; torsional mode 2, `58118.1579`) | yes |
| HW' | `<= 1e-8`; `> 1.2` | `8.5709e-14` (3 steps); `2.600757` | yes |
| H1 | `<= 1e-5` | `1.3568e-6` | yes |
| H4 | `<= 1e-10`; exact | `2.6696e-13`; every imaginary value 0 | yes |
| H5 | `<= 2e-4` | `3.6193e-5` | yes |
| H6 | `<= 1e-4` | `1.8227e-5` | yes |
| H6b | `<= 1e-5` | `1.3612e-6` | yes |
| H7' (control) | `> 0.1` | `0.19381` (5 steps) | yes |
| H8 | `<= 1e-4` | `5.7893e-6` | yes |
| HB | `<= 1e-10` | 0 | yes |
| HE | exact zero | every value 0 | yes |
| TR1 (acceptance) | `<= 1.5e-2` | `5.3685e-3` | yes |
| TR2 | in `[1.9, 2.05]` | `1.977538` | yes |
| TR3 | `<= 1e-5` | `3.2642e-7` (1592 steps) | yes |
| TR3b | `<= 2e-5` | `2.0671e-6` | yes |
| TR4 | `<= 1e-9` | `3.1486e-13` | yes |
| TR5' (control) | `> 0.5` | `3.2735` | yes |
| R | exact | nine refusals, each with its key | yes |
| B0 | equal (bit) | the ten digests equal to `BASE` (the plain harmonic and transient paths still refuse Beam2 with `NotYetSupported`, `"a follow-up of ADR 0417"`) | yes |
| B1 | pass | `sa_beam_warping_f598_bits` 1 passed; `sa_beam_warping_f626_bits` 1 passed | yes |
| L | passes | `rcfd-fem --lib`: 17 passed, 1 ignored | yes |
| G1 | passes | `baseline_hashes`: 3 passed, 1 ignored (its own), the file unchanged | yes |
| S1 | the patch file only | `git diff 1837464f --stat -- crates`: `crates/rcfd-fem/tests/sa_beam_warping_f635.mutation.patch`, 14 lines | yes |

T-1: `sa_beam_warping_f635` 4 passed, 1 ignored (`h3_hw_known_miss`, not run); the three bit records 1 passed each. Every
measured value is within 1 percent of ADR 0574's. `python scripts/fmt_check.py rcfd-fem`: 386 target files in 10
batches, exit 0. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 123 committed
`*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 5489b3cf with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed one changed line of `beam_warping.rs` before each run; one
compile of `rcfd-fem` in each log `mut_*.log`, no mutant failed to compile; the unmutated copy passed first, 4 passed; the
copy clean after each; each run once; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by (one of) | Caught by | As registered |
| --- | --- | --- | --- |
| Z1 harmonic mass without `M14 - M12` | H1, H2, H3', H8 | H1 (`2.1e-3`), H2 (`3.2e-3`), H3' (`6.4e-3`), HW', H5, H6, H6b, H8 (`1.3e-2`), R (the eigenvalue response accepted) | yes |
| Z2 harmonic stiffness without `K14 - K12` | H1, H2, H3', H4 | H1 (`1.06`), H2 (`0.18`), H3' (`0.33`), HW', H4 (the `omega = 0` solve refused as a resonance at a warping unknown, line 311), R | yes |
| Z3 `+ omega^2 M` | H1, H2 | H1 (`0.39`), H2 (NaN), H3', HW', H5, H6, H6b, H7', H8, R | yes |
| Z4 loss factor on the mass term | H5, H6b | H6b (`2.0e-2`) only, as in ADR 0574 | yes |
| Z5 Rayleigh `beta K` omitted (committed) | H6, H6b | H6 (`1.0`), H6b (`1.3e-2`); the patch's own command failed (exit 101) | yes |
| Z6 restraint not eliminated (harmonic) | HW' | HW' (`0.62`) | yes |
| Z7 restraint not eliminated (transient) | TR3b | TR3b (`1.08`) | yes |
| Z8 transient on the six-unknown mass | TR1, or a refusal | TR1: `WarpingTransient::new` refused (`"mass matrix"`, pivot 0 at equation 111) at line 408 inside TR1's set-up | yes |
| Z9 imaginary sign flipped | H5, H6 | H5 (`2.0`), H6 (`2.0`), H6b | yes |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. The ignored record `h3_hw_known_miss` was not run (as registered);
ADR 0574's whole-crate run, as stated under "Checks". `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

Size (actual): done; 0; 2; 0; 160000

**Decision by the registered rule: done.** Every clause a0 to a4 holds in its single registered run with no amendment:
every row met, the resonance search against the modal eigenvalue on amendment 2's set-up registered from the start
(`9.7e-13` and `8.6e-14` against `1e-8`); the controls as expected; the defaults bit-identical (B0, B1, L, G1, S1); each
of Z1 to Z9 caught by a registered check of its list.

### Open questions for the maintainer

None. Nothing came up in the runs.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0907, 2026-11-30, done: ADR 0574's checks run again on main as registered, with the resonance search against the modal eigenvalue on amendment 2's set-up (resonance pivot off) from the start, limit 1e-8 unchanged, no amendment and no change of library or test; first torsional resonance 3.6e-7 from sqrt((G J k^2 + E C_w k^4)/(rho I_p)) at 16 elements (limit 1e-3), against the modal eigenvalue 9.7e-13 free and 8.6e-14 held, step-torque transient 5.4e-3 of the static twist (limit 1.5e-2), energy 3.1e-13; ten default digests and baseline hashes unchanged; 9 of 9 mutations caught.
