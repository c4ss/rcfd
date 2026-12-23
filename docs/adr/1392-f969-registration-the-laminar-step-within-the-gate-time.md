# ADR 1392: F-969 registration: the laminar step at Re_D 800 within the gate time, by AMG and a start from the coarser mesh

Status: **REGISTERED 2026-12-23, written before any code of this ADR and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, for the brief
[f969-gate-time](briefs/f969-gate-time.md), by [the rules](../process/agent-rules.md), version 7. Rule 13 applies: this follows the misses of rows T and G of
[ADR 1379](1379-f969-registration-the-laminar-step-at-re-800-with-the-inlet-of-each-source.md) under F-969. Branch `f969-gate-time`,
base 3dbcbd3671e919e08a295efc11f54697af7693c5 (B). Scratch folder `E:/projects/cfd/w49i-work/f969-scratch` (S).

Size (agent): done; 0; 0; 0; 120000

## What is open

Of the acceptance of F-969 only "in tests the gate runs" is not met. ADR 1379's run K3 meets S1 to S3, but took 2607 s (Linux) and 3170 s (Windows), alone on the machine, against 1800 s.
Its values, steady to 1e-7: x_r/h 11.239254, 11.672040, 11.796514 on N = 16, 32, 64 cells per step height.

## Design

One new test file `crates/rcfd-api/tests/bfs_step_re800_gate_f969.rs`, using `validation_common`, and its mutation patch. The file of ADR 1379 is not touched, no library file changes, and there is no row in `scripts/gate_limits.tsv`.

**The run (R).** The set-up V of ADR 1379: inlet channel 2 h, outlet 40 h, dx = 4 dy, van Leer, SIMPLEC with its defaults, steady at `max(res_u, res_p) < 1e-7`, at most 8000 iterations a mesh. Two things differ, and neither appears in the converged equations:

1. `SimpleSolver::amg_pressure = true` (ADR 0943, O1): the pressure equation is preconditioned by the aggregation AMG instead of DIC, to the same linear tolerance.
2. N = 16 starts from rest, as before; N = 32 starts from the solution of N = 16, and N = 64 from that of N = 32. A fine cell centre lies a quarter of a coarse cell from the centre of the coarse cell around it, so u and p are carried over with the bilinear weights
   9/16, 3/16, 3/16, 1/16; where a neighbour is missing at a boundary the value of the surrounding cell takes its place. The flux follows from u, as at every start.

**The usual load of a shard.** The gate runs three test processes at a time in every shard (`RUST_TEST_THREADS: "3"` in `.github/workflows/gate.yml`), each of which may use all processors, the longest test first. T is therefore timed by the gate's own runner:
`python scripts/gate_test.py --jobs 3 --timeout-min 3600 --only-file F --order O`, where F names the new binary and seven binaries that hold long tests of the full gate: `rcfd-fv/immersed_piso_stop_f355`, `rcfd-api/wall_motion`, `rcfd-fv/vof_waves`,
`rcfd-api/pressure_interp_f246`, `rcfd-api/validation_blasius_plate`, `rcfd-api/fan_sector`, `rcfd-api/validation_cavity_ghia`. O holds the seconds of these tests in the green gate 51231422858 (Windows, 7122 s in all) and 1800 s for the new test, so that it starts first
and two others run beside it for about 3500 s. Nothing is built meanwhile. A failure of a companion is reported and does not count here.

## Checks (rule 14)

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | R: x_r/h at N = 64 | 11.48 to 12.20 | the acceptance; ADR 1379 S1 | 11.797 | 0.32 inside | solution verification |
| S2 | R: observed order; GCI | p >= 0.9; GCI <= 3 % | ADR 0060 S2; ADR 1379 S2 | 1.80; 0.53 % | 2; 5.7 | solution verification |
| S3 | R: steady on every mesh | 3 of 3 within 8000 iterations | ADR 0060 S3; ADR 1379 S3 | 3 of 3 | 1 | solution verification |
| E1 | R: x_r/h on each mesh against K3's value above | absolute difference <= 5e-4 h, 3 of 3 | below | 2e-4 | 2 | code verification |
| E2 | N = 16 at a tight end: DIC from rest against AMG from the solution of N = 8, both until `max(res_u, res_p) < 1e-12` or 20000 iterations; largest relative maximum difference over ux, uy and p - mean(p) | <= 1e-8 | [tolerances](../process/tolerances.md), "Same discrete problem by two routes"; ADR 0943 A1, the same measure | 5e-10 | 20 | code verification |
| T | seconds of the test of R as `gate_test.py` reports them, on Windows and on Linux | <= 1800 s, each | ADR 1379 T, unchanged | 1300 s alone, more under load | about 1 | unchanged default output |
| W | the load was there: share of T's time in which at least two other tests ran, from the runner's log | >= 95 %, each system | the lead's words: at a shard's usual load | 100 % | exact | code verification |
| G | the test of R is in `--list` and not in `--list --ignored` | as stated | the acceptance | holds | exact | code verification |
| F2 | fast gate test: N = 16 from N = 8 by R's path: x_r/h against 11.239254 | steady; <= 5e-4 h | as E1 | 2e-4 | 2 | code verification |
| D1 | `git diff --stat B..HEAD` | the new test and its patch, ADRs 1022, 1026 and 1392, brief, proposal; nothing under `crates/*/src`, no existing test, no golden, no `gate_limits.tsv` | rule 3 | as stated | exact | unchanged default output |

**The limit of E1.** Two runs that both stop at 1e-7 are not the same to the last digit. ADR 1379 printed x_r for each decade of K3's residual at N = 64: 11.773521, 11.794388, 11.796514. Each decade changes it by a tenth of the one before, so K3 stopped about 2.4e-4 h short of its limit.
A second run may stop as far away on the other side: 4.8e-4 h, rounded to 5e-4 (4e-5 relative, a hundredth of the mesh error of 0.050 h). E2 closes the gap that this leaves, at a tight end on one mesh. If a route of E2 has not reached 1e-12 at 20000 iterations, the fields there are compared, as in ADR 0943, and that is said.

**One run per system.** T is met only if both systems are within 1800 s. The gate runs on Windows by default and on Linux by choice (`os` of `gate.yml`), and a test over half the limit on either is a risk of a time-out there. If one passes and the other misses, T is missed, the test becomes an ignored record and the item stays partial, with both times named.
The same holds for S1 to S3 and E1: each on both systems. If W is missed on a system, its time proves nothing for the gate and T counts as missed there.

**Mutations (rule 16)**, both caught by F2 after an unmutated control in the same job: MU1 (committed as `bfs_step_re800_gate_f969.mutation.patch`), the van Leer limiter returns 0; MU2, the laminar momentum diffusion times 1.25.
**Negative control** of E1: its comparison refuses ADR 1379's value for the 20 h channel at N = 64, 11.779267, in the fast test.

**The registered run** is one hosted run of a temporary workflow on the branch `gate/f969-gate-time`: one job per system with R under load; one Linux job with E2, F2, the mutations, clippy of `rcfd-api --all-targets` and `docs_site`. A job that the service ends for a reason of its own may be started again; a job that printed a result is not.
Before the push: `cargo clippy` of the new test here, 2 jobs, and `python scripts/fmt_check.py` over all crates. Workflow and gate branch are removed at the end.

## Decision rule

Done if every row holds with no amendment: then every clause of F-969 is met, with ADR 1379's M, L and O rows. Otherwise partial; the missed number is recorded, the limit stays, and the test of R becomes an ignored record.

## Not covered

Other machines than the hosted ones; the time in a real full gate, which the first gate after the merge shows; faster settings, which are not searched for if T is missed.

## Open questions

None.

## Addendum 1, 2026-12-23: results

One hosted run, [51266211709](https://github.com/c4ss/rcfd/actions/runs/51266211709), started once; its test file is the one committed here. No amendment.

| Id | Limit | Windows | Linux | Result |
|---|---|---|---|---|
| S1 | 11.48 to 12.20 | 11.796506 | 11.796506 | met |
| S2 | p >= 0.9; GCI <= 3 % | 1.799; 0.532 % | 1.799; 0.532 % | met |
| S3 | 3 of 3 within 8000 | 695, 1331, 2215 iterations | the same | met |
| E1 | <= 5e-4 h | -3.7e-7, +5.21e-5, -8.3e-6 | the same | met |
| E2 | <= 1e-8 | not run there, as registered | ux 1.41e-10, uy 6.68e-10, p 2.21e-10 | met |
| T | <= 1800 s | 959 s | 966 s | met |
| W | >= 95 % | 100 % | 100 % | met |
| G | listed, not ignored | holds | holds | met |
| F2 | steady; <= 5e-4 h | 11.239254 | 11.239254 | met |
| D1 | the files named | | | met |

Seconds per mesh (N = 16, 32, 64): Windows 13, 106, 838; Linux 15, 122, 828.
Neither route of E2 reached 1e-12: both ran to 20000 iterations and stayed at residuals of 4.05e-10 (DIC from rest) and 3.87e-10 (AMG from N = 8). The fields there are compared, as registered.

Mutations: F2 catches MU1 (x_r/h 9.346565) and MU2 (10.205828), after a passing control in the same job. The negative control of E1 is refused. Clippy of `rcfd-api --all-targets` and `docs_site` pass; no companion failed.

**Deviation.** The registration names `rcfd-api/pressure_interp_f246` as a long companion. The long tests (`f285`) are in the binary of that name in `rcfd-fv`; the one in `rcfd-api` takes about a second. The companions therefore held about 5632 s of recorded time, not 7122 s, and kept two slots busy for about 2816 s, not 3500 s.
That still covers T's limit and T's time, and W, which is measured from the log, is 100 %. The list was not changed after the registration.

**Not run.** A real full gate, where other tests may stand beside this one: the first gate after the merge shows it. The test adds about 16 minutes of one slot to the full gate.

**Decision by the rule:** every row holds with no amendment, so done.

Actual size: done; 0 further registrations; 0 heavy runs here (3 hosted jobs); 0 questions for the maintainer; the bytes read were not measured.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1392, 2026-12-23, done: the laminar step at Re_D 800 now runs in the gate. SIMPLEC with the existing opt-in AMG pressure solve, each mesh started from the coarser solution, takes 959 s (Windows) and 966 s (Linux) beside two other long tests, against 1800 s; ADR 1379's run took 3170 s and 2607 s alone. x_r/h is 11.797 at 64 cells per step height, inside 11.48 to 12.20, order 1.80, GCI 0.53 %, steady to 1e-7 on all three meshes, the same on both systems. The answer did not move: within 5.3e-5 h of ADR 1379 on each mesh, and 6.7e-10 between the two routes at a tight end on the coarse mesh. With ADR 1379's agreement with each published source, every clause of the acceptance is met. No library source changed and there is no row in gate_limits.tsv.
