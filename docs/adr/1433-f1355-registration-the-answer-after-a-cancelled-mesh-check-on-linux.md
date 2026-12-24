# ADR 1433: F-1355 registration: the answer after a cancelled mesh check on Linux

Status: **REGISTERED 2026-12-23, written before any code of F-1355 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1355-answer-after-cancel-linux.md` ([the brief](briefs/f1355-answer-after-cancel-linux.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1355-aside-linux` on 99f5da61e ("the base"). Scratch folders `E:/projects/cfd/w49i-work/f1355-scratch` and, in WSL, `~/f1355-scratch`.

Size (agent): done; 0; 2; 0; 80000

## What was seen

The first full Linux gate (hosted run 51401412178, 76098cc06, 3 tests at once) failed S1 of ADR 1370 (`serve_cancel_f1281`). Its log says, for cancels at 0.3 of the uncancelled time:

| Connection, request | Stopped after | Next request answered after | Between |
|---|---|---|---|
| stdio `mesh.check` | 218.8 ms | **1081.8 ms** (limit 1000) | 863 ms |
| stdio `run.check` | 190.4 ms | 189.2 ms | 0 |
| tcp `mesh.check` | 141.3 ms | 903.8 ms | 763 ms |
| tcp `run.check` | 17 ms | 18.9 ms | 2 ms |

The next request is `service.info`, a small reply built in memory. On Windows the same step took 0 to 94 ms after `mesh.check` in five runs of S1 under load. The code of the two trees is the same here.

## What may cause it

Between the stop and the next answer the worker writes one line to stderr, takes the next request and builds the reply. All of it allocates memory. At 0.3 of a `mesh.check` of 800 x 800 cells the work is in the mesh build, which holds millions of small vectors in `cancel::Aside`. A cancel hands them to other threads, which free them (ADR 1370 amendment 1). In glibc every freed block goes back to the arena it came from, here the worker's, under that arena's lock. The worker needs the same lock for its next allocation. At 0.3 of a `run.check` the mesh is finished, and there is little to free. This fits the table but is **a guess until D1**.

## Checks

One new ignored test, `crates/rcfd-cli/tests/serve_gap_f1355.rs`, sends `mesh.check` of 800 x 800 cells to `rcfd serve --stdio`, cancels it at 0.3 of its time and sends `service.info` right after, ten times, and prints the stop, the next answer and the time between ("the gap"). A call that answers before its cancel is taken again as in ADR 1384 amendment 5. It runs in the release build in WSL (Ubuntu, glibc 2.35), with no other load of mine, 2 rayon threads. Load of others on the machine is noted.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | the gap in ten cancels on the base, and in ten with the freeing left out (`free_aside` forgets its value; scratch copy only) | none; the cause is **confirmed** when the median gap of the base is at least 100 ms and at least five times the longest gap without the freeing | – | 500 ms against 5 ms | – | code verification |
| L1 | after the fix: ten cancels, as D1 | no answer to the cancelled request, one record, the stop and the next answer each within 1000 ms, ten of ten | ADR 1370 M1 and S1 | 100 ms | 10 | code verification |
| L2 | after the fix: the longest gap | at most 250 ms, a quarter of the limit: the hosted runner with three tests at once needs more time than this machine | the limit of ADR 1370, divided by 4 | 50 ms | 5 | code verification |
| L3 | S1 and S2 of `serve_cancel_f1281` in WSL, unedited | pass | ADR 1370 | pass | exact | code verification |
| W1 | on Windows, unedited: `cancel_f1281`, `serve_cancel_f1281`, `cancel_inside_lag_f1303`, lib tests of `rcfd-core` and `rcfd-mesh`, `baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | fmt, clippy `-D warnings` of the crates touched, `docs_site`, every tracked mutation patch applies, the proposal check, `process_report.py --check` | as stated | rule 7 | met | exact | code verification |

If D1 does not show the gap on the base (median below 100 ms), it is run once more, both arms, beside two processes that keep two cores busy, because the hosted runner had other tests beside it. This second form is **D1b**, with the same rule.

**The fix** is chosen after D1 and written in an amendment before its code, with a fast test for it if one can be made and the mutations. It lies in `cancel::Aside` if D1 confirms the guess. No limit of ADR 1370 moves, and no retake covers a late answer.

**Decision rule.** Done if D1 or D1b names the cause and L1 to L3, W1 and Q1 hold on one commit with the committed mutation caught. If the guess is refuted, the ADR says so and the item stays open, or an amendment registers the next guess. Else partial.

**Not covered.** The hosted runner itself: only a gate run there shows S1 passing on it. Other allocators, macOS. The memory held until the freeing is done.

## Amendment 1 (2026-12-23, after D1, before the code of the fix)

D1 ran once in WSL (nobody else's work in WSL; load average 1.3 to 3.0 of 16). **The cause is confirmed** by the registered rule:

| | Stop, shortest to longest | Gap, median | Gap, longest | Longest next answer |
|---|---|---|---|---|
| base | 428 to 814 ms | 120.5 ms | 216.2 ms | 904.5 ms |
| freeing left out | 2 to 22 ms | 0.3 ms | 3.0 ms | 22.7 ms |

The freeing holds up more than the gap: it also makes the stop itself some 100 times longer, since the worker frees the rest of its lists while it unwinds. Up to five threads free at once then, all in one arena.

- **D2. Free in slices.** An `Aside` of a list frees 4096 of its items, then sleeps 1 ms, and so on. All freeing threads of the process share one lock for the length of a slice, so at most one of them is in the allocator, and in each pause none need be. The items are taken from the list one by one (`IntoIterator`), so no new crate and no unsafe code. The lists of the mesh build use it. An `Aside` made by `Aside::new` frees its value as it does now.
  A mesh of 640 000 cells has about 3 million items in these lists, so the pauses add about 0.7 s to the time until all memory is back. That also holds for an uncancelled check in a server, which leaves the same lists at the end of the build (ADR 1384 D3).
- **More checks.**

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L2b | the median gap of L1. L2 alone is weak: the base itself met it here | at most 24 ms, a fifth of the base's 120.5 ms | the rule of D1, turned round | 3 ms | 8 | code verification |
| U1 | fast test, `crates/rcfd-core/tests/aside_f1355.rs`: two lists of 12 288 items left at the same time under a token | every item freed on another thread; the two lists never mix within a slice of 4096; at least 1 ms between two slices of a list; without a token freed here | D2 | met | exact | code verification |
| R1 | peak working set and time of an uncancelled `mesh.check` through `rcfd serve` on Windows, base and fix, three pairs | recorded, no limit | – | – | – | code verification |

- **Mutations**, each must fail U1: V1, the whole list is freed at once as before (committed as `aside_f1355.mutation.patch`); V2, no common lock; V3, no pause.

## Amendment 2 (2026-12-23, after L1 to L3, W1 and U1, before R1 and R2)

L1 to L3, W1 and U1 ran once on b69cd6260 and met their limits. In L1 the uncancelled `mesh.check` took 13.2 s; in D1 it took 8.7 s on the base and 7.8 s without the freeing. These are three single times on a shared machine, but the fix also runs in an uncancelled check, so it may cost time on Linux, which R1 does not see.

- **R2.** In WSL, base and fix in turn, three pairs, the order changed from pair to pair: the time of one uncancelled `mesh.check` and one `run.check` of 800 x 800 cells and the peak resident memory of the server. The fix is accepted when the median time of each check is at most 1.10 times that of the base: the spread of such times on this machine is of that size (ADR 1384 A9: 5 % to 10 % within one arm). Above it the fix is changed before the item is closed.

## Addendum 1: results (2026-12-23)

Library code b69cd6260; the commits after it hold the mutation patch and this record. Release builds, 2 rayon threads. WSL: Ubuntu, glibc 2.35, with nothing else of mine running.

| Check | Limit | Measured | Met |
|---|---|---|---|
| D1 cause | median gap of the base at least 100 ms and at least 5 times the longest without the freeing | 120.5 ms against 3.0 ms | confirmed |
| L1 ten cancels | stop and next answer within 1000 ms each | 10 of 10; longest stop 81.5 ms, longest next answer 102.4 ms (base: 813.7 and 904.5 ms) | yes |
| L2 longest gap | 250 ms | 23.8 ms (base 216.2 ms) | yes |
| L2b median gap | 24 ms | 1.4 ms | yes |
| L3 S1 and S2 in WSL | pass | pass; next answers after `mesh.check` 7.4 ms (stdio) and 125.8 ms (tcp), after `run.check` 201.8 and 29.9 ms | yes |
| U1 | slices do not mix, pause at least 1 ms, freed aside only under a token | met, shortest pause 4.99 ms | yes |
| W1 Windows, unedited tests | pass | `cancel_f1281` 9 of 9, `serve_cancel_f1281` 2 of 2, `cancel_inside_lag_f1303`, `baseline_hashes`, lib tests of `rcfd-core` (57) and `rcfd-mesh` (82) | yes |
| R1 Windows, uncancelled `mesh.check`, three pairs | recorded | base 8.32, 8.48, 8.31 s; fix 8.46, 8.53, 8.39 s; peak 1.46 GB in all; replies equal | – |
| R2 WSL, uncancelled, medians of three pairs | 1.10 of the base | `mesh.check` 7.89 s against 9.49 s (0.83); `run.check` 16.45 s against 15.52 s (1.06) | yes |

**Memory.** In WSL the peak of the server rose from 1.89 GB to 2.08 GB (median, 10 %), because an uncancelled check goes on while its lists wait to be freed. On Windows it did not rise.

**Mutations.** V1 (committed), V2 and V3 are each caught by U1. L2 alone would not have told the base from the fix on this machine; L2b does.

**Q1.** Clippy (`-D warnings`, all targets) of `rcfd-core`, `rcfd-mesh` and `rcfd-cli` and fmt are clean, `docs_site` passes, every tracked mutation patch applies. `roadmap_proposals.py check` answers `unknown-item`, because F-1355 is not in the roadmap of this base. `process_report.py --check` names only `docs/adr/index.md` as not current, which is the lead's.

**Deviations.** Amendments 1 and 2. The first run of `cancel_f1281` on Windows failed at its set-up, because `rcfd-runner` was not built; it ran again after that build. D1b was not needed.

**Not shown.** S1 on the hosted runner. The gap there was 763 to 863 ms, four to seven times the one measured here, with three tests at once. The next Linux gate run on this code tells. Another allocator than those of Windows and glibc was not tried.

**Decision by the rule: done.** The cause is named, L1 to L3, L2b, W1, U1, R2 and Q1 hold, and all mutations are caught.

**Size, actual:** done; 0; 5 heavy runs, where 2 were registered (D1, L1 with L3, R1, R2, the Windows tests); 0; bytes read not counted.

## Open questions for the maintainer

None from this ADR.

## For the lead: roadmap entries

> F-1355: done.

> Note: ADR 1433, 2026-12-23, done: on Linux the next answer after a cancelled mesh.check no longer waits for the freeing of the mesh build's lists. The other threads that free them held up the allocator (glibc): with the freeing left out the wait fell from a median of 120 ms to 0.3 ms. The lists are now freed 4096 items at a time with a pause of 1 ms, one thread at a time. In ten cancels at 640 000 cells in WSL the median wait is 1.4 ms (longest 24 ms), and the stop itself took at most 82 ms instead of 814 ms. An uncancelled check takes the same time within 10 % (three pairs each on Windows and Linux) and holds up to 10 % more memory at its peak on Linux. The hosted Linux gate, where S1 of ADR 1370 failed with 1082 ms, has not run on it yet.
