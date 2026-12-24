# ADR 1449: F-1237 registration: a long edge of the piston's rim beside a band point is split

Status: **REGISTERED 2026-12-24, written before any code of F-1237 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1237-rim-edge-split.md` ([the brief](briefs/f1237-rim-edge-split.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1237-rim-edge-split` at 6b12c4f16. Scratch folder `E:/projects/cfd/w49i-work/f1237-scratch`.

Size (agent): done; 0; 1; 1; 300000

## Acceptance, by clause

- **c1** On P-F ([ADR 1243](1243-f1233-registration-remeshing-fast-piston-collapse-rule.md)) and on P-R with the default collapse rule ([ADR 1165](1165-f305-registration-remeshing-in-the-case-tree.md)) no edge on a box-edge line stays longer than `l_max = 2 h0 = 0.07` for more than **50 steps in a row**.
- **c2** On both the smallest mean ratio after every step and every event is at least 0.25.
- **c3** ADR 1243's other checks still hold.
- **c4** Every default keeps every bit.

**Why 50.** The piston moves at most `0.3 pi / 4 = 0.236` per unit of time and a run of 7600 steps to `t = 4` has a mean step of 5.3e-4. In 50 steps the piston moves at most 6.2e-3, about a third of the shortest wanted edge `l_min = 0.0175`: the cells beside the edge have hardly changed. ADR 1243 saw one such edge hold a cell for 704 steps and another for 180. A *streak* is counted for each pair of positions: an edge is the same as one of the step before if it lies on the same line and its ends moved by less than `l_min / 2` along it.

**How c2 reads for P-R.** Its result with every key at its default may not change (c4), and it is 0.140. "The default rule" is therefore the default of `improvement_collapse`; the remedy of this item is switched on in both runs.

## What was read

The brief's list whole, and `crates/rcfd-mesh/src/remesh.rs` lines 1 to 170 and 540 to 1485. No published source is used: the operator below is put together from the split and the collapse of ADR 0215. No vendor code or text was used.

## What the code says

An edge on a box-edge line lies on two planes. Only a split (step 1), or a collapse of one of its ends along the line, can remove it; edge removal refuses it. Step 1 tries one point, the midpoint. A band point `v` beside the midpoint then gives an edge shorter than `min(l_min, shortest of the cavity)`, or a cell below `min(q_split, before)`, and the split is refused. Nothing else in the event looks at the long edge, so it stays until `v` has gone away for another reason. ADR 0215's step 2 may make such an edge, up to `2 l_max`, counting on step 1 to split it in the next pass.

## Design

**D1. The absorbing split.** When the midpoint split of a long edge `(a, b)` on two planes is refused, a second candidate is formed for each point `v` that is joined to `a` or `b` by a cell of the edge's ring and whose planes are a subset of the edge's planes: the edge is split at a point `m` and `v` is collapsed onto `m` in the same operator. Its cavity is the ring of the edge and the star of `v`; its cells are those of the split without the ones that hold both `m` and `v`, with `v` replaced by `m`. `m` is the midpoint or the foot of `v` on the line. The candidate goes through the validity test of ADR 0215 M4, its size rule with the cap `l_max`, its quality rule of a split (`min(q_split, before)`) and its conservative remap (M5, M6), all unchanged; the one with the largest smallest mean ratio is taken.

**D2. Opt-in.** A field `absorbing_split: bool` of `RemeshSettings`, `false` in `for_size`; a key `long_edge_split` in `[dynamic_mesh.remeshing]` with `"midpoint"` (default) and `"absorbing"`. With `false` no candidate is formed. The flip is a question for the maintainer.

**D3. Stage 1** (scratch copy, no library code): the streaks and the source of the long rim edges are traced on P-F and P-R with today's code, and D1 is tried there. These runs are not blind and are disclosed. If D1 does not meet c1 and c2, what else is needed is fixed by an amendment, with the numbers, before library code. Since the operator is thus shaped on P-F and P-R, a **held-out set** is fixed now and is run only with the final code:

- **HO1** the box `[0, 1] x [0, 0.12] x [0, 0.08]`, surface `[20, 3, 2]`, `h0 = 0.035`, the stroke of P-F;
- **HO2** ADR 0215's D-b (`[0, 0.8] x [0, 0.1] x [0, 0.12]`, `[16, 2, 3]`, `h0 = 0.035`, `T = 4`), piston from 0.8 to 0.32, to full compression;
- **HO3** P-F with `h0 = 0.045`, `l_max = 0.09` below the box's 0.1.

Each with both collapse rules, as the remesher alone (no flow): the piston in 7600 equal time steps.

## Checks

New file `crates/rcfd-api/tests/remeshing_rim_edge_f1237.rs` (A, E), unit tests in `crates/rcfd-mesh/tests/remesh_rim_edge_f1237.rs` (U, H).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A-L | c1 | P-F and P-R with the key, library loop: longest streak of a rim edge above `l_max` | `<= 50` steps | acceptance; the number above | 5 | 10 | code verification |
| A-Q | c2 | the same runs, through the tree after every step, and the library loop before and after every event | `>= 0.25` | acceptance | 0.26 | 1.04 | code verification |
| A-eq | c3 | tree against library loop: steps, cells per step, `rho`, `p`, `u`, time | `<= 1e-12` | ADR 1243 A-eq | 0 | inf | code verification |
| A-A1 | c3 | `p V^gamma` at `t = 4` | `<= 2e-2` | ADR 1243 A-A1 | 2.4e-4 | 85 | solution verification |
| A-B4 | c3 | events that changed the mesh | `>= 5` | ADR 1243 A-B4 | 300 | 60 | code verification |
| A-B2s, A-B3 | c3 | mass per step; volume | `<= 1e-13` each | ADR 1243 | 5e-15 | 20 | code verification |
| C | c1 | the same streak with the key at its default, both runs | above 50 | ADR 1243: 704 and 180 steps | 700, 180 | 3.6 | code verification (negative control) |
| U | - | the operator on a made mesh with a band point beside the midpoint of a rim edge: the midpoint split is refused, the absorbing one is taken, the edge and `v` are gone, the volume and the totals carried over | refused; taken; relative 1e-13 | ADR 0215 B2s | 1e-15 | 100 | code verification |
| H | c1 | HO1 to HO3, both rules: streak; smallest mean ratio with the key; no failure | `<= 50`; `>= 0.2` | the number above; ADR 0215 `Q_min` | 5; 0.25 | 1.25 | code verification |
| E | - | an unknown value of the key is a located error; the key absent leaves the case's text and hash | as said | ADR 1165 E, D1b | holds | - | code verification |
| Z | c4 | unedited: `remeshing_fast_piston_f1233`, `remeshing_tree_f305`, `remesh_f247`, unit tests of `rcfd-mesh`, `case_hashes_w48u`, `baseline_hashes`; the printed records of the first three equal ADR 1243's | 0 failed; equal | rule 3 | equal | exact | unchanged default output |
| Q | - | clippy `-D warnings`, format, `docs_site`, `case_schema_page`, the inventory tests, every mutation patch, `process_report.py --check`, the proposal | clean | rule 7 | clean | exact | code verification |

**Mutations** (committed): MU1, the absorbing split is never formed (A-L). MU2, the tree ignores the key (A). MU3, the quality rule is left out for the new operator (A-Q or U).

## Decision rule

*done* if c1 to c4 hold as tabled and all mutations are caught. H is a check like the others: a miss there leaves the item *partial*, and is named. A miss becomes an ignored known-miss test; no limit is moved after a run.

## Not covered

The re-expansion, other shapes than boxes, more than one moving plane, a bound on the mean ratio for every mesh.

## Open questions for the maintainer

- **Q1.** Whether the new splitting, and with it `made_edges` (ADR 1243 Q1), becomes the default. It changes results of remeshing cases. Recommendation after the results.

## Amendment 1 (2026-12-24, after stage 1, before any library code): the operator

Stage 1 ran in a scratch copy: P-F and P-R in ADR 1243's library loop. The held-out set was not run.

| Run | Steps, events, splits | Smallest mean ratio after steps | Longest streaks of a rim edge above `l_max` |
| --- | --- | --- | --- |
| P-F, today's code | 7599, 306, 57 | 0.2041 | 885, 680, 535, 400, 379 |
| P-R, today's code | 7799, 258, 45 | 0.1404 | 1751, 931, 696, 450, 402 |
| P-F, D1 as registered | 7384, 190, 30 | 0.2973 | **715, 223** |
| P-R, D1 as registered | 7571, 212, 30 | 0.3385 | none |
| P-F, shifted split only (at `l_min`) | 7465, 698, 639 | 0.3503 | 259, 144, 79 |
| P-R, shifted split only (at `l_min`) | 7372, 402, 259 | 0.3278 | none |
| P-F, the best of both | 7337, 891, 776 | 0.2947 | none |
| P-R, the best of both | 7382, 459, 341 | 0.3464 | none |
| P-F, D1 first, then the shifted split at `l_min` | 7384, 914, 768 | 0.3415 | none |
| the same at `1.25 l_min`; at `1.5 l_min` | 7348, 189, 34; 7434, 188, 32 | 0.3369; 0.3415 | none; none |
| P-R, D1 first, then the shifted split at `l_min` | 7571, 212, 30 | 0.3385 | none |

The first two rows equal ADR 1243's and ADR 1165's records.

**Why D1 alone misses c1 on P-F.** The two edges left are refused for size only. The midpoint split would have a mean ratio of 0.55 and 0.45, but its shortest edge is 0.0154 and 0.0150, just below `l_min` = 0.0175. To absorb the points beside them would make poor cells (0.24, 0.21) or invalid ones.

**D1b, added.** When no absorbing split is accepted, the edge is split by the plain operator at a shifted point: for each point `v` of the edge's ring, the two points of the line at the distance `1.5 l_min` from `v`; if none of them is accepted, those at `l_min`. The same tests apply, and both halves and every other new edge must be at most `l_max`. Of the accepted ones of a distance the one with the largest smallest mean ratio is taken.

**Why `1.5 l_min` first.** At exactly `l_min` the band's motion shortens the new edge below `l_min` in the next steps, step 2 collapses the new point again, and the pair repeats (768 splits). With a reserve it does not (32). It is the only number of the operator that was tried in more than one value; 1.25 does as well.

**D1c.** Both operators also serve a long edge that the midpoint split leaves for any other reason. Edges that are not on a box-edge line are not touched.

The checks, limits, held-out set and mutations stay. MU1 stops both operators. One mutation is added, MU4: the shifted split is left out (A-L on P-F). U gets a second case, a point beside the edge that only the shifted split can serve.

## Amendment 2 (2026-12-24, after the first run of the tests and mutations): a check of the quality rule

**MU3 was not caught.** Without the quality rule both A tests pass: P-F takes 7416 steps instead of 7434, so the rule does decide there, but the improvement step of the same event repairs the poor cell before anything is measured. A-Q alone therefore does not show that the rule is there, and neither did U: in 5880 made boxes of U's kind the rule never decided.

**U-Q, added before it was run.** P-F's box, the remesher alone, the key at its default and `made_edges`, 7600 equal steps, so that long rim edges stay. At every step at which one is there, a copy of the mesh takes one pass with the key on and without the improvement step (`q_good` = 0). Each such pass must leave the smallest mean ratio at `>= min(q_split, the one before)`, `q_split` = 0.25 (D1's rule, ADR 0215 M7), to 1e-12; and the new operators must have split an edge in at least 5 of the passes, otherwise the check says nothing.

MU3 is to be caught by U-Q. All else stays; no limit was moved.

## Addendum 1: results (2026-12-24)

Built: `crates/rcfd-mesh/src/remesh.rs` (`RemeshSettings::absorbing_split`, `Work::cand_split_line`, `Work::cand_split_absorbing`, four lines in step 1 of `Work::run`), `crates/rcfd-api/src/dynmesh.rs` (the key `long_edge_split`), two test files, two documentation pages, one row of the Studio's inventory. No limit was changed.

| Id | Limit | P-F (`made_edges`) | P-R (`cavity_edges`, the default) | |
| --- | --- | --- | --- | --- |
| A-L longest streak | `<= 50` | 0 | 0 | met |
| A-Q tree, every step | `>= 0.25` | 0.3418 | 0.3387 | met |
| A-Q library, after steps; after events | `>= 0.25` | 0.3415; 0.3544 | 0.3385; 0.3595 | met |
| A-eq | `<= 1e-12` | 0 in all, 7434 steps | 0 in all, 7571 steps | met |
| A-A1 | `<= 2e-2` | 2.348e-4 | 2.346e-4 | met |
| A-B4 | `>= 5` | 188 | 212 | met |
| A-B2s; A-B3 | `<= 1e-13` | 5.4e-15; 4.7e-15 | 5.7e-15; 4.7e-15 | met |
| C, key at its default: streak; mean ratio | above 50 | 885; 0.2041 | 1751; 0.1404 | met |

A streak of 0 means that no rim edge above `l_max` was left after any step. "After events" counts, as in ADR 1243, only the steps whose event changed the mesh.

The held-out boxes, first run on the final code:

| H | Collapse rule | Streak, key on (50) | Mean ratio, key on (0.2) | Key off: streak, mean ratio |
| --- | --- | --- | --- | --- |
| HO1 | default | 0 | 0.3147 | 2271, 0.2703 |
| HO1 | `made_edges` | 0 | 0.3421 | 958, 0.3096 |
| HO2 | default | 0 | 0.2880 | 1184, 0.2880 |
| HO2 | `made_edges` | 0 | 0.2850 | 2522, **0.3318** |
| HO3 | default | 0 | 0.3327 | 2506, 0.3043 |
| HO3 | `made_edges` | 0 | **0.2442** | 1361, **0.3537** |

All met. **But the smallest mean ratio is not better everywhere:** with `made_edges` it is lower with the key on HO2 and HO3, and on HO3 it is below the 0.25 that holds on P-F. The key takes away the long rim edges on every box; it is no bound on the mean ratio.

| Other | Result | |
| --- | --- | --- |
| U absorbed: midpoint split refused, absorbing one taken, the point gone | mean ratio 0.130 to 0.400, volume and total within 3.3e-16 (1e-13) | met |
| U clear of: only the shifted split serves | taken, 1.3e-16 (1e-13) | met |
| U-Q (amendment 2): 2102 passes, all with a new split | smallest margin over `min(0.25, before)` +0.0001 (`>= -1e-12`) | met |
| E | the path is named; the default leaves text and hash alone | met |
| Z | `remesh_f247` (1806 events, Q 0.2407, 435 splits, 454 collapses, 337 removals, 5 flips, 2086 relocations), `remeshing_tree_f305` (7799 steps, 258 events, 0.1404, 0.1470), `remeshing_fast_piston_f1233` (7599, 306, 0.2043, 0.2041, 0.2125), the unit tests of rcfd-mesh (82 pass, 2 ignored), `case_hashes_w48u` and `baseline_hashes` pass unedited; the printed records are the old ones | met |
| Q | `fmt_check.py` over all crates, clippy on rcfd-mesh and rcfd-api, `docs_site`, `case_schema_page`, the inventory tests pass; every mutation patch of the tree applies | met |

| Mutation | Result |
| --- | --- |
| MU1 neither operator is formed | caught on P-F: streak 885 |
| MU2 the tree ignores the key | caught on P-F: the cell counts of tree and library differ |
| MU3 the quality rule left out for the new operators | **not caught by A-Q or U as registered** (amendment 2); caught by U-Q: margin -0.0023 |
| MU4 the shifted split left out | caught by U (the edge stays) and by A-L on P-F: streak 715 |

**The inventory.** Its row for the new key was made with `npm run capabilities`. That run also added `cli:rcfd-mcp --runner-max-cells`, which was missing in the base and is not of this item; I took that row and its counts out again.

**Not shown.** The re-expansion; a box whose piston is not `xmax`; other strokes than `T = 4`. Edges above `l_max` that are not on a box-edge line are not touched and were not counted. No gate run was made.

### For the lead: roadmap entries

> F-1237 done, ADR 1449: with `[dynamic_mesh.remeshing] long_edge_split = "absorbing"` a long edge on a box-edge line whose midpoint split is refused is split with the point beside it drawn in, or at a point clear of it. On P-F and P-R no such edge outlives a step (885 and 1751 steps before) and the smallest mean ratio is 0.3415 and 0.3385 (0.2041 and 0.1404). The default stays the midpoint split; the flip is Q1 for the maintainer. On held-out box HO3 with `made_edges` the smallest mean ratio is lower with the key (0.244 against 0.354).

### Q1, with the numbers

Whether `long_edge_split = "absorbing"` becomes the default. It changes the result of every remeshing case. Options: (a) opt-in as built; (b) default together with the present `improvement_collapse = "cavity_edges"`; (c) default together with `made_edges`. Recommendation (b): with the default collapse rule the mean ratio was better or equal on all four boxes (P-R 0.140 to 0.339, HO1 0.270 to 0.315, HO2 equal, HO3 0.304 to 0.333), and `made_edges` is then not needed (ADR 1243 Q1). Not taken here.
