# ADR 0974: F-656 registration: ADR 0579's checks of the boundary curvature estimator run again on main, B4 in its corrected form, with no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-656 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read" were
read, the git history named there was listed, and the numbers below are taken from ADR 0579's Addendum 1, not measured
again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f656-curvature-pressure-unamended.md` ([the brief](briefs/f656-curvature-pressure-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f656-curvature-pressure-unamended`, at the brief's commit 07831470 (equal to `origin/main` when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f656-curvature-pressure-unamended-scratch`. This is a further registration of roadmap
item F-656 under rule 13; its parent is
[ADR 0579](0579-f656-registration-curvature-shell-pressure-on-a-non-quadric-shell.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-656 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A pressurised torus segment (Shell3, symmetry cuts) loaded by `Load::shell_pressure_curvature`: the radial and meridional displacements measured against the membrane solution of the torus on two refinements, with the error and its order recorded and the boundary-node curvature error of ADR 0567 (14 % at 32 x 32) reduced below 2 % by a registered boundary estimator, defaults bit-identical.

Its gap: "No unmet clause is recorded: every acceptance clause is met. Only diff-scope check B4 missed as worded. Making
CurvatureBoundary::Jet the default is the maintainer's call. Done is the maintainer's call."

The lead's decision of 2026-11-30 (in the brief): ADR 0579's checks are run again on main, registered from the start, B4
in its corrected form (its list with the two `loads.rs` lines, checked against the diff of ADR 0579's code commit), the
other checks and the mutations as ADR 0579 registered them, limits unchanged; no code change; `CurvatureBoundary::Jet`
stays opt-in and the default is not changed; no amendment; as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on
the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The scope ADR 0579 names as
not covered (its limits L1 to L5) is not this work's.

Clauses (ADR 0579's split, unchanged): (a0) every limit registered before the run (this document); (a1) a torus segment of
Shell3 elements with symmetry cuts, loaded by the curvature pressure of ADR 0567; (a2) its normal and meridional
displacements against the membrane solution on two refinements, the error and its order recorded; (a3) the boundary-node
curvature error of the ADR 0567 torus patch at 32 x 32 below `2e-2` with a registered boundary estimator; (a4) defaults
bit-identical.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0579 in full (the acceptance and its clauses a0 to a4,
designs 1 to 5, the checks, the planned mutations, the decision rule, limits L1 to L5, Addendum 1 and its roadmap
entries); ADR 0856 in full and the head of ADR 0972 (the form of this kind of registration); the test file on main
`crates/rcfd-fem/tests/sa_shell_pressure_curvature_torus.rs` in full (712 lines); in `crates/rcfd-fem/src/`
`shell3_curvature.rs` at the constants (lines 36 to 44), `jet_estimate` and `estimates_with` (lines 500 to 590),
`loads.rs` at the `Load::ShellPressureCurvature` arm (lines 150 to 160) and `add_shell_pressure_curvature` (lines 446 to
476), `model.rs` at the variant, its builders and its validation arm (by search); ADR 0579's mutation script
`w49i-work/f656-scratch/mutate.py` (its six substitutions, used below as written); `verify_patch` of `scripts/push_main.py`
and the committed patch of ADR 0856 (the form of a committed mutation); the list of `crates/rcfd-fem/tests/*.mutation.patch`
(none for `sa_shell_pressure_curvature_torus`); the table of checks part of `scripts/process_report.py`; the rows of
[the tolerance table](../process/tolerances.md); the roadmap entry of F-656 (by a script).

**ADR 0579's code commit, listed.** ADR 0579's commits are 06e5d611 (the registration, parent e348eb34), 9814173d (the
code and the test file), 782f4d2c (a type alias in the test file) and 48276e4f (the addendum). `git show --stat 9814173d`:

    crates/rcfd-fem/src/loads.rs                       |  17 +-
    crates/rcfd-fem/src/model.rs                       |  18 +-
    crates/rcfd-fem/src/shell3_curvature.rs            | 254 +++++++-
    .../tests/sa_shell_pressure_curvature_torus.rs     | 708 +++++++++++++++++++++
    4 files changed, 989 insertions(+), 8 deletions(-)

`git diff e348eb34 782f4d2c --stat -- crates/*/src` gives the same three source files with the same counts (281
insertions, 8 deletions): 06e5d611 and 782f4d2c touch no source. The eight removed lines of `git show 9814173d -- crates/rcfd-fem/src`
(file, line in the parent's file, the line):

| # | file | old line | removed line |
| --- | --- | --- | --- |
| 1 | `loads.rs` | 148 | `Load::ShellPressureCurvature { set, pressure } => {` (the pattern of the arm) |
| 2 | `loads.rs` | 153 | `add_shell_pressure_curvature(&mut f, &dofs, mesh, elements, *pressure)?;` (the call, now also passing `*boundary`) |
| 3 | `loads.rs` | 443 | `for (node, force) in crate::shell3_curvature::pressure_load_curvature(mesh.nodes(), &tris, p)? {` (now a `match` on `boundary`) |
| 4 | `model.rs` | 1445 | `Load::ShellPressureCurvature { set, pressure } => {` (the validation pattern) |
| 5 | `shell3_curvature.rs` | 314 | `out.push(NodalCurvature { kappa, normal, rings });` (the constructor, the new field) |
| 6 | `shell3_curvature.rs` | 349 | `Ok(topo` (the tail of `pressure_load_curvature`, moved into `assemble`) |
| 7 | `shell3_curvature.rs` | 350 | `.used` (the same tail) |
| 8 | `shell3_curvature.rs` | 354 | `.collect())` (the same tail) |

Rows 2 and 3 are the two lines ADR 0579's B4 list left out (its Addendum 1). This listing is the list of the corrected B4
below; it was taken from the commit before the run, as the lead asked, and the run evaluates it by a script.

**Main against what ADR 0579 measured.** 782f4d2c is an ancestor of 07831470. `git diff --stat 782f4d2c 07831470` over the
four files: `shell3_curvature.rs` and the test file unchanged; `loads.rs` (47 lines in the stat) and `model.rs` (260) changed by later items
(F-645, F-672, F-674, F-685, F-687, F-703, F-709, F-527, F-630, F-732, F-739, F-740: the body loads of layups, the cyclic
options, the shell temperature gradient, the incompatible modes). None of their hunks (`git diff -U0`) lies in the lines
of 782f4d2c that carry this load: `loads.rs` 148 to 159 (the arm) and 426 to 458 (`add_shell_pressure_curvature`);
`model.rs` 757 to 768 (the variant), 854 to 873 (the two builders), 1461 to 1475 (the validation arm). So the code at the
checks' paths on main is the code ADR 0579 measured; the only difference is the line numbers in `loads.rs` and `model.rs`
(the arm now at `loads.rs` 150, the function at 446, the variant at `model.rs` 792, the validation arm at 1664). Check B4m
records this by a script in the run.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0579's measured number).

## Design

No design of its own. The design is ADR 0579 designs 1 to 3 (the quartic height jet at the nodes of boundary distance at
most 1 where the ADR 0567 quadric's relative residual exceeds `1e-9`; the torus segment and its membrane solution derived
there from equilibrium; the opt-in API); the code is the library on main and the test file on main, neither changed. No new
test is written: every clause of the acceptance has a test on main (the table below gives the assertion of each). The
corrected B4 is not a test: it is a script in the scratch folder (below), so no existing test is edited.

### The models (named before the run)

As the test file builds them: `E = 2e11`, `nu = 0.3`, `p = 1e5`, steel density 7850.

- The torus segment of ADR 0579 design 2: `segment(n)` (line 400), `R_0 = 1`, `r = 0.4`, `t = 0.001` (`TS`, line 372),
  `theta` in `[0, pi/2]`, `phi` in `[0, pi/4]`, `6 n x n` cells, n = 16 and 32; symmetry supports on the three cuts and the
  edge `phi = pi/4` prescribed to the membrane state (`segment_errors`, line 433); the membrane solution `membrane` (line
  375); `e_w`, `e_v` the largest nodal errors over the largest membrane value.
- The torus patch of ADR 0567 design 3.4: `torus(n, jitter)` (line 274), N = 32 and 64 structured, N = 32 and 16 jittered
  0.2.
- The unstructured octant of ADR 0550: `unstructured(n)` (line 306), n = 16 and 32; the cylinder quarter O1 of ADR 0461:
  `cylinder_mesh(32, 16, Pattern::One, 0.0)` (line 235); `t = 0.01` (`T`, line 66).
- The 3 x 2-cell perturbed torus patch of RF1: `perturbed_patch(3, 2)` (line 312).
- The loads: `Jet` = `Load::shell_pressure_curvature_with("all", p, CurvatureBoundary::Jet)`, `Quadric` =
  `Load::shell_pressure_curvature("all", p)` (the default `CurvatureBoundary::Quadric`), and the default
  `Load::shell_pressure("all", p)` for NC1.

### The tests of the run

The five tests of the file (none is ignored):

- U1 `torus_segment_against_the_membrane_solution` (line 485): M1, D1 to D4, Q1 to Q3, NC1; one assertion, `c.finish()`
  at line 545.
- U2 `boundary_jet_on_the_torus_patch` (line 578): K1 to K4; assertion at line 607.
- U3 `boundary_jet_keeps_the_quadric_bits` (line 611): K5, B1; assertion at line 666.
- U4 `s1_boundary_jet_load_is_odd_in_the_pressure` (line 670): S1; assertion at line 686.
- U5 `rf1_boundary_jet_refuses_a_small_stencil` (line 690): RF1; assertion at line 710.

The assertion is `Checks::finish` (line 60): every check prints its number and `met` or `MISSED` before the test's one
assertion, so a miss of one row does not hide the others of its test.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_shell_pressure_curvature_torus -- --test-threads=1 --nocapture`

Every limit is ADR 0579's, unchanged. Estimates are ADR 0579's measured numbers of its Addendum 1; margins are limit over
estimate (for a lower bound or a strict inequality, estimate over limit). The line is that of the call that decides the
row in the test file.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M1 | a2 | the membrane solution: the residuals of `r eps_phi = v' + w` and `rho eps_theta = w cos phi - v sin phi` at `phi = j pi / 128`, `j = 0 .. 32`, over `max abs(w)` (U1, line 505) | `<= 1e-7` | ADR 0579 checks table (a parent-registered limit) | `1.30e-11` | 7.7e3 | code verification |
| D1 | a1, a2 | segment n = 16, `Jet`: `e_w`; `e_v` (U1, lines 511, 512) | `<= 5e-3`; `<= 4e-3` | ADR 0579 checks table (a parent-registered limit; the acceptance asks the error recorded) | `2.3635e-3`; `1.8323e-3` | 2.1; 2.2 | code verification |
| D2 | a1, a2 | segment n = 32, `Jet`: `e_w`; `e_v` (U1, lines 513, 514) | `<= 1e-3`; `<= 1.2e-3` | as D1 | `4.0844e-4`; `5.2585e-4` | 2.4; 2.3 | code verification |
| D3 | a2 | `Jet` orders `log2(e(16) / e(32))` of `e_w` and `e_v` (U1, lines 515, 516) | `>= 1.5` each | ADR 0579 checks table (a parent-registered limit; the acceptance asks the order recorded) | `2.53`; `1.80` | 1.7; 1.2 | solution verification |
| Q1 | a1, a2 | segment n = 16, `Quadric`: `e_w`; `e_v` (U1, lines 522, 523) | `<= 4e-2`; `<= 3e-2` | as D1 | `1.6874e-2`; `1.1440e-2` | 2.4; 2.6 | code verification |
| Q2 | a1, a2 | segment n = 32, `Quadric`: `e_w`; `e_v` (U1, lines 524, 525) | `<= 8e-3`; `<= 5e-3` | as D1 | `3.7167e-3`; `2.1281e-3` | 2.2; 2.3 | code verification |
| Q3 | a2 | `Quadric` orders of `e_w` and `e_v` (U1, lines 526, 527) | `>= 1.5` each | as D3 | `2.18`; `2.43` | 1.45; 1.6 | solution verification |
| D4 | a3 | `e_w(Jet) < e_w(Quadric)` and `e_v(Jet) < e_v(Quadric)` at n = 16 and 32 (U1, line 535) | strict, each | ADR 0579 checks table (a parent-registered limit) | ratios 7.14, 6.24, 9.10, 4.05 | 4.05 | code verification |
| NC1 | a2 (negative control) | the default `Load::shell_pressure` on the segment n = 32: `e_w` (U1, line 544) | `> 2e-2` | ADR 0579 checks table (a negative control: the default load must miss) | `7.4029e-2` | 3.7 | code verification |
| K1 | a3 | torus patch structured N = 32, `Jet`: `max abs(kappa / kappa_exact - 1)` over all nodes (U2, line 585) | `<= 2e-2` | the acceptance of F-656 ("below 2 %") | `9.2628e-3` | 2.2 | code verification |
| K2 | a3 | torus patch jittered 0.2, N = 32, `Jet`: the same (U2, line 589) | `<= 2e-2` | the acceptance of F-656 | `1.0810e-2` | 1.85 | code verification |
| K3 | a3 | torus patch structured N = 64, `Jet`: the same over the nodes with `jet = true`; the order `log2(K1' / K3)` with `K1'` the N = 32 maximum over the `jet` nodes (U2, lines 594, 595) | `<= 3e-3`; `>= 2.0` | ADR 0579 checks table (a parent-registered limit) | `1.1360e-3`; `3.03` | 2.6; 1.5 | solution verification |
| K4 | a3, a4 | torus patch N = 32, structured and jittered: the 248 nodes of boundary distance `<= 1` have `jet = true` and every other node has `kappa`, normal and `rings` bit-identical to `curvature_estimates` (U2, line 599) | exact | ADR 0579 checks table; tolerance table, "Bit-identity of default output" | as stated | 1 | unchanged default output |
| K5 | a4 | `Jet` on the octant n = 16 and 32 and the cylinder O1: no node takes the jet and the load vector is bit-identical to the `Quadric` one (U3, line 627) | exact | as K4 | as stated | 1 | unchanged default output |
| S1 | design 1 | torus patch jittered N = 16, `Jet`: the load of `-p` is the load of `p` negated bit for bit, two zeros of either sign counting as equal (U4, line 681) | exact | ADR 0579 checks table; tolerance table, "Bit-identity of default output" | `true` | 1 | code verification |
| RF1 | design 1 | the 3 x 2-cell perturbed patch: under `Jet` refused with key `"curvature"`, under `Quadric` accepted (U5, lines 697, 705) | as stated | ADR 0579 checks table | as stated | 1 | code verification |
| B1 | a4 | the four digests of ADR 0579 design 5 with the default load and `curvature_estimates`: `c79b1b660e85edc7`, `7f104d16c739c930`, `30fe5e5c181287d3`, `323bfcb68bd39ddf` (U3, lines 635, 641, 648, 661) | exact | ADR 0579 checks table; rule 3 | as stated | 1 | unchanged default output |
| B2 | a4 | the bit records and the existing tests of the code, unedited: `cargo test -p rcfd-fem --release --lib`, and `--test` each of `sa_shell_pressure_curvature`, `sa_shell_pressure_bits`, `sa_shell3_bits` | pass | ADR 0579 B2 (narrowed, see below); tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B3 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-cli --release --test docs_site` | pass | ADR 0579 B3; rule 3 | pass | 1 | unchanged default output |
| B4 | a4 | corrected form: `git diff -U0 e348eb34 782f4d2c` over the `crates/*/src` directories touches exactly `crates/rcfd-fem/src/loads.rs`, `model.rs` and `shell3_curvature.rs`, and the lines it removes are exactly the eight of the listing under "What was read" (file, old line number and text, no other); evaluated by `b4_check.py` in the scratch folder | as stated | ADR 0579 B4 with the two `loads.rs` lines its list left out (the lead's decision of 2026-11-30); rule 3 | as stated | 1 | unchanged default output |
| B4m | a4 | main carries the code ADR 0579 measured: `git diff -U0 782f4d2c 07831470` is empty for `shell3_curvature.rs` and the test file, and has no hunk whose old range meets `loads.rs` 148 to 159 or 426 to 458, or `model.rs` 757 to 768, 854 to 873 or 1461 to 1475; evaluated by the same script | as stated | rule 3; the lead's note to check main's code at the checks' paths | as stated | 1 | unchanged default output |
| B4w | a4 | this work changes no source: `git diff 07831470 --stat -- crates` at the branch head lists only the committed mutation patch `crates/rcfd-fem/tests/sa_shell_pressure_curvature_torus.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the reference is the membrane solution,
a closed form derived in ADR 0579 design 2, and the exact curvature of the torus).

**B2.** ADR 0579's B2 ran every test binary of `rcfd-fem`. Rule 7 (version 6) forbids an agent the whole of a crate's
integration tests; the lead's push script and the full run make that. B2 here is therefore the crate's `--lib` tests and
three named test files that exercise this load and the default beside it (ADR 0567's file of the default curvature load,
which goes through the same `loads.rs` arm, and the two bit records of the shell pressure and Shell3). This is fixed now,
before any run; it is not an amendment of a run.

**B4, the corrected form, and how it is evaluated on main.** ADR 0579's B4 read `git diff e348eb34 -- crates/*/src` on its
branch, whose head was then 782f4d2c. On main today that working-tree diff would take in every later item, so the check is
evaluated on the fixed range `e348eb34..782f4d2c`, which is in main's history (782f4d2c is an ancestor of 07831470) and
whose source part is the diff of the code commit 9814173d alone (above). The script
`E:/projects/cfd/w49i-work/f656-curvature-pressure-unamended-scratch/b4_check.py`, run once from the worktree, globs the
`crates/*/src` directories in Python (no shell glob, the lesson of ADR 0856 deviation 2), runs `git diff -U0 e348eb34
782f4d2c -- <those directories>`, collects the touched files and each removed line with its old line number, and prints
`B4 met` if the set of files is the three named and the removed lines equal the eight listed (file, number and text after
stripping leading blanks), else `B4 MISSED` with the difference. For B4m it runs `git diff -U0 782f4d2c 07831470` on the
four files and prints `B4m met` or `B4m MISSED` with the overlapping hunks. The script is written after this commit and
before its run; its text is in the scratch folder and quoted in the addendum.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` (in place of `cargo fmt -p rcfd-fem --check`, which stops
with os error 206 on this machine) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose
`tests/` gets the patch file; no source of it changes), both before the registered run;
`python scripts/roadmap_proposals.py check --start 1142` on the proposal file; and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again. Every committed `crates/*/tests/*.mutation.patch`
is checked to still apply to the branch head (`git apply --check`).

## Negative controls and planned mutations

Controls: NC1 (the default pressure misses, so D1 to Q3 test the curvature load), D4 (the `Quadric` load is worse than
`Jet` on the segment, so the boundary estimator is what D1 and D2 measure), RF1 (the refusal branch of the jet is
reached), K5 (the residual test keeps the quadric where it is exact).

The mutations are ADR 0579's six, with the substitutions of its script `mutate.py` exactly as written there, each anchor
checked now to occur once on main (`crates/rcfd-fem/src/shell3_curvature.rs` unless stated):

| Id | Mutation (line on main) | Must be caught by (ADR 0579 plan) |
|---|---|---|
| MU1 | the jet of degree 3: `[f64; 14]` -> `[f64; 9]` (line 518), `[0.0; 14]` -> `[0.0; 9]` (522), `for k in 1..=4i32` -> `1..=3i32` (524), `least_squares_n::<14>` -> `::<9>` (534) | K1, K2 |
| MU2 | the jet never taken: `QUADRIC_RESIDUAL_TOLERANCE: f64 = 1e-9` -> `f64::INFINITY` (line 41) | K1, K2, K4, D4 |
| MU3 | the jet always taken at distance `<= 1`: the same constant -> `-1.0` (line 41) | K5 |
| MU4 | the jet at distance 0 only: `if topo.distance[i] > 1 {` -> `> 0` (line 567) | K1, K2, K4 |
| MU5 (committed, rule 16) | the jet's normal discarded: `let normal = add(add(scale(t1, -wu / gs), scale(t2, -wv / gs)), scale(nz, 1.0 / gs));` -> `let normal = nz;` (line 553) | D1, D2, D4 |
| MU6 | the `Jet` option ignored by the load arm: `crates/rcfd-fem/src/loads.rs` line 472, `pressure_load_curvature_with(mesh.nodes(), &tris, p, boundary)?` -> `pressure_load_curvature(mesh.nodes(), &tris, p)?` | D1, D2, D4 |

A mutation is caught when a check its row names prints `MISSED` (and so its test fails) under it; every `MISSED` row is
recorded. MU5 is committed as `crates/rcfd-fem/tests/sa_shell_pressure_curvature_torus.mutation.patch` (made with `git
diff` on a scratch copy; no patch is committed for this test file yet), first line `# expect-fail: cargo test --release -p
rcfd-fem --target-dir target/mutation --test sa_shell_pressure_curvature_torus
torus_segment_against_the_membrane_solution`. It is the mutation caught only through the displacements of the segment,
not through the curvature checks, so it is the one worth watching at every push.

Each mutation is applied by a script (`run_mutations.py`, ADR 0579's substitutions) to a `git archive` copy of the branch
head after the patch commit in the scratch folder, made a git repository of one commit so that `git diff --stat` shows the
change before each run, with `--target-dir target/mutation` in the copy; the copy is restored after each. MU5 is applied
there by `git apply` of the committed patch and its first line's command is run as written; the six are then each run as
`cargo test -p rcfd-fem --release --target-dir target/mutation --test sa_shell_pressure_curvature_torus --no-fail-fast --
--test-threads=1 --nocapture`, once. That the mutated code is reached is shown by a `Compiling rcfd-fem` line in each log
and by numbers that differ from the unmutated run; for a mutation not caught, the addendum names the diagnostic that
shows whether its line was reached. The copy is deleted at the end.

## Size

Size (agent): done; 0; 0; 0; 125000

(Expected done: the library path and the test file are those of ADR 0579's run, which met every row but B4 as worded; B4
in its corrected form is the listing of the commit itself. No further registration. No heavy run: the test file ran in
0.98 s in ADR 0579; the six mutation builds are ordinary release builds of `rcfd-fem`. No question for the maintainer
expected. Bytes to read: the brief's 47542 plus the test file, the source parts, ADR 0856 and the tolerance table.)

## Decision rule

- **done** for F-656: every clause holds in its registered run (every row M1 to B4w met) with no amendment of this
  registration; the defaults are bit-identical (K4, K5, B1, B2, B3, B4, B4m, B4w); and each of MU1 to MU6 is caught by a
  registered check.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 a missed check would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught.
- **todo**: U1 could not be built or run.

## What is not covered

- What ADR 0579 lists as limits L1 to L5: the free edge of a non-quadric shell under the curvature load, the inner part of
  the torus and its crown, the interior nodes' quadric normal, the threshold nature of the residual test, Shell4 and
  follower loads.
- `CurvatureBoundary::Jet` as the default (ADR 0579 open question 4): it stays opt-in; the default is not changed.
- The whole `rcfd-fem` integration suite (ADR 0579 B2 as written): left to the lead's push and full run (rule 7).

## Open questions for the maintainer

None expected. No question of scope: what ADR 0579 lists as not covered stays as it is, and the default estimator is the
maintainer's (ADR 0579 open question 4), not this work's.

## Addendum 1: results (2026-12-01)

Commits: the registration 882366e8 (alone); the committed mutation MU5, 9a7f2ba2 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. Before the run: `python scripts/fmt_check.py
rcfd-fem` exit 0, no diff (396 files in 10 batches; `fmt.log`); `cargo clippy -p rcfd-fem --release --all-targets -- -D
warnings` exit 0, no warning (`clippy.log`). The registered run, made once, at 9a7f2ba2: `cargo test -p rcfd-fem --release
--test sa_shell_pressure_curvature_torus -- --test-threads=1 --nocapture` (log
`f656-curvature-pressure-unamended-scratch/run1.log`): 5 passed, 0 failed, 0 ignored, 3.16 s. Every number below is the one
that run printed; each equals ADR 0579's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| M1 | `<= 1e-7` | `1.2989e-11` | yes |
| D1 | `<= 5e-3`; `<= 4e-3` | segment n = 16, `Jet`: `e_w = 2.3635e-3`, `e_v = 1.8323e-3` | yes |
| D2 | `<= 1e-3`; `<= 1.2e-3` | n = 32: `e_w = 4.0844e-4`, `e_v = 5.2585e-4` | yes |
| D3 | `>= 1.5` each | orders `2.5327` (`w`), `1.8010` (`v`) | yes |
| Q1 | `<= 4e-2`; `<= 3e-2` | n = 16, `Quadric`: `1.6874e-2`, `1.1440e-2` | yes |
| Q2 | `<= 8e-3`; `<= 5e-3` | n = 32: `3.7167e-3`, `2.1281e-3` | yes |
| Q3 | `>= 1.5` each | `2.1827`, `2.4264` | yes |
| D4 | strict, each | ratios 7.14, 6.24 (n = 16), 9.10, 4.05 (n = 32) | yes |
| NC1 | `> 2e-2` | default `Load::shell_pressure` n = 32: `e_w = 7.4029e-2` (`e_v = 1.9168e-2`) | yes |
| K1 | `<= 2e-2` | torus patch structured N = 32, all nodes: `9.2628e-3` (ADR 0567: `1.3573e-1`) | yes |
| K2 | `<= 2e-2` | jittered N = 32: `1.0810e-2` (ADR 0567: `1.3742e-1`) | yes |
| K3 | `<= 3e-3`; `>= 2.0` | N = 64 jet nodes `1.1360e-3`; order `3.0275` | yes |
| K4 | exact | structured and jittered: 248 nodes of distance `<= 1`, flags exact, every other node bit-identical | yes |
| K5 | exact | octant n = 16, 32, cylinder O1: 0 jet nodes, load bits equal | yes |
| S1 | exact | `true` (867 non-zero entries of 1734) | yes |
| RF1 | as stated | `Jet` refused, key `"curvature"` (node 0: its 4-ring has 11 points, fewer than 14); `Quadric` accepted | yes |
| B1 | exact | `c79b1b660e85edc7`, `7f104d16c739c930`, `30fe5e5c181287d3`, `323bfcb68bd39ddf` reproduced | yes |
| B2 | pass | `rcfd-fem --lib` 17 passed, 1 ignored (its own); `sa_shell_pressure_curvature` 4 passed, 1 ignored (ADR 0567's record); `sa_shell_pressure_bits` 1 and `sa_shell3_bits` 1 passed | yes |
| B3 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged); `docs_site`: run once after this addendum, its result in the report | yes (baseline_hashes); docs_site in the report |
| B4 | as stated | `b4_check.py` (`b4.log`): 19 `crates/*/src` directories; touched files exactly the three; the removed lines exactly the eight of the listing (`loads.rs` 148, 153, 443; `model.rs` 1445; `shell3_curvature.rs` 314, 349, 350, 354; text equal) | yes |
| B4m | as stated | `shell3_curvature.rs` and the test file: diff empty; `loads.rs` 12 hunks, `model.rs` 14 hunks, none in the named ranges | yes |
| B4w | as stated | `git diff 07831470 --stat -- crates`: the patch file only (14 lines) | yes |

All 168 committed `crates/*/tests/*.mutation.patch` files apply to 9a7f2ba2 (`git apply --check`).

**Mutations** (a `git archive` copy of 9a7f2ba2 made a git repository of one commit, `--target-dir target/mutation` in the
copy; `run_mutations.py`, `mut_MU*.log`, `mut_summary.log`, `mut_patch.log` in the scratch folder; before each run `git diff
--stat` showed one changed file, and each log has a `Compiling rcfd-fem` line; each run once with `--no-fail-fast`; the copy
was then deleted):

| Id | Caught by |
| --- | --- |
| MU1 cubic jet | K1 `3.91e-2`, K2 `5.83e-2`, K3 `9.31e-3`; D1 (`e_w = 1.79e-2`), D2 (`e_w = 2.06e-3`), D4 (n = 16 `e_w`, ratio 0.94) |
| MU2 jet never taken | K1 `1.3573e-1`, K2 `1.3742e-1`, K3 (order NaN), K4 (flags false); D1, D2, D4 (ratio 1.00); RF1 (not refused) |
| MU3 jet always taken | K5 (92, 200 and 184 jet nodes; bits differ) |
| MU4 jet at distance 0 only | K1 `5.98e-2`, K2 `7.10e-2`, K4; D1 (`6.36e-3`, `7.12e-3`), D2 (`1.13e-3`, `1.22e-3`) |
| MU5 jet normal discarded (committed) | by the committed patch's own command (`git apply` in the copy, exit 101) and by the file: D1 (`e_w = 3.24`), D2 (`1.67`), D3 (orders 0.95, 0.98), D4 (ratios 0.01, 0.00) |
| MU6 option ignored by `loads.rs` | D1, D2 (the `Quadric` numbers), D4 (ratio 1.00), RF1 (not refused) |

Six of six caught, each by the checks its row of the plan names and by others besides.

**Deviations.** (1) The committed patch's command was run with ` -- --nocapture` appended so that the log shows the
numbers; the flag changes only what is printed, and the command failed (exit 101) as the patch's first line expects. (2)
`cargo fmt -p rcfd-fem --check` is replaced by `scripts/fmt_check.py`, as registered. No other deviation: no amendment, no
limit changed, no test edited, ignored or run again.

What was not run: the whole `rcfd-fem` integration suite (rule 7, as registered under B2).

Size (actual): done; 0; 0; 0; 130000

**Decision by the registered rule: done.** Every row M1 to B4w holds in the one registered run, with no amendment of this
registration; the defaults are bit-identical (K4, K5, B1, B2, B3, B4, B4m, B4w); each of MU1 to MU6 is caught by a
registered check. The decision assumes docs_site passes on the handed-back tree, as the report states. F-656's acceptance
is met clause by clause: the pressurised torus segment under the curvature load against the membrane solution at n = 16
and 32, with the boundary jet `4.08e-4` and `5.26e-4` at n = 32 (orders 2.53 and 1.80) and with the ADR 0567 quadric
`3.72e-3` and `2.13e-3` (orders 2.18 and 2.43); the boundary-node curvature error of the ADR 0567 torus patch at 32 x 32
from `1.36e-1` to `9.26e-3` (limit 2 %); the defaults bit-identical. B4, in the corrected form taken from the commit,
holds. `CurvatureBoundary::Jet` stays opt-in.

### Open questions for the maintainer

None of scope. Whether `CurvatureBoundary::Jet` becomes the default stays the maintainer's (ADR 0579 open question 4); this
work does not change it.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0974, 2026-12-01, done: ADR 0579's checks run again on main with no amendment and no change of library or test, B4 in its corrected form (the eight removed lines of ADR 0579's code commit 9814173d, the two loads.rs lines included, checked by a script on the range e348eb34..782f4d2c); the torus segment against the membrane solution with the boundary jet 2.36e-3, 1.83e-3 (n = 16) and 4.08e-4, 5.26e-4 (n = 32), orders 2.53 and 1.80, the boundary-node curvature error of the ADR 0567 torus patch at 32 x 32 9.26e-3 (limit 2 %), the defaults bit-identical (four digests, K4, K5, baseline_hashes), six of six mutations caught (MU5 committed as a patch); CurvatureBoundary::Jet stays opt-in.

## Answers of the maintainer (2026-12-01), written by the lead

No open questions. Merged at 81bbda7b; F-656 recorded done.
