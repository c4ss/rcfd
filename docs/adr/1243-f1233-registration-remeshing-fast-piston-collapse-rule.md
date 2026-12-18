# ADR 1243: F-1233 registration: local remeshing keeps the mean ratio above 0.2 on the fast piston stroke

Status: **REGISTERED 2026-12-18, written before any code of F-1233 and before any run of its checks.** What was done
before this text: reading, and four runs of existing code of the base (listed under "Run before this registration").
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1233-remesh-fast-piston.md` ([the brief](briefs/f1233-remesh-fast-piston.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1233-remesh-fast-piston`,
base e758ce9a0 (`e758ce9a05b76c8ac78cd366c95801e9ba7d2ec6`, the brief's commit on main 68a452745), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1233-remesh-fast-piston`, scratch folder
`E:/projects/cfd/w49i-work/f1233-remesh-fast-piston-scratch`. The part is the whole item.

Size (agent): done; 0; 1; 1; 300000

(Expected done; no further registration; one heavy run, the hosted gate; one question for the maintainer, whether the
new rule becomes the default; about 300 000 bytes read.)

## The item

The acceptance of F-1233 in `docs/roadmap.json`, unchanged: "Every limit not stated here is registered in the ADR before
the run. ADR 1165's piston P-R (M0, h0 0.035, stroke T = 4 to full compression) run through the case tree keeps the
smallest mean ratio after every step and every event at or above 0.2 (ADR 0215 Q_min), with ADR 1165's other limits (tree
equals library to 1e-12, p V^gamma within 2e-2, at least 5 events, mass and volume per step within 1e-13) still met and
ADR 0215's T = 16 checks unchanged." Clauses:

- **c1** the smallest mean ratio after every step and every event of P-R through the case tree is at least 0.2;
- **c2** ADR 1165's other limits are still met (tree equals library to 1e-12, `p V^gamma` within 2e-2, at least 5
  events, mass and volume per step within 1e-13);
- **c3** ADR 0215's `T = 16` checks are unchanged.

## What was read

`AGENTS.md`, the rules (version 7) and the brief, whole. The entries of F-1233, F-305 and F-247 in `docs/roadmap.json`
(by a script). [ADR 1165](1165-f305-registration-remeshing-in-the-case-tree.md) whole, with its amendments and addenda.
[ADR 0215](0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md) whole (M1 to M7, S1, amendments
1 to 3, addendum 1). The code: `crates/rcfd-mesh/src/remesh.rs` lines 1 to 160 and 540 to 1461 (the settings, the
motion, the trigger, `Work` with every candidate, `evaluate`, `sizes_ok`, `apply` and `run`);
`crates/rcfd-api/src/dynmesh.rs` (the remeshing table, `remesher`, the schema of `dynamic_mesh`);
`crates/rcfd-api/tests/remeshing_tree_f305.rs` (P-R, L-R, R, R2); the heads of `crates/rcfd-fv/tests/remesh_f247.rs`
and of `docs/process/tolerances.md`.

No published source is used: the change is a correction of one acceptance rule of ADR 0215's own event procedure,
derived below from the purpose that ADR 0215 amendment 2 states for that rule. No new operator and no new algorithm is
added, and no vendor code, text or install was used.

## Run before this registration (disclosed)

Existing code of the base only; no code of F-1233 existed.

1. A scratch crate (`diag` in the scratch folder, path dependencies on `rcfd-mesh`, `rcfd-fv` and `rcfd-core` of the
   base, release) holds a copy of `remesh.rs` with printing added and nothing else changed (the output check of ADR 0236
   is left out of the copy). It ran the loop of ADR 1165's L-R (M0, `h0 = 0.035`, `T = 4` to `t = 4`, the piston by
   `1 - 0.3 (1 - cos(pi t / 4))` in Rust instead of the compiled expression): 7799 steps, 258 events, the smallest mean
   ratio 0.1404 after steps and after events. These are ADR 1165's numbers (its 0.1470 "after events" counts only the
   steps whose event changed the mesh).
2. The same run printed, for every cell below 0.2 after a step's event, the planes of its four points, whether it has an
   edge longer than `l_max`, and whether a candidate that would raise its cavity's smallest mean ratio exists and what
   refuses it. Result: 704 steps, from `t = 2.677` to `t = 2.870`, and **one configuration in all of them** (below).
3. `cargo test -p rcfd-fv --release --test remesh_f247 -- --nocapture --test-threads=1`, unedited, to keep its printed
   output as the record of c3 (`pt_base.log` in the scratch folder).

4. Run 1 again, printing the second-smallest mean ratio of the mesh in the steps where the held cell of the diagnosis
   is below 0.2: at least 0.2378.

No run of P-R or of anything else with a changed remesher was made.

## Diagnosis (from run 2)

The cell below 0.2 has two points on the box-edge line where the piston meets a side (`xmax` and `zmax`, at
`y = 0` and `y = 0.1`), one point on the piston, and one point on the side `zmax` alone, 0.003 to 0.004 behind the
piston near `y = 0.053` (a point of the band, pressed towards the piston). The edge between the two line points is
0.1000 long, the whole width of the box, and `l_max = 0.07`.

- Step 1 of M7 cannot split that edge: its midpoint would lie 0.004 to 0.005 from the band point, and the size rule
  refuses an edge shorter than `min(l_min, shortest of the cavity)`.
- Step 3 has candidates that raise the cavity's smallest mean ratio: the collapses of the band point onto either line
  point (0.200 to 0.288 at `t = 2.677`; 0.151 to 0.219 at `t = 2.827`). Their sizes pass the size rule. They are refused
  by one line only, the rule of ADR 0215 amendment 2 item 2: "a collapse candidate makes no edge longer than `l_max`",
  which the code reads as "no edge of the new cells is longer than `l_max`". The new cells still hold the 0.1 edge, which
  the collapse does not make.
- No other candidate improves the cell (relocations, edge removals, flips and the other collapses lower the minimum or
  are invalid).

So the cell is held by a rule that counts an edge the candidate did not make. In all 704 steps the cell has this
signature, an improving collapse exists, and that rule alone refuses it. The stroke speed matters only through the
configuration the run reaches; ADR 0215's `T = 16` run did not meet it.

## Design

**D1. The rule (derived).** ADR 0215 amendment 2 item 2 gives the rule's purpose: an improvement collapse that makes a
long edge is undone by the split of step 1, and the pair repeats. Step 1 splits the edges longer than `l_max`. An edge
that was in the mesh before the collapse and is in it after is neither made nor changed by it, so step 1's work on it is
the same with or without the collapse: it cannot start that repetition. The rule therefore needs only the edges that are
in the mesh after the collapse and were not before.

*Which edges those are.* A collapse of `b` onto `a` replaces the star of `b` by its cells that do not hold `a`, with `b`
replaced by `a` (M3). An edge of a new cell without the end `a` is an edge of the same cell before. An edge `(a, x)` of a
new cell was in the mesh before exactly when some cell before held both `a` and `x`. So the made edges are the edges
`(a, x)` of the new cells for which no cell before the collapse holds `a` and `x`.

*The rule with the setting on:* an improvement collapse (M7 step 3) is refused when one of its made edges is longer than
`l_max`. Everything else of M7 is unchanged: the size rule (`sizes_ok`), the gain of `1e-6`, the order of the candidates,
steps 1 and 2, the trigger and the thresholds of S1. The made edges are a subset of the new cells' edges, so the setting
only admits candidates; with it, a pass can apply a collapse that ADR 0215 refuses.

**D2. Opt-in (rule 3).** `RemeshSettings` gains the field `collapse_made_edges: bool`; `RemeshSettings::for_size` sets
it `false`, and with `false` the code evaluates the expression it evaluates now. So every caller of today, ADR 0215's
P-T and ADR 1165's P-R included, runs as before, bit for bit.

**D3. The case tree.** The optional table `[dynamic_mesh.remeshing]` gains the key `improvement_collapse`, an
enumeration: `"cavity_edges"` (default: ADR 0215 amendment 2, every edge of the new cells) and `"made_edges"` (D1).
`dynmesh::remesher` sets `collapse_made_edges` from it. A case that does not write the key has the default, and the
table itself stays optional, so no existing case text and no hash record changes.

**D4. Not built.** No new operator; no change of a threshold of S1; no change of steps 1 and 2 (so the long edge on the
box-edge line is split by step 1 only when its own rule allows); the Studio's inventory row of the new key (below).

## Set-ups

**P-F**: ADR 1165's P-R (its text, unchanged) with the line `improvement_collapse = "made_edges"` added to its table
`[dynamic_mesh.remeshing]`; `end_time = 4.0`. **L-F**: ADR 1165's library loop L-R with
`RemeshSettings { collapse_made_edges: true, ..RemeshSettings::for_size(0.035) }`.

M_s: ADR 0215 U2's mesh (`tetrahedralize(box_surface([0, 0, 0], [0.3, 0.1, 0.1], [6, 2, 2]), size 0.035,
quality_sweeps 3)` with the six planes).

## Estimates (arithmetic and reading done beforehand)

- With the rule of D1 the collapse of the band point is a candidate from the first event at which the cell is below
  `q_good = 0.4` and the collapse raises its cavity's minimum; run 2 shows it raising the minimum by 0.07 to 0.09 where
  it was looked at. What the run does after that collapse is not known before the run. The two runs of this remesher
  that did not meet the configuration measured 0.241 (ADR 0215 P-T, `T = 16`) and 0.288 (ADR 0215's scratch D-b,
  `T = 4`), and run 4 gives 0.238 for the other cells of this run while the cell is held. Estimate for c1: **0.24**.
- Steps, events, `p V^gamma`, mass and volume per step: ADR 1165's measured values for P-R (7799 steps, 258 events,
  2.35e-4, 5.2e-15, 4.7e-15); the run differs from P-R only after `t = 2.6`.
- Tree against library: the same floating-point operations in the same order, estimate 0.
- Time: ADR 1165's R2 took about 60 s (tree and library run); the same here.

## Checks and limits (fixed here, before any code)

All in release. New test file `crates/rcfd-api/tests/remeshing_fast_piston_f1233.rs` (A, E12) and a new unit-test module
`tests_f1233` in `crates/rcfd-mesh/src/remesh.rs` (U4). No existing test file is edited.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A-Q (c1) | P-F through the tree: the smallest mean ratio of the tree's mesh after every step (the absolute mean ratio of the four points of every cell); and on L-F the smallest mean ratio after every step before its event and after every event | `>= 0.2` | F-1233's acceptance (ADR 0215 `Q_min`) | 0.24 | 1.2 | code verification |
| A-eq (c2) | P-F through the tree against L-F: the same number of steps, the same cell count after every step, `rho`, `p` relative to their largest library value, `u` relative to `c0 = sqrt(1.4)`, and the final time | `<= 1e-12` | F-1233's acceptance (ADR 1165 R-eq) | 0 | inf | code verification |
| A-A1 (c2) | tree P-F: `p_bar V^gamma / (p0 V0^gamma) - 1` at `t = 4` | `abs <= 2e-2` | F-1233's acceptance (ADR 1165 R-A1) | 2.4e-4 | 85 | solution verification |
| A-B4 (c2) | L-F: events that changed the mesh | `>= 5` | F-1233's acceptance (ADR 1165 R-B4) | 258 | 52 | code verification |
| A-B2s (c2) | tree P-F: every step, `sum rho V` against the step before | relative `<= 1e-13` | F-1233's acceptance (ADR 1165 R-B2s) | 5.2e-15 | 19 | code verification |
| A-B3 (c2) | tree P-F: after every step, `sum V` against `0.01 x_p(t)` | relative `<= 1e-13` | F-1233's acceptance (ADR 1165 R-B3) | 4.7e-15 | 21 | code verification |
| T16 (c3) | `crates/rcfd-fv/tests/remesh_f247.rs`, unedited (`git diff` of the base empty), passes; and its printed output on the final code equals the base's of run 3 line for line, the wall times apart | as stated | F-1233's acceptance ("ADR 0215's T = 16 checks unchanged"); [tolerances](../process/tolerances.md), bit-identity of default output | holds | - | unchanged default output |
| D-305 | `crates/rcfd-api/tests/remeshing_tree_f305.rs`, unedited, passes (K, D1b, E, N1, R2), and R2's two printed lines equal ADR 1165's record: 7799 steps, 258 events, 0.1404 after the steps at `t = 2.870`, 0.1470 after the events at `t = 2.844` | as stated | rule 3; tolerances, bit-identity of default output | holds | - | unchanged default output |
| H1, BH | `case_hashes_w48u` and `baseline_hashes`, unedited | pass | rule 3 | pass | - | unchanged default output |
| U4 | on M_s, for every collapse candidate of every ordered pair of joined points that is valid (M4): the longest made edge by D1's rule (no cell before holds `a` and `x`) equals the longest edge of the set difference "edges of the cells after" less "edges of the cells before", built from all cells; it is at most the longest edge of the new cells; set-up: at least 50 valid candidates, at least one whose longest made edge is shorter than the longest edge of its new cells, and at least one that makes an edge | equal bit for bit; as stated | first principles (D1's derivation by a second route) | holds | - | code verification |
| E12 | P-F with `improvement_collapse = "nearest"`: the diagnostics name `dynamic_mesh.remeshing.improvement_collapse` | as stated | F-259's acceptance (located errors), as ADR 1165 E | holds | - | code verification |
| G | the registered run (below) | the rule below | the brief | - | - | unchanged default output |

The negative control of A-Q is on main: ADR 1165's ignored record
`r_remeshed_piston_through_the_tree_equals_the_library_run_known_miss` (0.1404 with the default rule), and MU1 below
repeats it on A's own code path.

**D-files (a precondition).** `git diff e758ce9a0 -- crates apps` shows only `crates/rcfd-mesh/src/remesh.rs`,
`crates/rcfd-api/src/dynmesh.rs`, the new test file and its mutation patch; no golden, hash table, fixture or existing
test changes; `docs/roadmap.json` and the ledger are unchanged.

**The Studio inventory** (`apps/studio-web/capabilities/inventory.json`) is not edited here. It gains one row,
`case:dynamic_mesh.remeshing.improvement_collapse` (string, enum `["cavity_edges", "made_edges"]`), and the counts
`case_key` and `total` rise by one; no row changes. This is an additive edit of the class of rule 3, reported for the
lead to re-record with `npm run capabilities`.

## Development runs (as ADR 0215 allowed its own)

While the code is written, the changed remesher may be run on scratch set-ups that are not P-F, L-F or M_s, to find
coding errors: ADR 0215's D-b (the box `[0, 0.8] x [0, 0.1] x [0, 0.12]`, surface `[16, 2, 3]`, `h0 = 0.035`, `T = 4`
to `2T`). They are listed in the addendum. They cannot change the design or a limit without an amendment written before
the registered run.

## Mutations (rule 16)

Each is applied alone on the final tree by an exact text replacement, the named test is run once, and the file is
restored and compared byte for byte.

| Id | Mutation | Must fail |
| --- | --- | --- |
| MU1 (committed as `crates/rcfd-api/tests/remeshing_fast_piston_f1233.mutation.patch`) | the event procedure ignores the setting (ADR 0215's expression always) | A (A-Q) |
| MU2 | the tree ignores the key (`collapse_made_edges` stays `false`) | A (A-eq or A-Q) |
| MU3 | the longest made edge is taken as 0 (no improvement collapse is refused for length) | U4 |
| MU4 | the made-edge test is inverted (an edge counts as made when a cell before does hold `a` and `x`) | U4 |

## The registered run

One full gate on GitHub on the final head: `git push origin HEAD:refs/heads/gate/f1233-remesh-fast-piston`, then
`gh workflow run gate.yml --ref gate/f1233-remesh-fast-piston -f os=windows-latest -f shards=4`. By the brief the run is
handed back as WAITING ON GATE with its id; the lead reads it.

**The base** is the latest completed gate at or before the base commit: run 50249096049 (main 5c7f29c25, an ancestor of
the base, scheduled, windows-latest, 4 shards), every job green, so its failed set is empty.

**Rule G.** The run is met when the tests this work added (A and E12 of the new file, U4) are in its logs as `ok`, the
fmt and clippy steps pass, and its set of failed tests holds no test that failed nowhere in the base run. A failed test
outside the base's is this work's miss until shown otherwise.

**Local runs** (release, `CARGO_BUILD_JOBS=4`, `CARGO_TARGET_DIR` in the scratch folder, the free memory read before
each build): the new test file; `cargo test -p rcfd-mesh --release --lib remesh` (U1 to U4 and the tests of ADR 0236);
`remesh_f247` (T16); `remeshing_tree_f305` (D-305); H1 and `baseline_hashes`; `case_schema_page` and `docs_site` (the
page `docs/case-schema.md` is edited); each mutation against its test; `rustfmt --check` on every tracked `.rs` file of
`rcfd-mesh` and `rcfd-api`; `cargo clippy -p rcfd-mesh -p rcfd-api --all-targets -- -D warnings`;
`git apply --check` on every tracked mutation patch; `python scripts/roadmap_proposals.py check`;
`python scripts/process_report.py --check`.

## Decision rule

Done for F-1233 if every check of the table holds in the local runs with no amendment that changes the design or a
limit, D-files holds and every mutation is caught; partial otherwise, with the miss named. A miss of a limit becomes an
ignored `*_known_miss` record with the limit intact and the measured number (rule 2). The gate (G) is read by the lead.
Todo if the code cannot be built as designed.

## What is not covered

- The CLI: A runs the case through `Simulation`, as ADR 1165's R; `rcfd run` with the key is not run (ADR 1165's X1 runs
  the binary with the default rule).
- Other meshes, sizes, strokes and boxes: the limit is shown on P-F alone. The rule removes one cause of a held cell; it
  is no bound on the mean ratio.
- The re-expansion (`t` from 4 to 8): the acceptance ends at full compression.
- The default: with the key absent the miss of ADR 1165 R-Q stays (question Q1).

## Open questions for the maintainer

- **Q1. The default of `improvement_collapse`.** Options: (a) keep `"cavity_edges"` as the default and `"made_edges"`
  opt-in (as built: no result of an existing case changes); (b) make `"made_edges"` the default of the tree and of
  `RemeshSettings::for_size`, which changes the results of remeshing cases and needs ADR 0215's P-T and ADR 1165's R2
  run again as new records. Recommendation (b) after one release with (a), since the default rule holds cells for a
  reason that is not its purpose. It is not taken here: it changes a default result (rule 6).

## Addendum 1: results (2026-12-18)

Commits: registration 6c689a0c9; code, tests and the two pages 25800ab70; the mutation
patch, the proposal file and this addendum after it. Release builds on Windows, `CARGO_BUILD_JOBS=4`, `--offline`, the
target folder in the scratch folder. No limit and no part of the design changed; there is no amendment.

**Built** (D1 to D3 as registered): `crates/rcfd-mesh/src/remesh.rs` (the field `RemeshSettings::collapse_made_edges`,
`false` in `for_size`; `Work::made_longest`; one changed expression in step 3 of `Work::run`; the unit-test module
`tests_f1233`); `crates/rcfd-api/src/dynmesh.rs` (the key `improvement_collapse` of the table's schema and its use in
`remesher`); `crates/rcfd-api/tests/remeshing_fast_piston_f1233.rs` with its mutation patch; one row of
`docs/case-schema.md` and one paragraph of `docs/dynamic-mesh.md`. `comp.rs`, `sim.rs` and `rcfd-fv` are not edited.

| Check | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| **A-Q (c1)** | `>= 0.2` | tree after every step **0.2043**; L-F after the steps 0.2041, after the events 0.2125 | met (margin 1.02; the estimate was 0.24) |
| A-eq (c2) | `<= 1e-12` | 0 in `rho`, `p`, `u` and time; 7599 steps with equal cell counts | met |
| A-A1 (c2) | `abs <= 2e-2` | 2.350e-4 | met |
| A-B4 (c2) | `>= 5` | 306 | met |
| A-B2s (c2) | `<= 1e-13` | 5.03e-15 | met |
| A-B3 (c2) | `<= 1e-13` | 4.66e-15 | met |
| T16 (c3) | unedited, passes, the same printed output | `git diff` of the base empty; 2 passed; the printed output equals the base's line for line apart from the wall times (A1 3.692e-6, A2 9.447e-6, 1806 events, Q 0.2407, 435 splits, 454 collapses, 337 removals, 5 flips, 2086 relocations, 55497 steps) | met |
| D-305 | unedited, passes, R2's record | 5 passed, 2 ignored; R2: 7799 steps, 258 events, 0.1404 after the steps at `t = 2.8701`, 0.1470 after the events at `t = 2.8437` | met |
| H1, BH | pass | `case_hashes_w48u` 1 passed; `baseline_hashes` 3 passed, 1 ignored (as before) | met |
| U4 | equal bit for bit; set-up | 501 valid collapses, all equal; 29 whose longest made edge is shorter than the longest edge of the new cells; 501 that make an edge | met |
| E12 | the path named | `dynamic_mesh.remeshing.improvement_collapse` | met |
| D-files | as stated | `git diff e758ce9a0 -- crates apps`: `dynmesh.rs`, `remesh.rs`, the new test file and its patch | met |
| `case_schema_page`, `docs_site` | pass | 2 passed; 2 passed | met |

**Reading of A-Q.** The cell of the diagnosis is no longer held: its collapse is taken, and the run has 306 events
against 258. The limit is met by 0.004, not by the 0.04 of the estimate. A scratch run after the registered run (the
committed remesher copied into the scratch crate with printing; it reproduces 7599 steps, 306 events and 0.2041) shows
what sets the new minimum: another cell on a long edge of the piston's rim, here the edge from corner to corner along
`z` at `y = 0`, 0.1 long, with a band point on the side `ymin` 0.007 from its midpoint. It is below 0.23 for 180 steps
(`t = 2.076` to `2.191`) and reaches 0.2043. Its improving collapses make edges of 0.072 to 0.086, longer than
`l_max = 0.07`, so D1's rule refuses them, as it should. The common cause of both cells is not removed by this work: a
rim edge of 0.1 that step 1 cannot split while a band point lies beside its midpoint. How that edge arises was not
traced (a step-2 collapse along the rim, which ADR 0215 amendment 2 item 3 allows up to `2 l_max`, is the likely source).
The limit holds on P-F; the rule is no bound on the mean ratio, and another mesh or stroke can fall below 0.2. The
follow-up below asks for the cause.

**Development run** (scratch, ADR 0215's D-b, the changed remesher of the library): with the default rule 16505 steps,
1144 events, smallest mean ratio 0.2649; with `collapse_made_edges` 16405 steps, 1141 events, 0.2658; no failure, the
operator counts alike (collapses 525 and 583).

**Mutations** (each applied alone to the worktree file by an exact replacement, its test run once, the file restored and
compared byte for byte; deviation: the worktree, not a copy).

| Id | Must fail | Result |
| --- | --- | --- |
| MU1 (committed) | A (A-Q) | failed: A-Q 0.1404 (after the steps 0.1404, after the events 0.1470), ADR 1165's numbers |
| MU2 | A | failed: A-eq, the cell count after every step |
| MU3 | U4 | failed: collapse 1 onto 0, 0 against 0.1 |
| MU4 | U4 | failed: collapse 1 onto 0, 0.0433 against 0.1 |

**Format and lints.** `rustfmt --edition 2021 --check` on every tracked `.rs` file of `rcfd-mesh` and `rcfd-api`: clean.
`cargo clippy -p rcfd-mesh -p rcfd-api --all-targets -- -D warnings`: clean. `git apply --check` on the 342 tracked
mutation patches: all apply except the two the brief names as stale (`canvas-f1150.spec` and
`overset_fingerprints_adr0748`).

**Deviations and disclosures.**

- A's registered run (25800ab70's code before rustfmt laid out a few of its lines, with no other change) was made once. A ran a second time
  with the other test files of `rcfd-api` on the formatted code, by an oversight in the command; it printed the same
  numbers. U4 ran once before A and once after the formatting, with the same output.
- The scratch diagnosis of the new minimum was run after the registered run and changed nothing.
- `docs_site` was run after the mutations; the ADR text added since is this addendum.
- The base run of T16 took 287 s and the run after 192 s (the machine's load); the comparison leaves the times out.

**Not run / not done.** The gate (G) is dispatched after this addendum and read by the lead. The Studio inventory row
is not regenerated (below). `rcfd run` with the key was not run (registered as not covered).

**Additive golden edit (for the lead, rule 3).** `apps/studio-web/capabilities/inventory.json` gains one row after
`case:dynamic_mesh.remeshing.h0`, written here in the form of its neighbours and not produced by `npm run capabilities`:

    {"id":"case:dynamic_mesh.remeshing.improvement_collapse","kind":"case_key","source":"settings.schema","type":"string","enum":["cavity_edges","made_edges"]},

with `case_key` and `total` raised by one, and the count of `dynamic_mesh` in `docs/studio-coverage.md` raised by one.

Actual size: done; 0 further registrations; 1 heavy run (the gate); 1 question (Q1); about 330 000 bytes read.

**Decision by the registered rule: done.** Every check of the table holds in the local runs with no amendment, D-files
holds and every mutation was caught. c1 is met with a margin of 2 %; that is stated above and in the note.

### For the lead: roadmap entries

> status: done

> ADR 1243, 2026-12-18, done: with [dynamic_mesh.remeshing] improvement_collapse = "made_edges" (RemeshSettings::collapse_made_edges; opt-in, the default unchanged bit for bit) an improvement collapse is refused for length only by the edges it makes, and ADR 1165's piston P-R with the stroke T = 4 through the case tree keeps the smallest mean ratio at 0.204 after every step and 0.212 after every event (limit 0.2; 0.140 with the default rule, where a 0.1 long edge of the piston's rim that the collapse does not make held one cell for 704 steps), the tree equal to the library run to 0 over 7599 steps, p V^gamma 2.35e-4, 306 events, mass 5.0e-15 and volume 4.7e-15 per step, and ADR 0215's T = 16 run prints the same record as before.

> follow-up: "Local remeshing splits a long edge of the piston's rim that a nearby band point protects", deps F-1233; acceptance as in `docs/roadmap/proposals/1243-F-1233.json` (the smallest mean ratio at least 0.25 on P-F, no long edge left on a box-edge line).

F-305's gap names this miss; with the key the limit is met, with the default it is not (Q1). Whether F-305 moves is the
lead's.

## Open questions for the maintainer (addendum)

Q1 of the registration stands, with the measured numbers: the default rule leaves 0.140 on P-R, `made_edges` 0.204.
Recommendation, made more exact by the result: (a) now, and (b) once the follow-up has removed the long rim edge,
since 0.204 is a thin margin to make a default of.

## Addendum 2: the registered gate run (2026-12-18)

Run **50281839127** (`gate.yml`, windows-latest, 4 shards) on ea2ce1d9f (`ea2ce1d9f260e031cc49ddc283feb6a7e92f3022`),
made once, read from its jobs and its four `gate-windows-latest-*` artifacts. Conclusion: failure. Shards 3 and 4,
`decide` and `complete` succeeded; the test step of shards 1 and 2 failed, one test each. The progress logs hold 7252
`ok` and **2 failed**. The fmt and clippy steps passed.

| Failed test | In the base 50249096049 | Whose |
| --- | --- | --- |
| `rcfd-api/mesh_interfaces_f1030::k2b_the_inventory_holds_the_five_keys` | passed | this work's |
| `rcfd-api/sliding_named_interface_f1031::k2b_the_inventory_holds_the_new_key` | passed | this work's |

Both failed in the first run and in the gate's re-run, with the same line: "K2b: live 985 rows, committed 984 rows;
live equals committed: MISSED". Each compares the `case_key` rows of the live case schema with those committed in
`apps/studio-web/capabilities/inventory.json`. The schema has the new key
`dynamic_mesh.remeshing.improvement_collapse`, and the committed inventory does not have its row. Neither is a flake and
neither is new to main: they are the consequence of the registration's choice to leave the inventory row to the lead.
The registration's statement that the gate does not look at the inventory was wrong: these two tests of `rcfd-api`
(ADR 1111 amendment 2, ADR 1114) do, and they were not found in the reading.

This work's tests in the logs: `remeshing_fast_piston_f1233::a_fast_piston_keeps_the_mean_ratio_through_the_tree` (55.8
s), `remeshing_fast_piston_f1233::e12_an_unknown_rule_is_a_located_error` and
`rcfd_mesh::remesh::tests_f1233::u4_made_edges_of_a_collapse_are_the_edges_new_to_the_mesh` are `ok`. So are the
unedited `remesh_f247` (P-T and N2), `remeshing_tree_f305` (K, D1b, E, N1, R2, X1, X2), `case_hashes_w48u` and
`baseline_hashes`.

**Rule G: not met** (two failed tests outside the base's empty set, both this work's).

**The fix and why it is not made here.** One added row in `apps/studio-web/capabilities/inventory.json`, after
`case:dynamic_mesh.remeshing.h0` (the row of addendum 1), with `case_key` 984 to 985 and `total` 1420 to 1421, and the
count of `dynamic_mesh` in `docs/studio-coverage.md` raised by one; no row changes or leaves. That file is a committed
record that tests compare against, and the lead's instruction for this step is to stop where a fix needs an edit of one.
The edit is of the additive class (rule 3; the maintainer's standing yes of 2026-12-17 for additive inventory rows, as
used by ADR 1165 amendment 3). After it, a second gate run is needed.

The decision of addendum 1 (done by the local checks) stands for the acceptance; the item is not ready to merge until
the inventory row is in and a gate run is green.

## Addendum 3: the inventory row (2026-12-18)

On the lead's word, under the maintainer's standing answer of 2026-12-17 (a regeneration whose only change is added rows
for new case keys, with the counts), the Studio inventory was regenerated, not edited by hand: `npm run capabilities` in
`apps/studio-web` with `RCFD_BIN` pinned to the release `rcfd` built from 38e15925b (with `rcfd-runner` and `rcfd-mcp`
of the same build beside it). It is its own commit, 726bef59d. Its diff, read with `git diff`:

- `apps/studio-web/capabilities/inventory.json`: one row added,
  `case:dynamic_mesh.remeshing.improvement_collapse` (string, enum `["cavity_edges", "made_edges"]`); `case_key` 984 to
  985; `total` 1420 to 1421. No row removed, renamed or retyped.
- `docs/studio-coverage.md` (written by the same command): the counts 984 to 985 and 1420 to 1421, and `dynamic_mesh`
  50 to 51.

The two tests that failed in run 50281839127, run again locally once on that commit (release):
`mesh_interfaces_f1030::k2b_the_inventory_holds_the_five_keys` and
`sliding_named_interface_f1031::k2b_the_inventory_holds_the_new_key` pass, each with "live 985 rows, committed 985 rows;
live equals committed: met".

A second gate run is dispatched on the head that holds this addendum; the lead reads it. No limit, check or decision of
this ADR changed.

## Addendum 4: the second gate run and the decision (2026-12-18)

Run **50300707931** (`gate.yml`, windows-latest, 4 shards) on 8ef1e9f61 (`8ef1e9f61ffefe1d31bd42b95a145ce3ed3d8717`), made
once, read from its jobs and its four `gate-windows-latest-*` artifacts. Conclusion: success. `decide`, the four shards
(fmt, clippy and the test steps) and `complete` succeeded. The progress logs hold 7254 `ok` and **0 failed**, so the
failed set is empty, as is the base's (50249096049).

In the logs as `ok`: this work's `remeshing_fast_piston_f1233::a_fast_piston_keeps_the_mean_ratio_through_the_tree`
(57.4 s), `remeshing_fast_piston_f1233::e12_an_unknown_rule_is_a_located_error` and
`rcfd_mesh::remesh::tests_f1233::u4_made_edges_of_a_collapse_are_the_edges_new_to_the_mesh`; the two tests that failed
in run 50281839127 (`mesh_interfaces_f1030::k2b_the_inventory_holds_the_five_keys`,
`sliding_named_interface_f1031::k2b_the_inventory_holds_the_new_key`); and the unedited `remesh_f247` P-T,
`remeshing_tree_f305` R2, `case_hashes_w48u` H1 and `baseline_hashes`.

**Rule G: met**, on the second run; the first run (addendum 2) missed it for the inventory row alone.

**Decision by the registered rule: done**, as in addendum 1: every check of the table holds with no amendment of the
design or a limit, D-files holds apart from the regenerated inventory of addendum 3 (additive, its own commit 726bef59d,
for the maintainer's list), and every mutation was caught. c1 is met with a margin of 2 % (0.2043 against 0.2), and the
cause that sets that minimum is the follow-up's. The gate branch was deleted from origin after the run was read.

Actual size, final: done; 0 further registrations; 2 heavy runs (two gates, the registration expected 1); 1 question
(Q1); about 350 000 bytes read.
