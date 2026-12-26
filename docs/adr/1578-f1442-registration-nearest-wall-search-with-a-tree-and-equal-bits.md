# ADR 1578: F-1442 registration: the nearest-wall search with a tree, bit for bit the distance of today

Status: **REGISTERED 2026-12-26, written before any code of F-1442 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1442-wall-distance-search.md` ([the brief](briefs/f1442-wall-distance-search.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `wall-distance-search` from origin/main at bd3a90985.

Size (agent): done; 0; 0; 0; 200000

## The acceptance

The item has no text on the roadmap yet; this is the lead's goal of 2026-12-26:

> The nearest-wall search of a moving mesh no longer compares every cell with every wall triangle, gives the same bits as today in every case, and is measured to be faster on a sliding SST case, in a draft pull request with green hosted checks.

## What is there

`distance_to` in `crates/rcfd-turb/src/wall.rs` goes over all wall triangles for every cell, in the order of the wall faces. It skips a triangle whose box is no nearer than the best distance so far (`d2 >= best * best`), and else takes `best.min(point_triangle_distance(..))`. A sliding SST step calls it anew with the walls and their periodic images ([ADR 1273](1273-f1046-registration-sst-on-the-sliding-mesh.md), D3). The timing trials of F-1049 suggest that this is most of a step: the time hardly changed with the number of pressure solves and grew as cells times wall faces. That is an inference; S0 measures it.

## Why a plain tree does not give the same bits

The skip rule compares rounded numbers. Of two triangles that share an edge, the one met first can cause the other to be skipped although its rounded distance is one unit in the last place smaller. The result thus depends on the order. A tree that visits the nearest first changes such ties.

## Design

**D1. The tree only chooses; the old loop decides.** For a cell centre p:

1. Find an upper bound U: the smallest `point_triangle_distance` met on a descent through a tree of boxes.
2. Collect every triangle whose box is nearer than `B = U (1 + 1e-3) + 1e-12 L`, L the largest coordinate in size.
3. Run today's loop, with the same skip rule, the same function and infinity as the start, over the collected triangles **in their old order**.

**D2. Why that gives the bits of the full loop.** Let every triangle outside the collection have a computed distance above `U (1 + 1e-4) + 1e-13 L` (D3). Then in the full loop such a triangle can only set `best` to a value above that. The skip decision for a triangle with a box nearer than that value is therefore the same in both loops from the moment it matters: it depends only on earlier triangles that lie in the collection. Collected triangles with a box between the two values may be evaluated in one loop and skipped in the other; their distance lies above U too, so they are never the result. The result is at most U, up to the same margin, since the triangle that gave U is in the collection. Hence the last value of `best` is the same double.

**D3. Triangles whose computed distance cannot be trusted.** `point_triangle_distance` returns a point of the triangle up to rounding, except in its last branch, where a sliver can give weights outside 0 to 1. There the products of size `D^2 h^2` carry an error eps times themselves, against twice the area squared, `(h^2 s)^2`, with h the longest edge, `s = 2 area / h^2` and D the distance: an error of about `eps D^2 / (h s^2)`. It stays below `1e-4 D` when `h s^2 >= 1e-10 L`, with a factor of 50 in hand. **A triangle that does not satisfy this (slivers, points, lines, not-a-number) is no part of the tree and is in every collection.** U is taken from the tree's triangles only. A set with a coordinate that is not finite, or with fewer than 64 triangles, takes the old loop over all of it.

**D4. The tree.** Boxes of the triangles, split at the median of the box centres along the longest side, at most 8 in a leaf; the split breaks ties by index, so the tree is the same on every machine. The box of a node is the smallest and largest of the boxes in it, without a margin: the box distance of a node is computed as that of a triangle, and since subtraction, squaring and adding round monotonically it is never above that of a triangle inside. The descent takes the nearer child first, and starts from the distance to the triangle that gave U for the cell before, which only shortens it.

Bounding boxes in a tree and the skip by box distance are common knowledge; no source was used and none is cited.

**D5. Where.** A new module `crates/rcfd-turb/src/wall/search.rs`, public as `wall::search`, so that a test can give it any set of triangles. `distance_to` calls it, so every wall distance goes through it, at rest and moving. No key, no threads, no other change.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S0 | first measure | share of the wall distance in a sliding SST step, a clock around the call, on the disc of F-1049 (10 899 cells) and on the annulus of ADR 1273 | at least 1/3 on the disc, else stop | the brief | 0.7 | 2 | unchanged default output |
| E1 | same bits | 200 random sets of 64 to 2 000 triangles, 200 points each: soups, fans on a grid, coordinates of 1 and of 1e3 with an offset | equal bits against a copy of the old loop in the test | [tolerance table](../process/tolerances.md), row "Bit-identity of default output" | equal | exact | unchanged default output |
| E2 | same bits | the same with coincident triangles, slivers down to a height of 1e-14, lines, points, points on vertices, edges and faces and one unit in the last place beside them, points with equal distance to many triangles, a not-a-number and an infinite coordinate, 0 to 65 triangles | equal bits | as E1 | equal | exact | unchanged default output |
| E3 | on a real case | SST with `[mesh.sliding]`, annulus and sector with periodic images: after each of 12 steps, past a re-imaging on the sector, `wall_distance_periodic` and the model's field against the copy | equal bits | as E1 | equal | exact | unchanged default output |
| E4 | in every case | the runs of T1, old and new binary: the monitors | equal bytes | as E1 | equal | exact | unchanged default output |
| N1 | no longer every triangle | box and distance tests for each cell (nodes and triangles) over the number of triangles, disc-like wall of 20 000 triangles | at most 0.05 | a tenth of the ratio 0.5 of the tolerance table's row "Run time or memory" | 0.01 | 5 | code verification |
| N2 | control of E2 | the plain nearest-first tree without D1's ordered loop differs from the old loop on E2 | at least one bit | the section above | some | exact | code verification |
| T1 | faster | time of the same sliding SST run (the disc of S0, 100 steps), old and new binary in one job, taken in turn, 4 repeats each: median new over median old, and every new time below every old | at most 0.5 | tolerance table, row "Run time or memory, as a budget" | 0.35 | 1.4 | unchanged default output |
| B1 | defaults | `baseline_hashes` and the existing tests of SST, sliding and moving meshes | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

E1, E2, E3 and N1 run on Windows and Linux.

**Mutations.** V-a (committed): the bound of the collection is `0.9 U` in place of B; E1 must fail. V-b: the slivers go into the tree and not into every collection; E2 should fail; if it does not, the addendum says so. V-c: the collection is not sorted; E1 or E2 must fail.

**Tests:** `crates/rcfd-api/tests/wall_search_f1442.rs`.

## Decision rule

**Done** if S0, E1 to E4, N1, T1, B1 and Q1 hold and V-a and V-c are caught. If S0 misses, the work stops and the lead is told. **Partial** otherwise. N2 and V-b are reported.

## Not covered

Threads; the rest of a sliding step; reuse of the tree or of the distance between steps; solid models and other searches for a nearest wall.

## Addendum 1 (2026-12-26): the share of a step, before any other run

Hosted run 51902308934 (Linux), main at bd3a90985 with a clock around the call in `move_to`. Steps 2 to 41 of 41:

| Case | Cells | A step | Wall distance in it | Share |
|---|---|---|---|---|
| disc of F-1049, level L2 | 10 899 | 0.543 s | 0.252 s | 0.465 |
| annulus of ADR 1273's kind, 240 and 200 cells round | 10 560 | 0.200 s | 0.061 s | 0.307 |

**S0 is met on the disc (0.465, limit 1/3), and the work goes on.** On the annulus, which the limit does not cover, the share is under a third. The estimate of 0.7 was wrong, and so was the inference above that the wall distance is most of a step; it is a little under half.

**T1 cannot be met.** With a wall distance that takes no time the disc's ratio would still be 1 - 0.465 = 0.535, above the registered 0.5, which was derived from the wrong estimate. The limit stays, since a run has been read; T1 will be recorded as a miss, and by the decision rule the outcome is then partial. The second half of T1, every new time below every old, is what the lead's goal asks ("measured to be faster"); it is reported apart. The annulus is timed as well, in the same way, without a limit.

## Addendum 2 (2026-12-26): results

Hosted runs 51902910746 (timing on Linux, then tests and planted faults on Linux and Windows) and 51910918493 (`baseline_hashes` on main and on the branch, Linux). Code at e9399bc82.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S0 | at least 1/3 of a step on the disc | 0.465; the annulus, outside the limit, 0.307 | yes |
| E1 | equal bits | 0 of 40 000 points differ, Linux and Windows | yes |
| E2 | equal bits | 0 points differ over ten rounds of all sets, Linux and Windows | yes |
| E3 | equal bits | 0 of 24 fields differ on the annulus and 0 of 24 on the sector, Linux and Windows | yes |
| E4 | equal bytes | monitors, report and solution file equal, disc and annulus, 100 steps | yes |
| N1 | at most 0.05 of all triangles | 0.021 (420 boxes and triangles of 20 000 for each point) | yes |
| N2 | at least one point differs | **0** | **no** |
| T1 | new over old at most 0.5 | **0.548** (medians 24.29 s and 44.35 s); every new time is below every old | **no** |
| B1 | pass, unedited | Windows: all pass. Linux: all but two, see below | yes on Windows |

**Times** in seconds, 100 steps, four threads, taken in turn in one job:

| Case | Old | New | Ratio of the medians |
|---|---|---|---|
| disc, 10 899 cells | 43.92, 44.38, 44.40, 44.32 | 24.45, 24.28, 24.30, 24.26 | 0.548 |
| annulus, 10 560 cells | 15.88, 15.78, 15.92, 15.76 | 11.38, 11.28, 11.12, 11.37 | 0.715 |

The run is thus 1.83 times as fast on the disc and 1.40 times on the annulus. By addendum 1 the disc could reach 0.535 at best, so little of the wall distance's time is left. The rest of the step now decides.

**N2 and the order.** The plain nearest-first search gave the bits of the full loop at every point of E2. V-c, the collection left unsorted, was caught by no check. So these tests do not show that the order matters, and the section "Why a plain tree does not give the same bits" states a possibility that was not observed. The ordered loop stays: it costs a sort of a few numbers, and with it the equality rests on the argument of D2 and not on the absence of a counterexample. N2 is kept as an ignored test, `n2_nearest_first_differs_known_miss`, with its limit; the test of E2 no longer contains it. This edit was made after the runs above.

**Planted faults**, the same on Linux and Windows. V-a (committed): caught by E1 (18 940 points), E2 and E3 (all 48 fields). V-b, slivers in the tree: not caught, as the registration allowed for; the separate handling of slivers rests on D3 alone. V-c: **not caught**, against the registration.

**Two failures on Linux, neither of this change.** `b1_cases_without_the_named_sector_keep_their_bits` of F-1092 compares with a value recorded on Windows and is in the list of ADR 1418. `cavity_paths_match_registered_hashes` gives e1ef8e4f74bc80f8 for the laminar `cavity-coupled` case in place of the recorded Linux value fa937c4ec7bcb078; main at bd3a90985 without this change gives the same value on the same machine, twice. It is not in that list. On Windows it passes.

**Not run:** Q1 is the pull request's; the edited test file runs there first. No other machine or thread count was timed.

Size, actual: partial; 0; 0; 0; about 200000. Hosted time before the pull request: 1.4 job hours of 4.

**Decision by the registered rule: partial.** T1 is missed and V-c is not caught. The lead's goal is met as far as it can be measured: few triangles are looked at, the bits are equal in every check, and the sliding SST case is faster.

## For the lead: roadmap entries

F-1442 is not on the roadmap, and form 1 of ADR 0755 has no place for a new item with a status of its own: a proposal for it fails with `unknown-item`, and a follow-up is always `todo`. The whole entry, in the form of `docs/roadmap.json`:

```json
{
  "id": "F-1442",
  "title": "The nearest-wall search of a moving mesh with a tree, bit for bit",
  "phase": 9,
  "deps": ["F-1046"],
  "status": "partial",
  "acceptance": "Every limit not stated here is registered in the ADR before the run. The nearest-wall search of a moving mesh no longer compares every cell with every wall triangle, gives the same bits as today in every case, and is measured to be faster on a sliding SST case, in a draft pull request with green hosted checks.",
  "note": "ADR 1578, 2026-12-26, partial: a tree picks the few wall triangles that can be the nearest and the old loop runs over those in their order; equal bits on random, degenerate and sliding sets on Windows and Linux. A sliding SST disc of 10 899 cells runs 1.83 times as fast (ratio 0.548, registered limit 0.5 missed), an annulus 1.40 times; the wall distance was 46 % and 31 % of a step.",
  "gap": "The registered time ratio of 0.5 is missed (0.548; 0.535 was the least possible, since the wall distance was 46 % of a step). No test shows that the order of the candidates or the separate handling of slivers is needed: the planted faults that remove them change no bit."
}
```
