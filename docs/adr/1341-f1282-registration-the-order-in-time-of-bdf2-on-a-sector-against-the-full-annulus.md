# ADR 1341: F-1282 registration: the order in time of BDF2 on a sector against the full annulus

Status: **REGISTERED 2026-12-22, written before any code of F-1282 and before any run of its checks.** Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1282-sector-order-against-annulus.md)
(`docs/adr/briefs/f1282-sector-order-against-annulus.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1279-partner-key-combinations` at f3277753a, scratch folder `E:/projects/cfd/w49i-work/f1279-scratch`.

Size (agent): done; 0; 0; 0; 60000

## Why

[ADR 1332](1332-f1279-registration-the-periodic-partner-key-with-bdf2-a-dynamic-mesh-and-the-implicit-coupling.md) O2 judged the order in time with the implicit partner against the run with the lagged one and missed for omega by 0.025. The lagged run has the higher order and the larger
differences, so it is a poor yardstick. The sector stands for the full annulus, which has no seam; that is the run to compare with.

## What was read

ADR 1332 with its addenda, ADR 0664, `sector_bdf2_partner_f1279.rs`.

**What is not blind.** I know these orders already, from the runs of ADR 1332:

| Run (SST) | velocity | k | omega |
| --- | --- | --- | --- |
| sector, implicit partner | 1.950 | 1.824 | **2.034** |
| sector, lagged partner | 1.974 | 1.810 | 2.159 |
| full annulus (diagnostic) | not printed | not printed | **2.042** |

Laminar velocity: 1.934 implicit, 1.961 lagged, annulus not run. So the omega row of N1 is a repetition whose outcome (0.008) I know; the velocity and k of the annulus, the laminar annulus and the places are new. The limit was proposed in ADR 1332 after omega was known; its number is that of O2 and of the
tolerance table, and was not fitted.

## Design

No library code. One test file, `crates/rcfd-turb/tests/sector_order_annulus_f1282.rs`, with the runs of set-up O of ADR 1332: 120 degrees against the full annulus, `nu = 0.01`, `Omega = 2`, 3 outer iterations, the case file's settings, steps 4q, 2q and q to `T = 128 q/Omega`, `p = log2(rms(u4 - u2)/rms(u2 - u1))`.

**Places.** All runs end at one angle, so every sector cell has its three images on the annulus. For a pair of steps let `d` be the difference of the two runs in a cell (`u4 - u2` or `u2 - u1`), and the *excess* of a sector run the magnitude of its `d` less that of the annulus's `d`, as vectors for the velocity. The *layer* of a
sector cell is the number of internal faces between it and the nearest cell that owns a face of a periodic patch (true seam or wrap pair); layer 0 owns one. Printed for the lagged and the implicit run, each quantity and each pair of steps: the rms of the excess over the rms of the annulus's `d`; the share of its sum of squares in the
layers 0 and 1, beside the share of cells there; the largest excess with its radius, block and layer.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| N0 set-up: every sector cell matches three annulus cells, one to one; the start is the same | `<= 1e-9` in place, `<= 1e-12` in value | ADR 0661 G0; ADR 1332 | 1e-15 | 1e3 | code verification |
| N1 the order with the implicit partner against the annulus: velocity laminar; velocity, k and omega with SST | difference `<= 0.1` each | acceptance; tolerance table row 4 | 0.01 (omega 0.008, known) | 10 | solution verification |
| N2 control: N1's measure for the velocity with Euler on the sector against BDF2 on the annulus, laminar and SST | `> 0.1` | negative control of N1 | 0.95 | 9 | solution verification (negative control of N1) |
| N3 the places of the lagged run's excess, for each quantity and both pairs of steps | recorded, no limit | acceptance | at the seams | none | solution verification |
| N4 rms of the excess, lagged over implicit, each quantity and both pairs of steps | above 1 | ADR 1286 O3 (the better scheme has the smaller error) | 5 | 5 | solution verification |
| Q rustfmt, clippy of rcfd-turb; `process_report.py --check` | clean; the last may name `docs/adr/index.md` only | rules 7, 9 | clean | exact | code verification |

### Mutations

- MU1 the rotational faces keep the old level's partner in a BDF2 step (the state before ADR 1332's fix): N1, by omega, whose order was 1.760 then. Committed as `sector_order_annulus_f1282.mutation.patch`.
- MU2 a BDF2 step leaves the implicit momentum partner out: N4.

## Decision rule

**done** when N0, N1, N2, N4 and Q are met in the one registered run, N3 is recorded and both mutations are caught. A miss of N1 or N4 keeps the item partial and is diagnosed. F-1279's known miss O2 stays as it is, whatever comes out here.

## Not covered

One mesh, one Reynolds number, three outer iterations; the order with one outer iteration; steps larger than 4q; the lagged default is not changed (ADR 1332 addendum 2).

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Release profile, Windows, a shared machine. The registered run was made once, on 2d18e29ab (48 s).

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| N0 | `1e-9`, one to one; `1e-12` | asserted in the test, no number printed | yes |
| N1 laminar velocity, sector against annulus | `0.1` | 1.934 against 1.944 | yes |
| N1 SST velocity; k; omega | `0.1` each | 1.950 against 1.960; 1.824 against 1.825; 2.034 against 2.042 | yes |
| N2 laminar; SST | `> 0.1` | 0.989 against 1.944; 0.990 against 1.960 | yes |
| N4 laminar velocity, 4q - 2q; 2q - q | above 1 | 6.89; 2.32 | yes |
| N4 SST velocity; k; omega, 4q - 2q | above 1 each | 6.85; 9.64; 37.5 | yes |
| N4 SST velocity; k; omega, 2q - q | above 1 each | 2.24; 2.77; 8.52 | yes |
| Q | clean | rustfmt and clippy of rcfd-turb clean | yes |

**N3, where the lagged run differs (recorded).** The excess is the rms over the rms of the annulus's difference, the share is that of its squares in the layers 0 and 1, which hold 18 % of the cells.

| Quantity, steps | Excess lagged | Excess implicit | Share lagged | Largest lagged excess at |
| --- | --- | --- | --- | --- |
| velocity laminar, 4q - 2q | 0.243 | 0.035 | 57 % | rotor, r 1.406, layer 1 |
| velocity laminar, 2q - q | 0.216 | 0.093 | 70 % | rotor, r 1.406, layer 0 |
| velocity SST, 4q - 2q | 0.241 | 0.035 | 56 % | rotor, r 1.344, layer 0 |
| velocity SST, 2q - q | 0.211 | 0.094 | 72 % | rotor, r 1.406, layer 0 |
| k, 4q - 2q | 0.041 | 0.0042 | 31 % | rotor, r 1.281, layer 3 |
| k, 2q - q | 0.021 | 0.0076 | 42 % | rotor, r 1.281, layer 3 |
| omega, 4q - 2q | 0.340 | 0.0091 | 19 % | rotor, r 1.031 (wall cell), layer 6 |
| omega, 2q - q | 0.203 | 0.024 | 26 % | rotor, r 1.031 (wall cell), layer 5 |

- The velocity error of the lagged partner sits at the seams, on the rotor's side of the interface.
- That of omega does not: its largest value is in the wall cells of the rotor, 5 and 6 cells from the seam, and its share in the seam layers is about their share of the cells. Omega is largest at the wall, so its rms is an rms of the wall cells.
- The excess of omega falls from 0.340 to 0.203 of the annulus's difference when the steps are halved. This part falls faster than second order, and it is what gave the lagged run its higher order in ADR 1332 O2.
- The implicit run's velocity excess has a larger share as the steps get smaller (0.035, then 0.093), largest in the stator cells at the interface seam. I did not look for its cause; the coupled faces without the non-orthogonal correction (ADR 0667) are a candidate.

**Mutations**, two of two caught: MU1 (committed) N1 omega 1.760 against 2.042, and N4; MU2 N4 (0.98 laminar, 0.83 omega) and also N1 omega (2.200 against 2.042).

**Deviation.** The registration's words for the excess can be read in two ways for k and omega. The code takes the magnitude of the difference of the two `d` for every quantity, and the mean square over the three images.

Size, actual: done; 0; 0; 0; about 60000.

**Decision by the rule: done.** F-1279's known miss O2 stays as it is.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1341, 2026-12-22, done: with BDF2 and the implicit periodic partner the observed orders in time on a sliding sector of 120 degrees are those of the full annulus: velocity 1.950 against 1.960, k 1.824 against 1.825, omega 2.034 against 2.042 with k-omega SST, laminar velocity 1.934 against 1.944 (limit 0.1). With the lagged partner the differences exceed the annulus's by 2 to 37 times as much as with the implicit one; the velocity's excess sits at the seams on the rotor side of the interface, omega's in the rotor's wall cells 5 to 6 cells from the seam.
