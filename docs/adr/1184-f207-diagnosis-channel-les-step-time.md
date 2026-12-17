# ADR 1184: F-207 diagnosis: where the time of a channel LES step goes (part P4)

Status: **REGISTERED 2026-12-17, written before any code of F-207's part P4 and before any run of its measurements.** What
was done before this text: reading (below). No instrumented copy is made, nothing is built and nothing is run before this
file is committed alone. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the F-207 controller. It answers the brief
`docs/adr/briefs/f207-channel-les-timing.md` ([the brief](briefs/f207-channel-les-timing.md)), part P4 of the scoping
record [ADR 1180](1180-f207-les-catalogue-scoping-record.md) (its addendum 3), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f207-channel-les-timing`, at the brief's commit fa2007c33
(on P3's head 43973e7a8), named B below. Scratch folder `E:/projects/cfd/w49i-work/f207-channel-les-timing-scratch`
(named S below).

Size (agent): diagnosed; 0; 0; 0; 120000

## What was read

`AGENTS.md`, the rules (version 6), ADR 1180 and the brief, each in full, before any other work; ADR 1183 in full with its
three addenda ([ADR 1183](1183-f207-registration-inflow-outflow-channel-les.md): the case D2 to D4, the probe P1, its miss,
the H1 extrapolation); `crates/rcfd-turb/tests/f207_channel_les.rs` (the harness `case`, `advance`, the probe);
`crates/rcfd-turb/src/les.rs` (the WALE update, `WallInfo::new` with its nearest-wall search, `update_shear`, `nu_face`);
of `crates/rcfd-fv/src/pimple.rs` `PimpleSettings::piso` (lines 1154 to 1221), `StepInfo` (lines 1321 to 1339), and
`step_with` (lines 1819 to 2880: the momentum predictor, the pressure correctors), `PeriodicLinks::solve` (lines 3477 to
3484); `FvMatrix::solve` (`crates/rcfd-fv/src/fvmatrix.rs` lines 62 to 84), `solve_pressure` (`crates/rcfd-fv/src/pressure.rs`
lines 246 to 258), `Ic0` (`crates/rcfd-linalg/src/precond.rs` lines 45 to 75); where `rcfd-linalg` and `rcfd-fv` use rayon
(a grep); of [ADR 0363](0363-f466-registration-bounded-forcing-stop-on-t.md) the cost line (line 96) and its M6 row; of
ADR 1096 the cost derivation (lines 84 to 102); `docs/process/tolerances.md`. Bytes: about 110 000.

What the reading already says (facts of the code, not measurements):

- The P3 case uses `PimpleSettings::piso` with `amg_pressure: false`: each pressure solve is CG preconditioned by
  incomplete Cholesky (`Ic0`, `fvmatrix.rs` line 66), tolerance `tol_rel 1e-7`, at most 3000 iterations, two correctors per
  step. The `Ic0` sweeps are sequential (no rayon in `precond.rs`); the matrix-vector product and the vector operations of
  CG use rayon (`matrix.rs`, `vecops.rs`).
- The momentum equations: with the periodic `zmin`/`zmax` pair the links are not empty, so each of the three components is
  copied to CSR and solved by BiCGStab with `Ilu0` (`pimple.rs` line 3483; the ILU sweeps are sequential too), and the
  first outer iteration's residual forms the CSR once more (`lk.residual`, line 3474).
- ADR 1180's cost basis (17 us per cell-step on one thread) is ADR 0363's R1: the DFG 2D-2 case, a **two-dimensional**
  mesh of 53 136 cells with the immersed solid, run with `amg_pressure = true` (ADR 0268's harness), where every pressure
  solve of steps 2949 and 2950 needed **10** AMG-CG iterations (ADR 0363 line 327). The P3 case is three-dimensional,
  stretched to a first cell of `Delta y+ = 1` against `Delta x+ = 35`, and uses `Ic0`-CG.
- `WallInfo::new` searches the nearest wall face of every cell over all wall faces: 262 144 x 8 192 = 2.1e9 distance
  evaluations, in the set-up only; per step, `update_shear` visits the 8 192 wall faces.

## Design: what is measured, and how

**M0. Instrumented copy (scratch, never committed).** `git archive fa2007c33` unpacked to `S/src`; only two files of that
copy are changed:

1. `S/src/crates/rcfd-fv/src/pimple.rs`: a `pub static PROF: Mutex<Vec<(&'static str, f64, usize)>>` and
   `std::time::Instant` reads around these sections of `step_with` (each pushes its label, seconds and an iteration count
   where there is one): `pre` (entry of `step_with` to the comment "momentum predictor": history defects, `pressure_bc`,
   the pressure gradient); `mom_solve` (each call of `lk.solve`, line 2390, with the BiCGStab iteration count, which needs
   `solve` to return its `SolveStats`); `mom_asm` (the component loop, lines 2210 to 2409, less its `mom_solve`); `between`
   (lines 2410 to 2537); `p_solve` (the `match` of lines 2715 to 2759, with its iteration count `it`); `corr_other` (the
   rest of each corrector's body); `post` (from the end of the outer loop to the normal return). Nothing in the arithmetic
   changes: the reads only take the clock.
2. `S/src/crates/rcfd-turb/tests/p4_timing.rs`: P3's harness copied (`geometry`, `spec`, `mean_and_scale`, `case`) with the
   step split as in `advance`, each part timed: `next_bc`, `set_bc`, `update` (the WALE update with `update_shear`),
   `nu_face`, `step` (the whole `s.step`, from outside), `advance` (all five, one clock). After each step it drains `PROF`
   and prints one line per step: the parts, the pressure iterations of each corrector, `StepInfo.p_iters`, `res_p`,
   `courant`. The set-up at full size is timed in parts: `geometry`, `create_model` (with `WallInfo::new`),
   `SyntheticInflow::new` + `InflowBc::new`, `PimpleSolver::new`.

Build and runs: release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR=S/target`, one at a time, each run once, test thread 1
(`--test-threads=1`), `RAYON_NUM_THREADS` as below. Before each build or run the free commit memory is read (the brief's
command; below 12 GB wait), and the load is recorded: free memory, the processor load (`Win32_Processor.LoadPercentage`),
and the number of `cargo`, `rustc` and test processes (`Get-Process`). Logs in `S/logs/`.

**The runs (fixed here; each once).**

| Run | Mesh | Cells | Threads | Steps | Settings |
|---|---|---|---|---|---|
| R1 | 64 x 32 x 16 of the same domain and grading ratio | 32 768 | 4 | 10 | P3's case (D2 to D4 of ADR 1183) |
| R2 | 64 x 32 x 16 | 32 768 | 1 | 10 | P3's case |
| R3 | 128 x 64 x 32 (P3's D2) | 262 144 | 4 | 6 | P3's case; the set-up timed in parts |
| R4 | 64 x 32 x 16 | 32 768 | 4 | 10 | P3's case with `amg_pressure = true` (an existing opt-in) |
| R5 | 128 x 64 x 32 | 262 144 | 4 | 4 | P3's case with `amg_pressure = true` |

Ten steps at full size in all (R3 and R5), the brief's cap. R4 and R5 measure the effect of one candidate change on the
same case; they are measurements, not a change of P3's test. The reduced mesh keeps P3's `case(n)` (its spanwise
spacing, ramp and generator follow `n`).

**What is computed from each run.** Per step: the time of every part; the share of each part in `advance`; the pressure
iterations of each of the two correctors and the momentum iterations of each component. Per run: the mean over steps 2 to
the last (step 1 starts the BDF2 history and the pressure from zero, as P3's probe excluded it) of each part and of
`advance`, the shares of these means, the cost per cell-step `advance / cells` (and times the thread count, for the
comparison with the one-thread basis), and whether the pressure iterations grow from step to step (the iteration counts of
the last step against the second). The ranked list is R3's parts by their mean share, with R1's beside them.

**The two factors of the brief.** (a) 2.4 = 42.349 s / 17.8 s (P3's probe against its limit) and (b) about 9.5 = 35.3 h /
3.7 h = 42.35 s / 4.46 s (ADR 1180's one-thread basis). Both are explained, part by part, from R3's means: the pressure
solves' share and iteration count against the basis case's 10 AMG-CG iterations; the threads (R1 against R2); the loaded
machine (the load records, and R3 against P3's probe of the same case); and R5 against R3 for the gain of the change. The
explanation is arithmetic on the measured numbers, written in addendum 1.

**The loaded machine.** Absolute times are taken as unreliable; the shares and the iteration counts are what the result
rests on (the brief, item 4). A quiet-machine repeat for the lead is named in addendum 1: R3 and R5 of the scratch harness,
with nothing else running.

**Cw.** Public literature only: the WALE paper of Nicoud and Ducros (Flow Turbul. Combust. 62 (1999) 183-200) if a copy
can be read, or a later open paper that states 0.325 or the WALE constant with where it comes from. The result is the
source with its place (equation, table, page), or "none read". No vendor documentation. If a source is read and located, the
value goes in `docs/reference-data.d/1184-F-207.part`.

## Checks (rule 14)

One check; everything else above is a measurement.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | coverage: in R1 and in R3, the sum of the mean timed parts (outside: `next_bc`, `set_bc`, `update`, `nu_face`; inside: `pre`, `mom_asm`, `mom_solve`, `between`, `p_solve`, `corr_other`, `post`) over the mean `advance` | `>= 0.95` in each | the brief (its decision rule asks the ranked list to account for the measured step within a share registered beforehand); 0.95 fixed here: the untimed code between the sections is loop control and the calls of `step_with` before `pre` starts, small against one sparse solve | 0.99 | 1.04 (0.99 / 0.95) | code verification |
| L1 | owned files only | `git diff --name-only fa2007c33..HEAD`: this ADR, `docs/roadmap/proposals/1184-F-207.json`, at most `docs/reference-data.d/1184-F-207.part` | the brief | holds | exact | unchanged default output |
| L2 | proposal and process | `python scripts/roadmap_proposals.py check --start 1209 docs/roadmap/proposals/1184-F-207.json` passes; `python scripts/process_report.py --check` fails on nothing but a generated file that is only not current; every relative link of this ADR resolves | rules 7, 9 | pass | exact | code verification |

No test file is added, so no hosted gate is run (the brief) and no mutation is committed (rule 16 concerns a test file;
there is none). `baseline_hashes` is not run: no library source is changed (L1).

## Decision rule

**diagnosed** if C1 holds in R1 and R3 and the ranked list, the two factors and the recommended change are given from the
measurements; **partial** otherwise, naming what missed or was not run. This part does not change F-207's status: the
proposal keeps F-207 partial and proposes the follow-up item.

## Not covered

- Bit-identity of the instrumented copy with the library is argued from the code (the reads take only the clock), not
  checked by a run.
- A profiler run (none is installed for this purpose on the machine); the parts are timed by clock reads only.
- The WALE update is timed as one part (gradient, model, wall shear together).
- The accuracy of the LES with `amg_pressure = true` (R4, R5 measure time and iterations only); H1 itself.

## Amendment 1 (2026-12-17): the parts of the pressure solve, before R2 to R5

Written after R1 and before any of R2 to R5; nothing above is changed, and R1 is not run again. R1 (`S/logs/r1.log`) puts
83 % of the step in `p_solve` with only 9 or 10 CG iterations per solve, so the cost of a solve is not in its iterations.
Reading `solve_pressure_inner` (`crates/rcfd-fv/src/pressure.rs` lines 372 to 508) shows why the registered sections cannot
split it: with the periodic `zmin`/`zmax` pair the pressure condition has coupled faces, `extras` is not empty, and every
solve takes the branch of lines 488 to 505. That branch forms a CSR matrix from triplets and builds a new aggregation AMG
(`Amg::new`) for CG on every call, whatever `amg_pressure` says. The first pass also forms a CSR from triplets for its
initial residual (lines 434 to 442). So R4 and R5 (`amg_pressure = true`) are expected to time the same path as R1 and R3.
They are kept as registered and run once each, as a measured control of that reading.

The added measurement: five more clock reads in the scratch copy's `solve_pressure_inner`, pushed to the same `PROF` under
labels that the C1 sum does not include (they lie inside `p_solve`): `ps_asm` (the divergence, `coupled_gamma` and
`assemble`), `ps_res0` (the initial residual with its CSR), `ps_csr` (the triplets and `CsrMatrix::from_triplets` of the
solve), `ps_amg` (`Amg::new`), `ps_cg` (the `cg` call). The harness prints their means per run beside the registered
means. Nothing else of the plan, the runs, C1 or the decision rule changes. The scratch copy is rebuilt with these reads
before R2; R2 to R5 then run once each, in order, as registered.
