# ADR 0908: F-654 registration: ADR 0569's checks of the spinning free ring of shells, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-654 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0569's addendum (its runs 1 and 2), not measured
again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f654-spinning-shell-whirl-unamended.md` ([the brief](briefs/f654-spinning-shell-whirl-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f654-spinning-shell-whirl-unamended`, at the brief's commit 1837464f (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f654-spinning-shell-whirl-unamended-scratch`. This is a further registration
of roadmap item F-654; its parent is
[ADR 0569](0569-f654-registration-independent-whirl-reference-for-spinning-shells.md), whose checks it runs again. The
form follows [ADR 0904](0904-f397-registration-adr-0404-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-654 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The forward and backward whirl frequencies of a spinning thin shell of revolution (a flat annular plate clamped at its inner radius, or a free thin ring) from RotatingSector::whirl_modes with Shell4 and Shell3 against a closed form derived or cited in the ADR, at three speeds up to half the first frequency: within the registered discretisation error at two meshes, the observed order within 0.5 of the expected one, and the split of each nodal-diameter pair within 1e-2 relative; models without shells keep their bits.

Its gap: "The rotary block of the shell Coriolis matrix (zero on a band) has no independent reference yet; follow-up F-657
(spinning annular disc). Run 1 missed the backward whirl-number check and the no-Coriolis negative control (3.6e-9
against 1e-10), met by amendment."

The lead's decision of 2026-11-29 (in the brief): ADR 0569's checks are run again on main, with the backward whirl-number
check and the negative control registered from the start in their amended form, limits unchanged; the rotary block's
reference (F-657) is not this work's, and there is no amendment, on the maintainer's standing instruction of 2026-11-26
(go with the recommended option always). Scope ADR 0569 names as not covered is not this work's.

**Reading of "the negative control in its amended form".** ADR 0569 amendment 1 corrected one check, KA (the reference's
whirl number of the backward member, `+2 W V / (W^2 + V^2)` at the negative root), by the tests
`ring_shell4_whirl_after_amendment_1` and `ring_shell3_whirl_after_amendment_1`. It gave NC1 no corrected form: "NC1 gets
no corrected test (its set-up was not defective; its limit was)", and "The limit is not changed: NC1 stays a miss". The
gap's words "met by amendment" fit KA only; NC1 was never met. On main NC1 exists only as the ignored record
`nc1_no_split_without_coriolis_known_miss`, with the limit `1e-10` intact. With the limit unchanged, as the brief requires,
NC1 is registered here as that record, run once by name, and it is **expected to miss** (estimate `3.6e-9`, the dense
solver's rounding as ADR 0569 diagnosed it). No new limit is invented for it: a limit chosen now would be chosen after
seeing run 1's numbers. The question is left open (below), not taken: by rule 6 it changes the status of the item.

ADR 0569's clauses are kept as it numbered them: a0 every limit registered, a1 the forward and backward whirl of the free
thin ring from `RotatingSector::whirl_modes` with Shell4 and Shell3, a2 against the closed form of its D3, a3 three
speeds up to half the first frequency, a4 within the registered discretisation error at two meshes, a5 the observed order,
a6 the split of each nodal-diameter pair, a7 models without shells keep their bits. Its readings, its design D1 to D6 and
its arithmetic 1 to 7 are taken unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0569 in full (clauses, D1 to D6, the checks, the
controls, the mutations, the decision rule, arithmetic, limits, amendment 1, addendum 1 and its questions); ADR 0904 in
full, for the form. On main (1837464f): `crates/rcfd-fem/tests/sa_ring_whirl_shells.rs` (485 lines, in full; last changed
by 5b0fd131, ADR 0569). In the library: `shell.rs` lines 665 to 695 (`local_geometric_stiffness`, its `for c in 0..3 {`
at line 677, and `element_geometric_stiffness`), 750 to 790 (`local_spin_softening_mass`, its `(density * t, density` at
line 755, and `element_spin_softening_mass`), 852 to 960 (`model_spin_softening_mass`, `coriolis_factors` ending
`[x, xw, wx, wxw]` at line 891, `local_coriolis`, `element_coriolis`, `model_coriolis`); `shell3.rs` lines 765 to 790
(`local_coriolis`, its `= mt * s * x[c][d];` at line 779, taking `x` from `shell::coriolis_factors`);
`rotating/whirl.rs` lines 60 to 100 (the Coriolis assembly that sends Shell4 to `shell::model_coriolis` and Shell3 to
`shell3::element_coriolis` with the shells option), 905 to 1025 (`RotatingSector::whirl_modes`, `whirl_at`, the dense
branch with `2.0 * omega * v` at line 1017); `rotating/whirl/sparse.rs` lines 30 to 37 (`sparse_for`) and `rotating.rs`
line 218 (the default `WhirlSolver::Dense`); `geometric_struct.rs` lines 225 to 345 (the dispatch of the geometric
stiffness and spin-softening mass per kind). ADR 0569's scratch script `w49i-work/f654-scratch/mutate.py` (the texts of
MU1 to MU6). `verify_patch` of `scripts/push_main.py`; the tolerance table [tolerances.md](../process/tolerances.md); the
list of committed `*.mutation.patch` files (none beside `sa_ring_whirl_shells.rs`); the roadmap entry of F-654 (by a
script).

**Reachability of the mutation sites.** The ring tests build `BlockProperty::shell(T)` blocks (no layup), the default
options (`WhirlSolver::Dense`, at most 288 reduced unknowns), and call `RotatingSector::whirl_modes`. So Shell4 takes its
Coriolis matrix through `model_coriolis`, `element_coriolis`, `local_coriolis` and `coriolis_factors` (MU1, MU2: line
891); Shell3 through `shell3::local_coriolis` (line 779, MU6), which takes `x` from the same `coriolis_factors` (MU1,
MU2); the sector's dense branch builds `G` at line 1017 (MU3; the line 829 of the same text belongs to the full part's
`whirl_at`, which these tests do not call); the Shell4 spin-softening mass goes through `model_spin_softening_mass` to
`element_spin_softening_mass` and `local_spin_softening_mass` (line 755, MU4; line 613 of the same text is
`local_mass`); set F's Shell4 geometric stiffness goes through `element_geometric_stiffness` to
`local_geometric_stiffness` (line 677, MU5). Each site is found with ADR 0569's old text; MU3, MU4 and MU5 by line,
because their texts occur more than once.

No arithmetic was done for this registration beyond the margins of the check table. No reference value is new: the
closed form is ADR 0569 D3 (derived there from first principles), computed inside the test file.

## What main holds of ADR 0569's checks

All in `crates/rcfd-fem/tests/sa_ring_whirl_shells.rs`; the line is that of the call that records the row.

- **RF1, RF2** (a2, the controls of the reference code): `rf_reference_code` (line 209): RF1 line 220, RF2 line 236.
- **WF4, SP4, KA4, DI4, OD4** (a1 to a6, Shell4): `ring_shell4_whirl_after_amendment_1` (line 460), through
  `ring_against_closed_form` (line 398) with `amended = true`: WF lines 415 and 416, SP line 417, KA lines 418 and 419, DI
  line 420, OD line 434. The backward whirl number is that of `reference_amended` (line 192), registered here from the
  start.
- **WF3, SP3, KA3, DI3, OD3** (Shell3): `ring_shell3_whirl_after_amendment_1` (line 465), the same lines.
- **NC1** (the control of a6): the ignored record `nc1_no_split_without_coriolis_known_miss` (line 471), row at line 481.
- The run-1 records `ring_shell4_whirl_against_the_closed_form_known_miss` and
  `ring_shell3_whirl_against_the_closed_form_known_miss` (the defective backward sign) are not run.

No new test is written: every clause has its test on main.

## Design

No design of its own. The design is ADR 0569 D1 to D6 with amendment 1's backward whirl number; the code is the library on
main and the test file on main, neither changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. T-1: `cargo test -p rcfd-fem --release --test sa_ring_whirl_shells -- --nocapture --test-threads=1` (the three tests
   that are not ignored).
2. T-2: `cargo test -p rcfd-fem --release --test sa_ring_whirl_shells -- --ignored --exact
   nc1_no_split_without_coriolis_known_miss --nocapture` (NC1 alone; a failure here is the registered outcome of a miss,
   not a failed run).
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0569's, unchanged; estimates are its measured numbers (run 2 for the KA backward member, run 1 for NC1,
both runs for the rest, which were identical); margins are limit over estimate (for a lower limit, estimate over limit).
`Delta = 2 pi / (32 n_c)`; coarse `n_c = 4`, fine `n_c = 8`. Kinds by rule 14.

| Id | Clause | Check (line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| RF1 | a2 | line 220: the lariat (`EI = 0`, set F), `abs(omega_b / (n Omega) - 1)`, `n = 2, 3`, three speeds | each `<= 1e-12` | ADR 0569 RF1; tolerance table, "Same discrete problem by two routes" (rounding only) | `2.2e-16` | `4.5e3` | code verification |
| RF2 | a2 | line 236: `EA` times `1e8` against the inextensional closed form, both sets, all speeds | each `<= 1e-8` | ADR 0569 RF2 | `9.6e-14` | `1.0e5` | code verification |
| WF4 | a1, a2, a4 | lines 415, 416: Shell4, `abs(e_lo)`, `abs(e_hi)`, both meshes, both sets, three speeds, `k = 2, 3` | each `<= 0.25 (k Delta)^2` (coarse `2.4e-3` / `5.4e-3`, fine `6.0e-4` / `1.36e-3`) | ADR 0569 WF4 (twice its D6 estimate) | coarse `2.07e-3` / `2.87e-3`, fine `5.0e-4` / `6.9e-4` | 1.16 / 1.88, 1.2 / 1.97 | solution verification |
| WF3 | a1, a2, a4 | as WF4, Shell3 | each `<= 0.5 (k Delta)^2` (coarse `4.8e-3` / `1.08e-2`, fine `1.2e-3` / `2.7e-3`) | ADR 0569 WF3 | coarse `1.69e-3` / `2.35e-3`, fine `4.1e-4` / `5.6e-4` | 2.8 / 4.6, 2.9 / 4.8 | solution verification |
| OD4, OD3 | a5 | line 434: the observed order `p` of each of the 24 frequencies per kind, `abs(p - 2)` | each `<= 0.5` | the acceptance ("within 0.5 of the expected one"); ADR 0569 D6 (order 2) | `0.052` / `0.057` | 9.6 / 8.8 | solution verification |
| SP4, SP3 | a6 | line 417: `abs(d)`, the split against the reference split, 24 cases per kind | each `<= 1e-2` | the acceptance ("within 1e-2 relative") | `1.27e-3` | 7.9 | solution verification |
| KA4, KA3 | a1 | lines 418, 419: `abs(kappa / kappa_ref - 1)` of both members, the backward one by amendment 1's formula, 24 cases per kind | each `<= 1e-2` | ADR 0569 KA | `1.27e-3` | 7.9 | solution verification |
| DI4, DI3 | a1 | line 420: `omega_lo` `Forward` with `tau >= 0.99`, `omega_hi` `Backward` with `tau <= -0.99`, `omega_3 >= 1.5 omega_b` | as stated | ADR 0569 DI (the signs of its D3) | `tau = +1.000000` / `-1.000000`; `omega_3 / omega_b >= 2.04` / `1.99` | exact; 1.36 / 1.33 | code verification |
| NC1 | a6 (control) | line 481: set S without Coriolis, coarse, `Omega_3`, `k = 2, 3`, each kind: `abs(omega_hi / omega_lo - 1)` | each `<= 1e-10` | ADR 0569 NC1 (its estimate: a double eigenvalue resolved to rounding) | `8.8e-10`, `2.0e-10` (Shell4), `3.6e-9`, `9.7e-11` (Shell3) | 0.11, 0.50, 0.028, 1.03 | code verification |
| L | a7 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| G1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unchanged | passes | rule 3; ADR 0569 B2 | passes | 1 | unchanged default output |
| G2 | a7 | `cargo test -p rcfd-cli --release --test docs_site` | passes | rule 7; ADR 0569 B2 | passes | 1 | unchanged default output |
| S1 | a7 | `git diff 1837464f --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_ring_whirl_shells.mutation.patch` | as stated | rule 3; tolerance table, "Bit-identity of default output" (no library byte changes) | as stated | 1 | unchanged default output |

NC1 is expected to miss three of its four cases (margins below 1): the estimate is run 1's measured number on the same
code. It is registered because the brief asks for the control with its limit unchanged; its miss is held by the
existing record, which already carries the limit and the numbers.

No row is of kind validation: the item claims no agreement with a measured case (the reference is a closed form).

ADR 0569's B1 (every `rcfd-fem` test) is not run: rule 7 leaves the whole crate's integration tests to the lead's push
script and the full run; L, S1 (no library byte changes) and T-1 stand for it. Beside these, by rule 7: `python
scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose
`tests/` gets the patch file; no source of it changes), `python scripts/roadmap_proposals.py check` on the proposal file,
and `python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: NC1 (above), and RF1 and RF2, the controls of the reference code (ADR 0569, "Negative controls").

The mutations are ADR 0569's MU1 to MU6 with the replacement texts of its `mutate.py`, each an exact replacement of a
single occurrence (lines of 1837464f). The catchers required are those ADR 0569's run found (its addendum); the checks it
also expected but that did not move (KA for MU2 and MU3: `kappa` is computed with the same `C` and does not depend on the
factor of `G`) are not required, as ADR 0569 explained.

| Id | Mutation (site) | Must be caught by (at least one of) |
|---|---|---|
| MU1 | `shell.rs` line 891: the translation block zero (`[x, xw, wx, wxw]` becomes `[[[0.0; 3]; 3], xw, wx, wxw]`), both kinds | SP, KA, DI |
| MU2 (committed, rule 16) | `shell.rs` line 891: the translation block negated (every entry of `x` in the returned array with its sign changed, ADR 0569's text), both kinds | DI |
| MU3 | `rotating/whirl.rs` line 1017: `G = Omega C` (`2.0 * omega * v` becomes `omega * v`) | SP, WF |
| MU4 | `shell.rs` line 755: the Shell4 spin-softening mass zero (`(density * t, density` becomes `(0.0 * density * t, 0.0 * density`) | WF4 |
| MU5 | `shell.rs` line 677: the Shell4 geometric stiffness without the local normal component (`for c in 0..3 {` becomes `for c in 0..2 {`) | WF4 (set F) |
| MU6 | `shell3.rs` line 779: the Shell3 Coriolis translation block halved (`= mt * s * x[c][d];` becomes `= 0.5 * mt * s * x[c][d];`) | SP3, KA3 |

MU2 is committed as `crates/rcfd-fem/tests/sa_ring_whirl_shells.mutation.patch` (made with `git diff`), first line `#
expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_ring_whirl_shells
ring_shell4_whirl_after_amendment_1`, on one line in the file. It is the mutation only DI sees, so the committed patch
keeps the wave-sense check guarded; the existing `sa_rotating_cyclic_shells.mutation.patch` touches another part of the
same function (the rotary block) and is checked to still apply beside it.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and the change checked with `git diff --stat` in the
copy (a git repository made there for that), all built in the copy's `target/mutation`. Files are written with
`open(p, "w", newline="")`. The unmutated copy is run first. For each mutation, once: `cargo test -p rcfd-fem --release
--target-dir target/mutation --test sa_ring_whirl_shells after_amendment_1 -- --nocapture --test-threads=1`. The rows that
print `MISSED` are recorded by check. A mutation is caught by a row if that row prints `MISSED`, or if the test stops
(a panic) inside the computation of that row's measure before the row prints. MU2 is applied in the copy by `git apply` of
the committed patch, and its first line's command is run there as well. A mutant that does not compile is not a run and is
reported. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git
apply --check`).

## Size

Size (agent): partial; 1; 1; 1; 130000

(Expected partial: NC1 is expected to miss with its limit unchanged; every other row is expected to hold. One further
registration expected, under F-654 by rule 13, if the maintainer takes the recommendation of question 1. One heavy run: the
first release build of `rcfd-fem`'s test file and of `rcfd-api` for G1 in a fresh target folder. One question. Bytes to
read: the reading list 50774, the test file 20000, the library parts 40000, ADR 0904 30000.)

## Decision rule

- **done** for F-654 (the brief's rule): every row RF1 to S1, NC1 included (ADR 0569 counted it among the checks of a6 and
  its rule required every check met), holds in its single registered run with no amendment of this registration; the
  defaults bit-identical (L, G1, G2, S1); and each of MU1 to MU6 caught by at least one registered check as the mutation
  table requires.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact;
  NC1's record already holds it), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the test file does not compile on main).

## Open questions for the maintainer

1. NC1 (left open by rule 6: it decides the status of the item). The limit `1e-10` of the no-Coriolis control was a
   rounding estimate that left out the span of the dense solver's spectrum (ADR 0569 amendment 1: `omega_max` up to
   `2.3e7` rad/s against `omega_lo ~ 1e2`). With the limit unchanged it cannot be met on this set-up, so F-654 cannot be
   done by its own checks. Options: (a) keep F-654 partial with NC1 held by its record, and issue a follow-up registration
   under F-654 (rule 13) whose control has a limit derived before its run from what the control is for, that the split
   without `G` is negligible beside the split with it (for example a fraction of the smallest registered relative split,
   with its derivation), the old record kept; (b) the maintainer judges NC1 a control, not a clause of the acceptance, and
   counts F-654 done when every other row holds; (c) leave F-654 partial with no further work. Recommendation: (a), since
   it closes the item by a registered check and changes no limit after a run.

## What is not covered

- What ADR 0569 lists under "Limits (what is not covered)": the rotary block and the layup coupling of the shell Coriolis
  matrix (F-657), the library's own centrifugal pre-stress of a free ring, `nu != 0`, the stationary frame, the sparse whirl
  solvers, split modes and whirl state with shells, the Shell4 ANDES membrane, warped facets.
- The run-1 records `ring_shell4_whirl_against_the_closed_form_known_miss` and
  `ring_shell3_whirl_against_the_closed_form_known_miss`: not run.
- ADR 0569's B1 (the whole crate): not run, as stated under "Checks".

## Addendum 1: results (2026-11-30)

Commits: the registration a457dabc (alone); the committed mutation MU2, 8c979a04 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, T-2, L and G1, with
fmt, clippy, S1 and the patch check, were made once each at 8c979a04 by one script (log
`f654-spinning-shell-whirl-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| RF1 | each `<= 1e-12` | worst `2.2204e-16` | yes |
| RF2 | each `<= 1e-8` | worst `9.6034e-14` | yes |
| WF4 coarse | `2.41e-3` / `5.42e-3` (`k = 2` / `3`) | worst `2.0714e-3` / `2.8656e-3` | yes |
| WF4 fine | `6.02e-4` / `1.36e-3` | worst `5.0181e-4` / `6.9130e-4` | yes |
| WF3 coarse | `4.82e-3` / `1.08e-2` | worst `1.6943e-3` / `2.3485e-3` | yes |
| WF3 fine | `1.20e-3` / `2.71e-3` | worst `4.0857e-4` / `5.6431e-4` | yes |
| OD4 / OD3 | each `abs(p - 2) <= 0.5` | `p = 2.0439 .. 2.0515` / `2.0479 .. 2.0572` | yes |
| SP4 / SP3 | each `<= 1e-2` | worst `1.2703e-3` / `1.2678e-3` (coarse `k = 3`); fine `<= 3.08e-4` | yes |
| KA4 / KA3 | each `<= 1e-2` | worst `1.2703e-3` / `1.2679e-3`, both members | yes |
| DI4 / DI3 | as stated | every case `Forward` `tau = 1.000000`, `Backward` `tau = -1.000000`; `omega_3 / omega_b >= 2.036` / `1.9904` | yes |
| NC1 | each `<= 1e-10` | Shell4 `k = 2` `8.8198e-10`, `k = 3` `1.9712e-10`; Shell3 `k = 2` `3.6067e-9`, `k = 3` `9.7049e-11` | **no** (three of four) |
| L | passes | `rcfd-fem --lib`: 17 passed, 1 ignored | yes |
| G1 | passes | `baseline_hashes`: 3 passed, 1 ignored (its own), the file unchanged | yes |
| S1 | the patch file only | `git diff 1837464f --stat -- crates`: `crates/rcfd-fem/tests/sa_ring_whirl_shells.mutation.patch`, 14 lines | yes |

T-1: 3 passed, 3 ignored (the records, not run), 8.2 s; no row printed `MISSED`. T-2: the record failed as expected, with
the numbers of ADR 0569's run 1 to the digits it gave. NC1's miss has the cause ADR 0569 amendment 1 diagnosed (the
rounding of the dense solver over a spectrum up to `2.3e7` rad/s, not a defect); it is held by the existing record, whose
limit is intact; no new record is needed. `python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0.
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 123 committed `*.mutation.patch` files
apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 8c979a04 with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed the one changed file before each run; every mutant
compiled; the unmutated copy passed first, 2 passed; each run once; logs `mut_*.log`; the copy's `target/mutation` deleted
afterwards). Counts are the rows that printed `MISSED`:

| Id | Must be caught by (one of) | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 translation block zero | SP, KA, DI | WF, SP (`1.0`), KA (`1.0`), DI, OD, both kinds, every case | yes |
| MU2 translation block negated (committed) | DI | DI4 and DI3, 24 cases each; nothing else moved; the patch's own command failed (exit 101) | yes |
| MU3 `G = Omega C` | SP, WF | WF (`0.244`), SP (`0.49996`), OD, both kinds; KA not (as ADR 0569 found) | yes |
| MU4 Shell4 spin softening zero | WF4 | WF4 (44 rows, `0.223`), OD4; Shell3 passed | yes |
| MU5 Shell4 geometric stiffness without the normal | WF4 (set F) | WF4 (24 rows, set F, `0.277`), OD4; Shell3 passed | yes |
| MU6 Shell3 Coriolis halved | SP3, KA3 | WF3 (`0.244`), SP3 (`0.49996`), KA3 (`0.49996`), OD3; Shell4 passed | yes |

**Deviations.** None in the runs. No check was run more than once; no limit, test or golden was changed. G2 (`docs_site`)
is run once after this addendum is committed, so that it checks this file's final links; its result, with `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, is in the report to the lead.

What was not run: nothing registered was left out. The run-1 records of KA were not run (as registered); ADR 0569's B1,
as stated under "Checks".

Size (actual): partial; 1; 1; 1; 135000

**Decision by the registered rule: partial.** Every row RF1 to DI3 holds in its single registered run with no amendment
(the backward whirl number on amendment 1's formula from the start: `1.27e-3` against `1e-2`); the defaults are
bit-identical (L, G1, S1); each of MU1 to MU6 is caught as required, MU2 by DI. NC1 missed three of its four cases
(`3.6e-9` worst against `1e-10`), as its estimate expected, and the rule counts it.

### Open questions for the maintainer

1. NC1, as stated at registration (question 1 above): (a) partial, with a follow-up registration under F-654 (rule 13)
   whose no-Coriolis control has a limit derived before its run from what the control is for; (b) done, NC1 judged a
   control and not a clause of the acceptance; (c) partial with no further work. Recommendation: (a).

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 0908, 2026-11-30, partial: ADR 0569's checks run again on main as registered, the backward whirl number on amendment 1's formula from the start, no amendment and no change of library or test; Shell4 and Shell3 free ring within 2.87e-3 coarse and 6.9e-4 fine of the closed form (limits 0.25 and 0.5 (k Delta)^2), observed order 2.04 to 2.06, splits and whirl numbers within 1.27e-3 (limit 1e-2), directions exact, baseline_hashes pass, six of six mutations caught (MU2 committed); the no-Coriolis control NC1 missed again with its limit unchanged (3.6e-9 against 1e-10, rounding).

> Gap: NC1, the no-Coriolis negative control, missed again in its unamended run with its limit 1e-10 unchanged (8.8e-10 and 2.0e-10 Shell4, 3.6e-9 Shell3; the dense solver's rounding, ADR 0908); every other check of ADR 0569 holds with no amendment and all six mutations are caught. A control with a limit derived before its run would close it (ADR 0908 question 1). The rotary block of the shell Coriolis matrix has no independent reference yet (F-657).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a). A follow-up registration under F-654 (rule 13) gives the no-Coriolis check a limit derived before its run: the split without Coriolis negligible beside the split with it.

Merged at d8514ca4.
