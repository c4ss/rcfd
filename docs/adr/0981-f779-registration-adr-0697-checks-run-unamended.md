# ADR 0981: F-779 registration: ADR 0697's checks of the 16^3 punch path's loss of stability run again on main, PV and MS in amendment 1's set-ups, with no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-779 under this registration and before any run of its
checks.** Before this text nothing of this registration was run: the files under "What was read" were read, and the
test binaries named below were compiled (not run) in the scratch target while this was written. The estimates below are
the measured numbers of ADR 0697's addendum, not measured again. Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f779-punch-stability-unamended.md` ([the brief](briefs/f779-punch-stability-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f779-punch-stability-unamended`, at the brief's commit 273d4ea3. Scratch folder
`E:/projects/cfd/w49i-work/f779-punch-stability-unamended-scratch`. This is a further registration of roadmap item F-779
under rule 13; its parent is
[ADR 0697](0697-f779-registration-where-rule-l-s-16-3-punch-path-loses-stability.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-779 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The load between 0.9625 and 0.965625 where the inertia of rule L's 16^3 neo-Hookean punch path changes, bracketed to a registered width; a limit point told from a bifurcation by a registered criterion (the load parameter's derivative and the critical mode's projection on the load); F-bar's path at the same loads with its inertia; the default bits unchanged.

Its gap: "Two rows were met only after amendment 1, and one of six mutations was not caught."

The lead's decision of 2026-11-30 (in the brief): ADR 0697's checks are run again on main, registered from the start,
PV and MS in amendment 1's corrected set-ups (PV at the exact homogeneous field `p_a v`; the lowest pairs by the normwise
backward error, `ResidualTest::Backward`), the others as ADR 0697 registered them, limits unchanged; MU1 to MU6 as ADR
0697 registered them, MU4 given a catcher among the registered checks (named before any run, with the reason its data
reaches the mutated line) or declared equivalent before the run with its proof; the ignored records stay unedited; no
code change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0697 names as not covered is not this
work's.

ADR 0697's clauses are kept: **c0** every limit registered (here, ADR 0697's, unchanged); **c1** the load where the
inertia changes, bracketed to a registered width; **c2** a limit point told from a bifurcation by a registered criterion
on (a) the critical mode's projection on the load and (b) the load parameter's derivative along the path; **c3** F-bar's
path at the same loads with its inertia; **c4** the default bits unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0697 in full (the acceptance and clauses c0 to c4,
D1 to D6, the arithmetic beforehand, the check tables, the controls, the mutations MU1 to MU6, the decision rule,
amendment 1, Addendum 1 and its remaining questions); the form of
[ADR 0976](0976-f389-registration-adr-0292-checks-run-unamended.md); the MU rows of ADR 0930 and ADR 0915 (how a
mutation without a catcher was registered); the test file on main `crates/rcfd-fem/tests/si_eas_hg15.rs` (1467 lines:
the header, the constants, `Case`, `analyse`, `continuous`, `attempt`, `bracket`, `ds`, `cosine`, `end_of`, `read`,
`FemCase`, `Toy`, `fast`, `ms`, `heavy`); ADR 0697's scratch scripts `w49i-work/f779-scratch/scripts/mutate.py` and
`run_mutations.sh`, its `mutations.log` and `mut-MU4.log` (the LPT trials under MU4); the names of the default tests of
`si_eas_hg14.rs`, `si_eas_hg13.rs` and `si_eas_hg12.rs`; the roadmap entry of F-779 (by a script); the tolerance table's
row "Bit-identity of default output" ([the tolerance table](../process/tolerances.md)).

No arithmetic was done for this registration beyond the margins of the check table (limit over the earlier measured
number, or for a lower bound the measured number over the limit) and the reasoning on MU4 below.

## The code on main against what ADR 0697 measured (recorded before the run)

ADR 0697 measured its registered runs at 5bb0d527, its corrected runs (`f779_fast_amended`,
`f779_nh16_bracket_heavy_amended`) at d742636e, and the mutations on copies of 5bb0d527. At 273d4ea3:

- `crates/rcfd-fem/tests/si_eas_hg15.rs` differs from d742636e by one line: the ignore text of
  `f779_nh16_bracket_heavy_amended` (8f2c3ca3, ADR 0697's results commit), which records its measured numbers. The code
  of every check is the code ADR 0697's corrected runs measured.
- ADR 0697's mutation strings (`mutate.py`) each occur exactly once in the file at 273d4ea3 (counted by a script):
  MU1 at line 644, MU2 at 788, MU3 at 677, MU4 at 573, MU5 at 727 and 729, MU6 at 632.
- Library files on the check paths changed by later items (from d742636e): `nonlinear.rs` (+224 lines net of the
  stat: F-780 `NewtonOptions::indefinite_retry`, off by default, and the inertia of accepted states in `LoadStep`, ADR
  0719; F-797 the arc-length trace from a given state, ADR 0726; F-847 the warm-start entry points of the incompatible
  Hex8, ADR 0729), `nl_incompatible.rs` (F-847), `mat_hyper.rs` (ADR 0746, hyperelastic materials on beams and shells),
  `model.rs` (F-672, F-630, ADR 0746, ADR 0799), `mesh.rs` (F-1038), `assemble.rs` and `rcfd-linalg/src/matrix.rs` (ADR
  0943, short loops on the calling thread in the same order; F-630). Unchanged: `constraint.rs`, `builders.rs`,
  `solve.rs`, `material.rs`, `element.rs`, `quadrature.rs`, `hex8x.rs`, `geometric.rs`, and in `rcfd-linalg`
  `sparse_chol.rs`, `eigen.rs` and `skyline.rs`. `arclength.rs` changed (F-797) but no check calls it. This registration
  measures main's code; where a number differs from ADR 0697's, the difference is recorded, not diagnosed away.

## Design

No design of its own. The design is ADR 0697 D1 to D6 with amendment 1's two corrections; the code is the library on
main and the test file on main, neither changed. No new test is written: every clause has a test on main in the form
registered here (rule 2 and the brief: a new test only for a clause with none).

### The tests of the run

- T-F `f779_fast_amended` (line 1030; body `fast(true)`, line 1034): LPT, BFT, DSF, PB, PV, MS-PB, NC8.
- T-H `f779_nh16_bracket_heavy_amended` (line 1256, ignored as a heavy record; body `heavy(true)`, line 1260): OB, H0,
  BR, MS, LB, FB0, FBP, GP.

Each row prints its number and `met` or `MISSED` (`Checks`, lines 34 to 99) before the test's one assertion
(`Checks::finish`), so a miss of one row does not hide the others. LB has no assertion in the test (ADR 0697 registered
it as a reading); it is read from the printed line `READING LB 16^3:` (line 1362) and counted by the decision rule as
ADR 0697's did.

The ignored records are not run (rule 2): `f779_fast_known_miss` (line 1024) and `f779_nh16_bracket_heavy_known_miss`
(line 1249).

## Checks

The registered run is, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test si_eas_hg15 f779_fast_amended -- --exact --nocapture` (T-F) and
`cargo test -p rcfd-fem --release --test si_eas_hg15 f779_nh16_bracket_heavy_amended -- --exact --ignored --nocapture`
(T-H, about 71 s in ADR 0697 plus the two ten-increment solves), then `cargo test -p rcfd-fem --release --lib` and the
default tests of `si_eas_hg14`, `si_eas_hg13`, `si_eas_hg12` (S7), and `cargo test -p rcfd-api --release --test
baseline_hashes` (G1).

Every limit is ADR 0697's, unchanged; PV and MS are measured in amendment 1's set-ups, which changed no limit.
Estimates are the measured numbers of ADR 0697 Addendum 1 (the corrected runs for PV and MS); margins are limit over
estimate, or estimate over limit for a lower bound. `abs` is the absolute value, `norm` the 2-norm, `v_t` the path
tangent `K^{-1} f`, `c = norm(v_t(u_c))`, `g` the gaps of rule L to F-bar.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| LPT | c1, c2 | the fold: a <= 2/3 <= b; b - a; the upper end lost; abs(cos(a) sqrt(2.4) - 1); reading (T-F, lines 1054 to 1065) | holds; `<= 9.6e-8`; lost; `<= 1e-10`; "limit point" | ADR 0697 D4 LPT | holds; `9.54e-8`; lost; `0`; "limit point" | 1.006 (width) | code verification |
| BFT | c1, c2 | the pitchfork: a <= 1 <= b; b - a; nu_b; cos(a), cos(b); DS; reading (T-F, lines 1081 to 1089) | holds; `<= 2.9e-7`; `= 1`; `<= 1e-12` each; `>= 1 - 1e-12`; "bifurcation" | ADR 0697 D4 BFT | holds; `2.86e-7`; 1; `0`; `1`; "bifurcation" | 1.014 (width) | code verification |
| DSF | c2 | DS of the flipped and of the equal synthetic tangents (T-F, lines 1104 to 1108) | `< 0`; abs(DS - 1) `<= 1e-15` | ADR 0697 D4 DSF | `-0.99998`; `2.2e-16` | 4.5 | code verification |
| PB | c1, c2 | the ADR 0628 patch: p_c = 0.0492533 in [a - 6e-8, b + 6e-8]; b - a; nu_a, nu_b; cos(a), cos(b); DS; reading (T-F, lines 1137 to 1147, 1167) | holds; `<= 1.6e-7`; `= 0`, `>= 1`; `< 1e-3` each; `>= 0.99`; "bifurcation" | ADR 0697 D4 PB; ADR 0628 table Z | holds; `1.53e-7`; 0, 1; `1.4e-10`, `7.5e-10`; `1 - 1.5e-12`; "bifurcation" | 1.05 (width) | code verification |
| PV | c2 | norm(v_t(a) - v) / norm(v) on the interior, at the exact homogeneous field `p_a v` (amendment 1's set-up; T-F, lines 1148 to 1165) | `<= 1e-6` | ADR 0697 D4 PV | `4.1e-11` | 2.4e4 | code verification |
| MS-PB | c2 | mu_1(a) > 0 > mu_1(b) on the patch; the backward residuals of the pairs (amendment 1's set-up; T-F, line 1166, by `ms` lines 1222, 1235) | holds; `<= 1e-8` | ADR 0697 D2 MS | `+0.862`, `-4.53`; met (number not printed in ADR 0697's addendum) | n/a | solution verification |
| NC8 | c1 | the stable 8^3 block from 0.9 to 1.0: reading; R, w_c against ADR 0678; cos(1.0), norm(v_t(1.0)) (T-F, lines 1190 to 1207) | "no change"; `<= 1e-6` each; finite | ADR 0697 D4 NC8; ADR 0678 | "no change"; `2.3e-9`, `6.4e-8`; `4.3e-13`, `1.165` | 15.6 | code verification |
| OB | c1 | the observed default 16^3 solve: its error text equal to ADR 0678's (T-H, line 1275) | equal | ADR 0697 OB | equal | 1 | unchanged default output |
| H0 | c1 | nu(u_c); the upper end from u_c to lt: accepted, nu, R, w_c against ADR 0694's u* (T-H, lines 1301 to 1319) | `= 0`; accepted, `= 1`, `<= 1e-7` relative each | ADR 0697 H0; ADR 0694 IN-A | 0; accepted, 1; `2.8e-10`, `2.1e-8` | 4.8 | code verification |
| BR | c1 | the bracket: 0.9625 <= a < b <= lt; b - a; the bisections made (T-H, lines 1321 to 1326) | holds; `<= 7.63e-7 (1 + 1e-9)` (`3.125e-3 / 4096`); `= 12` | ADR 0697 D1 | holds; `7.6294e-7`; 12 | 1.0 (by construction) | solution verification |
| MS | c2 | mu_1(a) > 0 > mu_1(b) on 16^3; the backward residuals of the pairs (amendment 1's set-up; T-H, line 1330, by `ms`) | holds; `<= 1e-8` | ADR 0697 D2 MS | `+2.554`, `-0.8131`; `6.6e-9` | 1.5 | solution verification |
| LB | c2 | reading LB: cos(a), cos(b) against theta = 1e-3, DS, the upper end (printed, line 1362; `read`, lines 713 to 761) | "limit point" or "bifurcation" (not "undecided") | ADR 0697 D2, decision rule | "bifurcation" (`1.46e-12`, `1.73e-12`; DS `1 - 1.3e-12`) | n/a | solution verification |
| FB0 | c3 | F-bar at 0.9625 against ADR 0694 FB: R, w_c (T-H, lines 1430 to 1439) | `<= 1e-6` relative each | ADR 0697 D3 FB0 | `1.3e-8`, `2.9e-8` | 34 | code verification |
| FBP | c3 | F-bar: the ten-increment solve passes; converges at 0.9625, a, b, lt; the backward residual of the lowest pairs at b; nu_Fb at the four loads reported (T-H, lines 1378, 1416, 1429) | passes; each converges; `<= 1e-8`; reported (reading FS) | ADR 0697 D3 FBP | passes; converges; `8.5e-9`; nu 0 at all four | 1.18 | solution verification |
| GP | c3 | rule L against F-bar at a and b: abs(g_R), abs(g_w); their change from g(u_c) (T-H, lines 1457 to 1460) | `<= 0.15` each; `<= 0.01` each | ADR 0697 D3; ADR 0694 EQ | `3.933e-2`, `2.922e-2`; `1.03e-4`, `7.3e-5` | 3.8 | solution verification |
| B | c4 | `git diff --stat 273d4ea3 -- crates/*/src` at the tip | empty | rule 3; ADR 0697 B | empty | 1 | unchanged default output |
| G1 | c4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| S7 | | `cargo test -p rcfd-fem --release --lib`; the default tests of `si_eas_hg14` (`f774_fast_amended`), `si_eas_hg13` (`f767_fast_rows`), `si_eas_hg12` (`f763_fast_rows`) | pass | ADR 0697 S7; rule 7 | pass | 1 | code verification |
| S6 | | `python scripts/fmt_check.py rcfd-fem`; `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`, before the registered run | clean | ADR 0697 S6; rule 7 | clean | 1 | code verification |
| S8 | | `cargo test -p rcfd-cli --release --test docs_site` | pass | ADR 0697 S8; rule 7 | pass | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case. ADR 0697's S9 (every commit builds)
is replaced by its plain form here: the commits of this work change no compiled file (the ADR, the committed patch, the
proposal file), so the tip's build is every commit's build.

Beside these, by rule 7: `python scripts/roadmap_proposals.py check --start 1143` on the proposal file and `python
scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations (rule 16)

Negative and positive controls (inside T-F; each must hold, else its check is not sensitive):

| Id | Control | Expected |
|---|---|---|
| LPT | a closed-form fold | "limit point", the upper end lost, cos the closed form |
| BFT | a closed-form pitchfork | "bifurcation", cos = 0, DS = 1 |
| PB | a finite-element bifurcation with a reference load (ADR 0628) | the bracket contains it; "bifurcation" |
| NC8 | a stable finite-element path | "no change" |
| DSF | flipped and equal tangents | DS < 0; DS = 1 |

The mutations are ADR 0697's six, applied by exact text replacement in `crates/rcfd-fem/tests/si_eas_hg15.rs` with the
strings of ADR 0697's `mutate.py`, copied unchanged to the scratch folder as `mutate_adr0697.py`. Each is run once
against T-F (`f779_fast_amended`), as ADR 0697 ran them against its fast test; the heavy record is not run under the
mutations (it calls the same functions). A mutation is caught when at least one of its catchers prints `MISSED` or T-F
fails. Why the data of each catcher reaches the mutated line:

| Id | Mutation (line at 273d4ea3) | Must be caught by (at least one) | Why its data reaches the line |
|---|---|---|---|
| MU1 | the bisection keeps the wrong half (line 644, `nu == nu0` becomes `nu != nu0`) | LPT, BFT, PB | each of the three brackets has a change of the inertia (or a lost end), so `bracket` runs its loop, line 644, at every bisection |
| MU2 | the FEM load vector from a zero prescribed increment, `f = -r_F` (line 788 in `FemCase::system`) | PB (cos, PV, MS-PB), NC8 | PB and NC8 are the two FEM cases of T-F; `analyse` and `end_of` call `system` at every end, and PV calls `analyse` on the exact field |
| MU3 (committed) | DS without its sign, its absolute value (line 677 in `ds`) | DSF | DSF calls `ds` directly with the flipped tangents, whose DS is negative |
| MU4 | the continuity test dropped, every converged solve accepted (line 573 in `continuous`) | none: see below | see below |
| MU5 | the threshold comparison reversed (lines 727 and 729 in `read`) | LPT, BFT, PB | each reads a bracket with a change, so `read` takes the branch of lines 727 to 733 |
| MU6 | the bisection cap 8 instead of the registered one (line 632) | LPT, BFT, PB (the width rows) | each bracket has a change, so the loop of line 632 runs and sets the width |

**MU4, before any run.** No registered check is named as its catcher, and it is not declared equivalent:

- *Where its data goes.* `continuous` is evaluated in `attempt` (line 582) only after `case.solve` returned `Ok`, and
  the mutation changes the outcome only where the original returns `false`: a converged solve whose correction from the
  predictor exceeds the predictor step, that is, a solve that converged to an equilibrium off the branch.
- *Not equivalent.* A counterexample in the code's own terms: the fold toy has, for every `p > 2/3`, a real root of
  `u_0 - u_0^3 / 3 = p` below `u_0 = -2` (the cubic tends to `+infinity` as `u_0` tends to `-infinity` and equals `2/3`
  at `-2`). A solve from a lower end near `u_0 = 1` that converged there would be rejected by the original (the
  correction is about 3 in `u_0`, the predictor step `d / (1 - u_a^2)` is small for the bisection's small `d`) and
  accepted by the mutant, which would then report the upper end as found and miss LPT's "upper end lost". So the mutant
  is not equivalent in the program's terms, and no proof of equivalence exists.
- *No registered check reaches the deciding branch.* For BFT the lower ends have `u_0 = 0` exactly and the toy's Newton
  keeps it (`r_0 = 0` there); the other seven components are linear, so the correction is at rounding and the original
  returns `true`. For LPT below the fold, Newton on the concave increasing `g(u) = u - u^3 / 3` from the left of the root
  rises monotonically to the near root, and for `u_a <= u_m <= 1` the condition `u_m - u_a <= 2 d / g'(u_a)` reduces to
  `(2 u_m^2 + 2 u_m u_a - u_a^2) / 3 <= 1`, which holds since at `u_m = 1` it is `(1 - u_a)^2 >= 0`: the original returns
  `true`. For LPT past the fold the outcome depends on whether the toy's Newton converges within 20 iterations, which
  this registration cannot prove; ADR 0697's MU4 log (`mut-MU4.log`) shows, for the same toy code, every one of the ten
  solves past `2/3` "not converged in 20 iterations", so the line is not reached there. For PB, NC8 and the heavy record
  no proof is possible in advance, and ADR 0697's runs accepted every converged solve.

So MU4 is registered as **expected not caught**, and by the decision rule below that makes this work partial whatever
the other rows give. A catcher would need a new test (a case whose solve past a fold converges to a distant root), which
the brief does not allow here (a new test only for a clause with none) and which F-783's acceptance already asks for
("a control of the continuity test whose Newton converges to a distant root"). This is open question 1.

**The committed mutation.** No mutation patch of `si_eas_hg15.rs` is on main. MU3 is committed, after this
registration, as `crates/rcfd-fem/tests/si_eas_hg15.mutation.patch` (made with `git diff` from the one-line change of
line 677), whose first line is

`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_eas_hg15 f779_fast_amended`

`f779_fast_amended` exists and runs (not ignored); DSF fails under MU3 (ADR 0697: `+0.99998` against `< 0`).

The mutations are applied one at a time to a single `git archive` copy of the branch head (the patch commit) in the
scratch folder, the test file restored from an unmutated copy before the next and compared byte for byte at the end,
all built in the copy's `target/mutation`. Before each run `git diff --no-index --stat` of the unmutated and the mutated
file shows the change, and the log shows the test crate recompiled and T-F's printed rows (the mutated code is reached).
For each, `cargo test -p rcfd-fem --release --target-dir target/mutation --test si_eas_hg15 f779_fast_amended --
--exact --nocapture` is run once and the rows that print `MISSED` are recorded. The committed patch is then applied in
the same copy by `git apply` (after the restore) and its first line's command run there once; the copy is deleted
afterwards.

## Size

Size (agent): partial; 0; 1; 1; 160000

(Expected partial: every row met at ADR 0697's code with the corrected set-ups, but MU4 not caught, as registered above.
No further registration of mine: a catcher of MU4 is in F-783's acceptance, or a small registration under F-779 if the
maintainer chooses it (question 1). One heavy run, the 16^3 record (about two minutes). One question for the maintainer.
Bytes to read: the brief, AGENTS.md and the rules (about 21000), ADR 0697 (36799), the test file (49358), ADR 0976
(34806) and the scratch logs and scripts (about 15000).)

## Decision rule

- **done** for F-779: every row of the check table (LPT to S8) and every control holds in its single registered run,
  with no amendment of this registration; LB reads "limit point" or "bifurcation"; the defaults are bit-identical (B,
  G1); and each of MU1 to MU6 is caught by at least one registered check it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment), LB "undecided", a row not run, or a mutation
  not caught (MU4 is registered as expected not caught).
- **todo**: B or G1 fails (a default bit changed), or the tests cannot be run, or OB fails and no bracket is made.

## What is not covered

- What ADR 0697 lists under "Limits (not covered)": one mesh, one material, one load path; one change of the inertia in
  the interval; the bifurcated branch not traced (F-783); rule L's coefficient; no opt-in becomes a default.
- ADR 0697's two ignored records (`f779_fast_known_miss`, `f779_nh16_bracket_heavy_known_miss`) are not run (rule 2).
- The whole `rcfd-fem` integration suite is not run: no file under `crates/*/src` changes, and rule 7 leaves whole
  suites to the lead's full run.

## Open questions for the maintainer

1. **A catcher of MU4 (the continuity test of the bracket).** No registered check reaches the branch where the test
   decides, and the mutant is not equivalent (above). Options: (a) a small registration under F-779 (rule 13) with a new
   fast control, a case whose solve past a fold converges to a distant root so that only the continuity test marks the
   upper end lost, then MU4 run against it; F-779 becomes done if it is caught; (b) leave the control to F-783, whose
   acceptance already names it, and F-779 stays partial until then; (c) record MU4 as a declared limit of F-779 (as ADR
   0930 did for its MU6) and let the lead close F-779 on the other rows. Recommendation: (a), small and in F-779's own
   scope. Not taken (rule 6: it changes the scope of the item); open.

## Addendum 1: results (2026-12-01)

Commits: the registration 5b0f903e (alone); the committed mutation ca179fa9
(`crates/rcfd-fem/tests/si_eas_hg15.mutation.patch`, MU3); this addendum with the proposal file. No library or test file
changed and nothing was amended. Before the run, once each: `python scripts/fmt_check.py rcfd-fem` (397 target files in
10 batches, exit 0) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (clean). The registered runs,
each made once at ca179fa9 (logs in the scratch folder): T-F `run1-fast.log` (2.7 s, 1 passed) and T-H
`run2-heavy.log` (159 s, 1 passed); then `s7-lib.log`, `s7-tests.log`, `g1.log`, `b-src-diff.log`. Every number below is
the one those runs printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| LPT | holds; `<= 9.6e-8`; lost; `<= 1e-10`; "limit point" | 2/3 in [0.666666603088, 0.666666698456]; `9.5367e-8`; lost (the ten solves past 2/3 not converged in 20 iterations); `0`; "limit point" | yes |
| BFT | holds; `<= 2.9e-7`; `= 1`; `<= 1e-12` each; `>= 1 - 1e-12`; "bifurcation" | holds; `2.8610e-7`; 1; `0`, `0`; `1.0`; "bifurcation" | yes |
| DSF | `< 0`; `<= 1e-15` | `-0.99998`; `2.2204e-16` | yes |
| PB | holds; `<= 1.6e-7`; `= 0`, `>= 1`; `< 1e-3` each; `>= 0.99`; "bifurcation" | p_c 0.0492533 in the bracket; `1.5259e-7`; 0, 1; `1.4271e-10`, `7.4850e-10`; `1 - 1.5e-12`; "bifurcation" | yes |
| PV | `<= 1e-6` | `4.0824e-11` (at the exact field) | yes |
| MS-PB | holds; `<= 1e-8` | `+0.86235`, `-4.5343`; `6.4135e-9` | yes |
| NC8 | "no change"; `<= 1e-6` each; finite | "no change"; `2.2920e-9`, `6.3594e-8`; `4.31e-13`, `1.165071` | yes |
| OB | equal | equal | yes |
| H0 | `= 0`; accepted, `= 1`, `<= 1e-7` each | 0; accepted, 1; `2.8380e-10`, `2.0974e-8` | yes |
| BR | holds; `<= 7.6294e-7 (1 + 1e-9)`; `= 12` | [0.964899444580, 0.964900207520]; `7.6294e-7`; 12; every midpoint accepted, `norm(v_t) / c` up to `1.000203` | yes |
| MS | holds; `<= 1e-8` | `+2.5540`, `-0.81311`; `6.6274e-9` | yes |
| LB | "limit point" or "bifurcation" | **bifurcation**: cos `1.457e-12`, `1.733e-12`; DS `1 - 1.3e-12`; b_bif `1.76e-6`, `5.60e-7`; sigma(phi) `-1.000000000000` at both ends; asymmetries of f `4.0e-12`, `4.8e-12`, of u `1.0e-11`, `1.2e-11` | yes |
| FB0 | `<= 1e-6` each | `1.3002e-8`, `2.8632e-8` | yes |
| FBP | passes; each converges; `<= 1e-8`; reported | passes; converges at the four loads; `8.5050e-9`; nu_Fb 0 at all four, mu_1 at b `2262.52` (`0.0362 mu h`): reading FS "F-bar stable at the bracket" | yes |
| GP | `<= 0.15` each; `<= 0.01` each | `3.9333e-2`, `2.9218e-2` at a and b; changes `1.025e-4`, `7.33e-5` | yes |
| B | empty | `git diff --stat 273d4ea3 -- crates/*/src` empty | yes |
| G1 | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| S7 | pass | `--lib` 17 passed, 1 ignored; `si_eas_hg14` 1 passed, 3 ignored; `si_eas_hg13` 1 passed, 3 ignored; `si_eas_hg12` 1 passed, 4 ignored | yes |
| S6 | clean | fmt exit 0; clippy clean | yes |
| S8 | pass | `docs_site` 2 passed (on the registration, before its commit) | yes |

The controls LPT, BFT, PB, NC8 and DSF hold as above. Against ADR 0697: every number equals its Addendum 1 (the
corrected runs for PV and MS) to the printed digits; the later library changes recorded before the run changed no
registered number. T-H took 159 s against ADR 0697's 71 s (the machine was shared with two other agents' builds and
this work's mutation runs).

**Mutations** (one `git archive` copy of ca179fa9, `mutate_adr0697.py` with ADR 0697's strings unchanged,
`target/mutation` in the copy; each log shows `git diff --no-index --stat` of one file with 2 to 4 lines changed, a
`Compiling rcfd-fem` line and the printed rows of T-F; each run once; the test file restored byte for byte at the end):

| Id | Must be caught by | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- | --- |
| MU1 | LPT, BFT, PB | LPT (bracket, upper end, reading), BFT (bracket), PB (p_c, nu_b, MS-PB) | yes |
| MU2 | PB, NC8 | PB (p_c, nu_b, cos `1.6e-2` and NaN, DS, reading), PV (`1.0`), MS-PB, NC8 ("undecided") | yes |
| MU3 (committed) | DSF | DSF (`+0.99998`) | yes |
| MU4 | none (registered as expected not caught) | none: T-F passed | not caught, as registered |
| MU5 | LPT, BFT, PB | the three readings ("undecided") | yes |
| MU6 | LPT, BFT, PB | the three widths (`3.9e-4`, `1.17e-3`, `3.9e-5`) | yes |

Under MU4 the ten LPT solves past 2/3 again did not converge in 20 iterations, so the continuity test never decided, as
the registration said. The committed patch, applied with `git apply` to the restored copy (one line), and its first
line's command run once there: `Compiling rcfd-fem`, DSF `9.9998e-1` MISSED, 1 failed, exit 101, as the patch expects
(`patch.log`). The mutation copy was deleted after the runs.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The diff of each mutation
was shown with `--ignore-cr-at-eol`, since ADR 0697's script writes the file with the platform's line ends; the change
is the registered one in each case. `python scripts/roadmap_proposals.py check --start 1143` and `python
scripts/process_report.py --check` are run after this addendum is committed; their results are in the report to the
lead.

What was not run: ADR 0697's two ignored records (rule 2); the whole `rcfd-fem` suite (the lead's full run).

Size (actual): partial; 0; 1; 1; 175000

**Decision by the registered rule: partial.** Every row LPT to S8 and every control holds in its single registered run
with no amendment; LB reads a bifurcation; the defaults are bit-identical (B, G1); MU1, MU2, MU3, MU5 and MU6 are caught
by rows they had to be caught by; MU4 is not caught, as registered before the run, and the rule asks every mutation to
be caught. F-779's acceptance is met clause by clause on main without amendment: the inertia changes 0 to 1 in
[0.964899444580, 0.964900207520] (width 7.63e-7), a symmetry-breaking bifurcation (cos 1.5e-12, DS 1, phi antisymmetric
under x <-> y), F-bar stable at the same loads.

### Open questions for the maintainer

Question 1 above (a catcher of MU4: (a) a small registration under F-779 with a control whose solve past a fold
converges to a distant root; (b) leave it to F-783; (c) a declared limit of F-779) stays open; recommendation (a).

### For the lead: roadmap entries

> Proposed status: partial.

> ADR 0981, 2026-12-01, partial: ADR 0697's checks run again on main with PV and MS in amendment 1's set-ups from the start, no amendment and no change of library or test; every row met: the inertia of rule L's 16^3 punch path changes 0 to 1 in [0.964899444580, 0.964900207520] (width 7.63e-7, 12 bisections), read as a bifurcation (cos 1.5e-12, DS 1 - 1.3e-12, the mode antisymmetric under x <-> y), F-bar stable at the four loads (nu 0), PV 4.1e-11, MS residuals 6.6e-9; default bits unchanged (baseline_hashes); five of six mutations caught (MU3 committed as a patch), MU4 not caught as registered.

> Gap: MU4 (the bracket's continuity test dropped) is caught by no registered check: no case of si_eas_hg15 has a solve that converges off the branch, so the test never decides; a control whose solve past a fold converges to a distant root is needed (ADR 0981 question 1).

## Answers of the maintainer (2026-12-01), written by the lead

Question 1 (how MU4 gets a catcher): option (a), a short registration under F-779, ADR 0983, with a fast control whose solve past a fold converges to a distant root and MU4 run against it, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Merged at 9701d8eb; F-779 recorded partial.
