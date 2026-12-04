# ADR 0983: F-779 registration: a far-root control of the bracket's continuity test, to catch MU4

Status: **REGISTERED 2026-12-01, written before any code of F-779 under this registration and before any run of its
checks.** Before this text nothing of this registration was run. Two things were done beforehand and are recorded
below: the arithmetic of the control (by hand), and a compile check of a Rust language rule on a two-file example in the
scratch folder (not the repository's code). Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f779-mu4-catcher.md` ([the brief](briefs/f779-mu4-catcher.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f779-mu4-catcher`, at the brief's commit 8af01e2c. Scratch
folder `E:/projects/cfd/w49i-work/f779-mu4-catcher-scratch`. This is a further registration of roadmap item F-779 under
rule 13; its parents are [ADR 0697](0697-f779-registration-where-rule-l-s-16-3-punch-path-loses-stability.md), whose
checks and mutations it uses, and [ADR 0981](0981-f779-registration-adr-0697-checks-run-unamended.md), whose rows it
cites and whose open question 1 it answers.

**This work stops after this registration** (the brief's prompt: if the control seems to need an existing test changed,
stop after the registration and report it). The control below reaches MU4's line only from inside
`crates/rcfd-fem/tests/si_eas_hg15.rs`; a new test file cannot reach it (section "Where the control can be placed").
Nothing below the registration is run until the maintainer answers question 1.

## The item and the lead's decision

The acceptance of F-779 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The load between 0.9625 and 0.965625 where the inertia of rule L's 16^3 neo-Hookean punch path changes, bracketed to a registered width; a limit point told from a bifurcation by a registered criterion (the load parameter's derivative and the critical mode's projection on the load); F-bar's path at the same loads with its inertia; the default bits unchanged.

Its gap: "MU4 (the bracket's continuity test dropped) is caught by no registered check: no case of si_eas_hg15 has a
solve that converges off the branch, so the test never decides; a control whose solve past a fold converges to a distant
root is needed (ADR 0981 question 1)."

The lead's decision of 2026-11-30 (in the brief) and the maintainer's answer to ADR 0981 question 1 (option (a), on the
standing instruction of 2026-11-26): a fast control registered before any run, a solve past the fold of the toy started
so that Newton converges to the distant root, with the continuity test required to reject it and its limit stated; MU4
run against it, MU1 to MU3, MU5 and MU6 run again to show the control does not change what catches them; ADR 0981's rows
cited, not run again; no library change and no amendment. Clauses as ADR 0697 and ADR 0981 named them: **c0** every limit
registered; **c1** the load where the inertia changes, bracketed to a registered width; **c2** a limit point told from a
bifurcation by a registered criterion; **c3** F-bar's path at the same loads with its inertia; **c4** the default bits
unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0981 in full (the check table, the mutation table,
the reasoning on MU4 and its counterexample, Addendum 1, the maintainer's answer); in `crates/rcfd-fem/tests/si_eas_hg15.rs`
(1467 lines, unchanged since 273d4ea3): the header, `Checks` (lines 34 to 99), `max_abs` (109), `St`, `Sys`, `Case`,
`Info`, `analyse` (497 to 541), `Trial`, `Bracket`, `continuous` (569 to 574), `attempt` (576 to 592), `bracket` (595 to
671), `ds`, `read` (674 to 762), `Toy` and its `Case` (815 to 917), `f779_fast_amended` and the LPT block of `fast` (1029
to 1066); the committed patch `crates/rcfd-fem/tests/si_eas_hg15.mutation.patch` (MU3); ADR 0697's mutation strings as
ADR 0981 copied them (`w49i-work/f779-punch-stability-unamended-scratch/mutate_adr0697.py`); the part of
`scripts/push_main.py` that selects mutation patches (every added `*.mutation.patch`, its command from the first line);
the roadmap entry of F-779 (by a script). `git diff --stat 273d4ea3 8af01e2c -- 'crates/*/src'
crates/rcfd-fem/tests/si_eas_hg15.rs` is empty: the library and the test file are the ones ADR 0981 measured.

`grep` for a continuity test in `crates/rcfd-fem/src/` finds none: the continuity test of the bracket is the test
file's `continuous` (line 569), and MU4 is ADR 0697's text replacement of its line 573,
`corr.is_finite() && pred.is_finite() && corr <= pred` by `let _ = (corr, pred); true`.

### Arithmetic beforehand (by hand)

The fold toy's first unknown has the residual `h(u) = u - u^3/3 - p` and the tangent `h'(u) = 1 - u^2` (lines 831 and
840); its load component is 1; the seven others are linear, `k_i u_i - p b_i`, and Newton solves them in one step.

- *The lower end.* LPT's lower end is the toy's solve from `u = 0` at `p = 0.6` (lines 1045 to 1050; the bracket at line 1051). On `(0, 1)` the
  function `h` is concave and increasing, so Newton from the left rises monotonically to the near root `u_a`: `h(0.7294)
  = 5e-5`, `h' = 0.468`, so `u_a = 0.7294` to four digits. There `h'(u_a) = 0.468 > 0`, so the inertia is `nu_0 = 0`, and the
  path tangent's first component is `v_0 = 1 / 0.468 = 2.137`.
- *The far root.* For every `p` in `(-2/3, 6)` the equation `h(u) = 0` has one root `r(p)` in `(-3, -1)`, since `h(-3) =
  6 - p > 0` and `h(-1) = -2/3 - p < 0`; for `p > 2/3` it is below `-2`, since `h(-2) = 2/3 - p < 0` (ADR 0981's
  counterexample). On `u < 0`, `h'' = -2u > 0` and, below `-1`, `h' < 0`: `h` is convex and decreasing on `[-3, r]`.
  Newton from `u = -3` (left of the root, `h > 0`) therefore increases monotonically and never passes the root: for convex
  `h`, `h(u_{k+1}) >= h(u_k) + h'(u_k) (u_{k+1} - u_k) = 0`. Every iterate stays in `[-3, r]`, where `h' <= 1 - r^2 < 0`,
  so it converges quadratically. At `p = 0.7`: `h(-2.011) = -2.011 + 2.71091 - 0.7 = -9e-5`, `h' = -3.044`, so
  `r(0.7) = -2.0110` to four digits. From `-3` the first step goes to `-2.3375`; with `h'' / (2 abs(h'))` about 0.67 near
  the root the errors are about `0.33`, `0.07`, `3.5e-3`, `8e-6`, `4e-11`, under rounding at the sixth or seventh step,
  inside the toy's 20 iterations. The residual at the rounded root is about `eps (abs(r) + abs(r)^3 / 3 + p) = 1.2e-15`,
  below the toy's tolerance `1e-14` (line 865).
- *The continuity test at the far root.* `continuous` (lines 569 to 574) compares `corr = max_abs(u - u_a - d v_t)` with
  `pred = max_abs(d v_t)` over the free components, `d = p - p_a`. From `p_a = 0.6` to `p = 0.7`: `pred = 0.1 x 2.137 =
  0.2137` (the linear components add at most `0.1 x 0.7 / 8 = 8.75e-3`), `corr = abs(-2.0110 - 0.7294 - 0.2137) = 2.954`
  (the linear components are exact to rounding). So `corr / pred = 13.8` and the original returns `false`. For any load
  `m` in `(0.6, 0.7]`, `r(m) < -1` gives `corr > 1 + u_a + d v_0 > d v_0 = pred`: every such solve is rejected.
- *Under MU4.* The same solves are accepted. The inertia at the far root is 1 (`h'(r) < 0`), against `nu_0 = 0`, so
  `bracket` sees a change, bisects, accepts every midpoint with `nu = 1` and moves only the upper end down: it returns the
  upper end found, at `0.6 + 0.1 / 2^20`, where the original returns it lost.

### The compile check beforehand

Two files in the scratch folder (`inc/inner.rs`, a module with a leading `//!` comment, a private function and a test;
`inc/outer.rs`), `rustc 1.99.0 --edition 2021 --test`: `include!("inner.rs")` at the crate root fails with `error[E0753]:
expected outer doc comment`, and inside `mod m { ... }` with the same error. `si_eas_hg15.rs` begins with `//!` lines, so
it cannot be included textually in another file without changing it.

## Design: the far-root control MC

One fast test, `f779_mu4_far_root_control`, over a `Case` that is the fold toy with one change of its start:

- `FarToy`: `solve(from, to)` sets `u_0 = -3.0` in a copy of `from` (the other seven components from `from`) and returns
  `Toy { fold: true }.solve` of that copy to `to`, the toy's own Newton (line 857 on, tolerance `1e-14` at line 865, 20 iterations);
  `system` and `lowest_pair` are `Toy { fold: true }`'s. The start `-3.0` is registered here; it is chosen so that the
  arithmetic above proves convergence to the far root at every load the bracket tries.
- The lower end: LPT's, `Toy { fold: true }.solve` from `u = 0` at `p = 0.6`, `u_0 = u_a = 0.7294`, `nu_0 = 0`.
- The run: `bracket(&FarToy, "MC", lo, 0.7, 20)`, the same call as LPT's (line 1051) on the far-root case; `read` is not
  called.

Why its data reaches MU4's line: `bracket` calls `attempt` for the upper end at 0.7 and at every midpoint (lines 601 and
634); `attempt` calls `case.solve` and, on `Ok`, `continuous` (line 582). The solves converge (arithmetic above), so
line 573 is evaluated at every trial, and there the original returns `false` (`corr / pred = 13.8` at 0.7) where MU4
returns `true`. The checks MC2 and MC3 read exactly that outcome.

### Where the control can be placed

`continuous`, `attempt`, `bracket`, `Case`, `St`, `Toy` and `Checks` are private items of the test crate
`si_eas_hg15`. A new file under `crates/rcfd-fem/tests/` is a separate crate:

- including the file textually (`include!`) fails on its leading `//!` comment (the compile check);
- declaring it as a module (`#[path = "si_eas_hg15.rs"] mod hg15;`) compiles it, but the new file cannot name its private
  items, so no new case can be passed to `bracket`; inside that module only T-F and T-H call `bracket`, and ADR 0981
  showed their data does not reach the deciding branch;
- copying the helpers into the new file (as `si_eas_hg15.rs` copied those of `si_eas_hg14.rs`) reaches a copy of line
  573, not line 573: MU4 applied to `si_eas_hg15.rs` leaves the copy unchanged, so the copy cannot catch it.

So the control reaches MU4's line only as a new test function inside `si_eas_hg15.rs` (appended after line 1467, no
existing line changed), which changes an existing test file. The brief's prompt gives a new test file only, and rule 2
does not let existing tests be edited; the lead cannot approve such an edit. This is question 1. The control's numbers
are registered here unchanged for either answer.

## Checks

The first group is ADR 0981's rows, cited and not run again (the brief): the library and `si_eas_hg15.rs` are unchanged
since ADR 0981's measured commit (`git diff --stat 273d4ea3 8af01e2c` of both empty, above). The second group is this
registration's control and the rule 7 checks, each to be made once in the worktree with `CARGO_TARGET_DIR` set to the
scratch folder's `target`, after question 1 is answered.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| LPT, BFT, DSF, PB, PV, MS-PB, NC8 | c1, c2 | T-F `f779_fast_amended` (line 1030), rows as ADR 0981 lists them | ADR 0981's, unchanged | ADR 0697 D2, D4; ADR 0981 | met (ADR 0981 Addendum 1, cited) | as ADR 0981 | code and solution verification |
| OB, H0, BR, MS, LB | c1, c2 | T-H `f779_nh16_bracket_heavy_amended` (line 1256): bracket `[0.964899444580, 0.964900207520]`, width `7.63e-7`; reading "bifurcation" | ADR 0981's, unchanged (BR `<= 7.6294e-7 (1 + 1e-9)`) | ADR 0697 D1, D2 | met (cited) | as ADR 0981 | solution verification |
| FB0, FBP, GP | c3 | T-H, lines 1378 to 1460 | ADR 0981's, unchanged | ADR 0697 D3; ADR 0694 | met (cited) | as ADR 0981 | code and solution verification |
| c0 | c0 | every limit above is ADR 0697's, every limit below is stated here | holds | the acceptance | holds | n/a | code verification |
| MC1 | (MU4) | MC: the first trial at 0.7 converged (`hi0` is some) and its `u_0 < -2` | some; `u_0 < -2` | the closed form (`h(-2) = 2/3 - p < 0` for `p > 2/3`) | some; `-2.0110` | 1.006 (`2.0110 / 2`) | code verification |
| MC2 | (MU4) | MC: the first trial at 0.7 rejected by `continuous` (`hi0_accepted` false) | false | ADR 0697 D1 (a correction larger than the predictor is off the branch) | false (`corr / pred = 13.8`) | 13.8 | code verification |
| MC3 | (MU4) | MC: the upper end lost (`b` is none) | lost | ADR 0697 D1; ADR 0981 (the mutant reports it found) | lost | n/a | code verification |
| MC4 | (MU4) | MC: the lower end unmoved, `a.p` equal to 0.6 exactly (no midpoint accepted with `nu_0`) | `= 0.6` | ADR 0697 D1 | `0.6` | n/a | code verification |
| B | c4 | `git diff --stat 8af01e2c -- 'crates/*/src'` at the tip | empty | rule 3 | empty | 1 | unchanged default output |
| G1 | c4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| S6 | | `python scripts/fmt_check.py rcfd-fem`; `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`, before the registered run | clean | rule 7 | clean | 1 | code verification |
| S7 | | `cargo test -p rcfd-fem --release --lib`; the test file holding MC, its default tests (MC and T-F) | pass | rule 7 | pass | 1 | code verification |
| S8 | | `cargo test -p rcfd-cli --release --test docs_site`, on this registration before its commit | pass | rule 7 | pass | 1 | code verification |

MC's checks use the `Checks` rows of the file (`holds`, `below`), each printed with `met` or `MISSED` before the one
assertion. No row is of kind validation: the item claims no agreement with a measured case. Beside these, by rule 7:
`python scripts/roadmap_proposals.py check --start 1143` on the proposal file and `python scripts/process_report.py
--check`.

## Negative controls and planned mutations (rule 16)

MC is a negative control of the continuity test: its solves converge, but off the branch, and must be rejected. ADR
0981's controls (LPT, BFT, PB, NC8, DSF) are cited, not run again.

The mutations are ADR 0697's six, applied with the strings of `mutate_adr0697.py` unchanged to `si_eas_hg15.rs` in one
`git archive` copy of the branch head in the scratch folder, built with `--target-dir target/mutation`, one at a time,
the file restored and compared byte for byte at the end; `git diff --no-index --stat` shows the change before each run.
Each is run once against T-F (`f779_fast_amended -- --exact --nocapture`) and once against MC
(`f779_mu4_far_root_control -- --exact --nocapture`). Expected, fixed now:

| Id | Mutation (line) | T-F (ADR 0981's catchers) | MC | Why MC gives that |
|---|---|---|---|---|
| MU1 | `nu == nu0` becomes `nu != nu0` (644) | fails (LPT, BFT, PB) | passes | every MC trial has `ok` false, so the branch of line 644 is the same |
| MU2 | the FEM load vector `-r_F` (788) | fails (PB, PV, MS-PB, NC8) | passes | MC is a toy; `FemCase::system` is not called |
| MU3 (committed) | DS without its sign (677) | fails (DSF) | passes | MC does not call `ds` |
| MU4 | `continuous` returns true (573) | passes (ADR 0981) | **fails: MC2 and MC3 `MISSED`** | every trial converges to the far root and is now accepted, with `nu = 1` |
| MU5 | the readings' comparison reversed (727, 729) | fails (the three readings) | passes | MC does not call `read` |
| MU6 | `cap.min(8)` (632) | fails (the three widths) | passes | MC has no row on the width; the acceptance is unchanged |

MU4 is committed as a second patch, `crates/rcfd-fem/tests/si_eas_hg15_mu4.mutation.patch` (made with `git diff` of the
one-line change of line 573; the existing `si_eas_hg15.mutation.patch` holds MU3), whose first line is

`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_eas_hg15 f779_mu4_far_root_control`

The lead's push script applies every added `*.mutation.patch` and runs its first line's command. The patch is applied
once in the mutation copy and its command run there once.

## Size

Size (agent): partial; 1; 0; 1; 95000

(Expected partial: this work stops after the registration, question 1. One further step under F-779 once it is answered:
an addendum or amendment that builds MC and makes the registered run. No heavy run: T-H is cited. One question. Bytes to
read: the brief, AGENTS.md and the rules (about 22000), ADR 0981 (30606), the parts of the test file (about 30000), the
scripts (about 10000).)

## Decision rule

- **done** for F-779: MC1 to MC4 hold on main in their single registered run; MU4 makes MC fail with MC2 or MC3
  `MISSED`; each of MU1 to MU3, MU5 and MU6 is caught by T-F as ADR 0981 registered; B, G1, S6 to S8 pass; no amendment
  and no existing line of a test changed beyond the placement the maintainer approves; ADR 0981's rows stand cited (the
  library and the test file's existing lines unchanged).
- **partial**: otherwise, including when the work stops before the run (question 1 unanswered or answered (b) or (c)).
- **todo**: B or G1 fails.

## What is not covered

- ADR 0981's rows are not run again; ADR 0697's two ignored records are not run (rule 2).
- What ADR 0697 and ADR 0981 list as not covered (one mesh, one material, one path; the bifurcated branch, F-783).
- The punch path's own solves: MC tests the continuity test on the toy, where a far root is known in closed form; it
  does not show that the 16^3 solves never converge off the branch.

## Open questions for the maintainer

1. **Where the far-root control goes.** MC reaches MU4's line only from inside `si_eas_hg15.rs` (section "Where the
   control can be placed"). Options: (a) append MC as a new test function after line 1467 of `si_eas_hg15.rs`, no existing
   line changed, with MU4 committed as `si_eas_hg15_mu4.mutation.patch` naming it; (b) a new test file with copies of the
   helpers, MU4's text applied to the copy, which catches a copy of the line and not ADR 0697's, so F-779 would rest on
   the copies being identical; (c) record MU4 as a declared limit of F-779 (ADR 0981's option (c)). Recommendation: (a): it
   changes no existing test, line or limit, and the control's data reaches line 573 itself. Not taken: it is an edit of
   an existing test file, which rule 2 and the brief leave to the maintainer; open.

## Amendment 1 (2026-12-01): the kinds of the two cited rows

Written after the registration's commit 44b901d4 and before any run of its checks (none has been run). `python
scripts/process_report.py --check` names two rows of the table of checks whose kind, "code and solution verification",
is not one of the four of rule 14: the cited group rows "LPT, BFT, DSF, PB, PV, MS-PB, NC8" and "FB0, FBP, GP". Each
group stands for ADR 0981's rows of the same names, cited and not run; their kinds are ADR 0981's, row by row:

| Id | Kind |
|---|---|
| LPT | code verification |
| BFT | code verification |
| DSF | code verification |
| PB | code verification |
| PV | code verification |
| MS-PB | solution verification |
| NC8 | code verification |
| FB0 | code verification |
| FBP | solution verification |
| GP | solution verification |

No check, limit, estimate, control, mutation or decision rule changes. The table of checks above has a column "kind", so
the process report does not read this table in its place; the two group rows stay named by it until the lead lists them
in the exceptions of registration kinds (they are citations, not checks of this work).

This work stops here, as registered (question 1): nothing of the control is written and nothing is run.

## Amendment 2 (2026-12-04): the maintainer's answer to question 1, the placement of MC

Written before any code of MC and before any run of this registration's checks. The maintainer approved option (a) of
question 1 on 2026-12-04, in their own words, relayed by the lead: "approve ... the F-779 test append". So MC,
`f779_mu4_far_root_control` with its `FarToy` case, is appended to `crates/rcfd-fem/tests/si_eas_hg15.rs` after its last
line, line 1467, the closing brace of `heavy`. No existing line of the file is changed, deleted or moved: before the run,
`git diff` of the file is checked to show one hunk at the end whose lines are all additions. The branch was rebased on
origin/main (094bc854) first; `git diff --stat 8af01e2c HEAD` of `crates/*/src` and of the test file is empty, so the
library and the test's existing lines are those ADR 0981 measured.

Nothing else changes: MC's start, rows, limits and expected outcomes, the mutations, the committed patch
`crates/rcfd-fem/tests/si_eas_hg15_mu4.mutation.patch` and the decision rule stay as registered. The run is now made as
registered: S6, then MC once (`cargo test -p rcfd-fem --release --test si_eas_hg15 f779_mu4_far_root_control -- --exact
--nocapture`), the default tests of the file (S7, which are MC and T-F), `--lib`, G1, B and the mutations.

## Addendum 1: results (2026-12-04)

Commits after the rebase on origin/main (094bc854): the registration 371c10a9 (alone); amendment 1 43ea54c0; amendment
2 0a255a25; MC appended to `si_eas_hg15.rs` de312407; the committed mutation c07c52cf
(`crates/rcfd-fem/tests/si_eas_hg15_mu4.mutation.patch`, MU4); this addendum with the proposal file. The diff of
`si_eas_hg15.rs` is one hunk at line 1465 with 3 context lines and only added lines (44 after formatting), none removed.
Logs are in the scratch folder.

S6, before the run: `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` clean (`s6-clippy.log`). The first
`python scripts/fmt_check.py rcfd-fem` (`s6-fmt.log`) failed on one line of MC itself (a call `rustfmt` breaks over four
lines); the line was reformatted, no other change, and the check made again was clean (`s6-fmt2.log`, exit 0), still
before any run. Clippy was not made again: the change is whitespace.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| MC1 | some; `u_0 < -2` | the solve at 0.7 converged; `u_0 = -2.0110` | yes |
| MC2 | false | "discontinuous" (on the branch false) | yes |
| MC3 | lost | lost; bracket [0.600000000000, 0.600000095367], 20 bisections, every trial "discontinuous" with nu 1 | yes |
| MC4 | `= 0.6` | `0.6`; the lower end nu 0, `norm(v_t) = 2.145748` | yes |
| B | empty | `git diff --stat 8af01e2c HEAD -- 'crates/*/src'` empty | yes |
| G1 | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| S6 | clean | clippy clean; fmt clean after the one reformatted line (above) | yes |
| S7 | pass | `--lib` 17 passed, 1 ignored; T-F `f779_fast_amended` 1 passed (57.5 s on the shared machine) | yes |
| S8 | pass | `docs_site` 2 passed on the registration before its commit, and on this addendum before its commit | yes |

MC was run once, at de312407 (`run1-mc.log`). S7 ran T-F by itself with `--exact` rather than the file's
default tests, so that MC was not run a second time. ADR 0981's rows stand cited: B shows the library unchanged and the
file's existing lines are unchanged.

**Mutations** (one `git archive` copy of c07c52cf, `mutate_adr0697.py` with ADR 0697's strings unchanged, `target/mutation`
in the copy; each log shows `git diff --no-index --stat` with the change, a `Compiling rcfd-fem` line and the printed
rows; each run once against T-F and once against MC; the file restored byte for byte at the end; the copy deleted):

| Id | T-F (rows `MISSED`) | MC | As registered |
| --- | --- | --- | --- |
| MU1 | fails: LPT (bracket, upper end, reading), BFT (bracket), PB (p_c, nu_b, MS-PB) | passes | yes |
| MU2 | fails: PB (p_c, nu_b, cos, DS, reading), PV `1.0`, MS-PB, NC8 ("undecided") | passes | yes |
| MU3 (committed, ADR 0981) | fails: DSF `+0.99998` | passes | yes |
| MU4 (committed here) | passes | **fails: MC2 and MC3 `MISSED`** | yes |
| MU5 | fails: the three readings ("undecided") | passes | yes |
| MU6 | fails: the widths `3.9e-4`, `1.17e-3`, `3.9e-5` | passes | yes |

The committed patch, applied with `git apply` to the restored copy, and its first line's command run once there:
`Compiling rcfd-fem`, MC2 and MC3 `MISSED`, 1 failed, exit 101, as the patch expects (`patch.log`).

**Deviations.** The fmt check made twice before the run (above). Amendment 1 (the kinds of two cited rows) and amendment 2
(the maintainer's placement) change no check, limit, control, mutation or decision rule.

What was not run: T-H and ADR 0697's ignored records (cited, rule 2); the whole `rcfd-fem` suite (the lead's full run).

Size (actual): done; 0; 0; 1; 90000

**Decision by the registered rule: done.** MC1 to MC4 hold on main in their single run; MU4 makes MC fail with MC2 and
MC3 `MISSED`; MU1 to MU3, MU5 and MU6 are caught by T-F as ADR 0981 registered and do not change MC; B, G1, S6 to S8
pass; the only change to an existing test file is the placement the maintainer approved; ADR 0981's rows stand cited.
With ADR 0981's measured rows, every clause of F-779's acceptance is met and all six mutations are caught.

### For the lead: roadmap entries

> Proposed status: done.

> ADR 0983, 2026-12-04, done: a far-root control of the bracket's continuity test, f779_mu4_far_root_control appended to si_eas_hg15.rs on the maintainer's word: the fold toy started at u_0 = -3 converges past the fold to u_0 = -2.0110 and every trial is rejected (upper end lost); MU4 (the continuity test dropped) now fails it and is committed as si_eas_hg15_mu4.mutation.patch; MU1 to MU3, MU5, MU6 still caught by f779_fast_amended; library unchanged, baseline_hashes pass; ADR 0981's rows cited.

## Answers of the maintainer (2026-12-01), written by the lead

Question 1 (where the control goes): option (a), MC appended as a new test function at the end of crates/rcfd-fem/tests/si_eas_hg15.rs with no existing line changed, approved by the maintainer on 2026-12-04 in their own words (approve the F-779 test append); recorded by amendment 2 before any run. Merged at c527822ac; F-779 recorded done.
