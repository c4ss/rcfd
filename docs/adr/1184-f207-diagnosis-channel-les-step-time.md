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

## Addendum 1: results (2026-12-17)

Written after R1 to R5; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: 90dcca49d (the
registration, alone), f728b5a58 (amendment 1, before R2), then this addendum with the reference-data part and the proposal.
Scratch copy `S/src` (`git archive fa2007c33`, instrumented by `S/instrument.py` and, after amendment 1, `S/instrument2.py`;
harness `S/src/crates/rcfd-turb/tests/p4_timing.rs`), built once before R1 and once after amendment 1 (`S/logs/build.log`,
`S/logs/build2.log`), each run once by `S/run.sh`, logs `S/logs/r1.log` to `r5.log`. Each run's load was read just before
and just after it (free commit memory, free physical memory, processor load in percent, which includes the run itself, and
the number of `cargo`, `rustc` and test processes on the machine).

### The runs: what was registered and what came out

Means over steps 2 to the last; shares are of the mean `advance`.

| Run | Registered | Load (before / after) | Mean step (`advance`) | Per cell-step | Pressure iterations per corrector | C1 |
|---|---|---|---|---|---|---|
| R1 | 32 768 cells, 4 threads, 10 steps | 37.2 GB, 71 % / 57 %; cargo 2, rustc 1, tests 4 | 0.3980 s | 12.15 us | 9, 9 (10 in steps 3, 7, 10) | 0.9976 |
| R2 | 32 768 cells, 1 thread, 10 steps | 37.2 GB, 63 % / 66 %; cargo 2, rustc 1, tests 4 | 0.4005 s | 12.22 us | the same as R1 | 0.9974 |
| R3 | 262 144 cells, 4 threads, 6 steps | 37.5 GB, 57 % / 36.9 GB, 80 %; cargo 1 to 3, tests 4 | **3.5862 s** | 13.68 us | 10, 10 in every step | **0.9992** |
| R4 | as R1, `amg_pressure = true` | 37.3 GB, 71 % / 70 % | 0.3983 s | 12.16 us | the same as R1 | 0.9975 |
| R5 | as R3, `amg_pressure = true`, 4 steps | 36.7 GB, 63 % / 37.1 GB, 80 % | 3.8512 s | 14.69 us | 10, 10 | 0.9992 |

Set-up at full size (R3): geometry 4.16 s, fields and solver 0.01 s, `create_model` (the WALE model with `WallInfo::new`)
19.30 s, generator below 1 ms; 23.47 s in all. The momentum solves took 2 or 3 BiCGStab iterations per component in every
run. Neither iteration count grows over the steps: the pressure counts of the last step equal those of the second (R3, R5)
or exceed them by one in one corrector (R1, R2, R4). R4 and R5 print the same `res_p`, Courant numbers and iteration counts
as R1 and R3 step by step: `amg_pressure` does not change this case, as amendment 1 read from the code.

**C1: met** (limit `>= 0.95`; R1 0.9976, R3 0.9992).

### Where the time of a step goes (ranked, R3 at full size, R1 beside it)

| Rank | Part | R3 mean | R3 share | R1 share |
|---|---|---|---|---|
| 1 | `p_solve`: the two pressure solves | 3.0010 s | 83.68 % | 83.17 % |
| | of it: `Amg::new`, a new AMG hierarchy for each solve | 1.3553 s | 37.79 % | (R2: 45.89 %) |
| | of it: the CG iterations (10 per solve, W-cycle preconditioner) | 1.2329 s | 34.38 % | (R2: 24.02 %) |
| | of it: the initial residual with its own CSR from triplets | 0.1875 s | 5.23 % | (R2: 5.13 %) |
| | of it: the solve's CSR from triplets | 0.1823 s | 5.08 % | (R2: 4.78 %) |
| | of it: the divergence and the assembly | 0.0192 s | 0.54 % | (R2: 0.77 %) |
| 2 | `mom_solve`: three BiCGStab-ILU(0) solves | 0.2497 s | 6.96 % | 6.28 % |
| 3 | `mom_asm`: gradients, convection, Laplacian, links, BDF2 | 0.1994 s | 5.56 % | 6.42 % |
| 4 | `corr_other`: H/A, fluxes, the velocity correction | 0.0518 s | 1.45 % | 1.40 % |
| 5 | `update`: the WALE update with the wall shear | 0.0386 s | 1.08 % | 1.08 % |
| 6 | `pre`, `post`, `between`, `nu_face`, `next_bc`, `set_bc` | 0.0427 s | 1.19 % | 1.42 % |

(R1 was run before amendment 1, so its pressure split is not printed; R2 is the same mesh.) The pressure equation of this
case is the same matrix in both correctors of a step (the same `gamma_j`, conditions and pin; only the right-hand side
changes), and yet its CSR is formed three times and its AMG hierarchy twice per step (`pressure.rs` lines 438 to 441 and
488 to 501). The hierarchy set-up, the Gauss-Seidel W-cycle and ILU(0) are sequential: four threads give 1.006 times one
thread (R2 against R1).

### The two factors of the brief

- **2.4 (P3's 42.349 s against its limit 17.8 s).** The code does not account for it. The same case, built from the same
  commit, takes 3.586 s per step in R3, 0.20 of the limit. P3's probe was 11.8 times R3, and its set-up (108.5 s) was 4.6
  times R3's (23.5 s). The set-up is the same code in both. The inference, not a measurement: P3's probe ran under a much
  heavier load than R3 (its load was not recorded). R3 itself ran on a busy machine (57 to 80 % processor load, other
  cargo processes).
- **About 9.5 (35.3 h against ADR 1180's 3.7 h; 42.35 s against 4.46 s).** At R3's rate H1 takes 23.5 s + 3000 x 3.586 s
  = **3.0 h**, inside ADR 1180's 1.2 to 3.7 h. The cost per cell-step, 13.7 us of wall time on 4 threads, is 0.80 of the
  basis' 17 us on one thread. The basis case (2D, 10 AMG-CG iterations per solve) is close in kind: this case also uses
  AMG-CG with 10 iterations, because the periodic pair forces that branch. ADR 1180's assumed 1x to 3x speed-up of four
  threads does not exist for this step (1.006). So the lower end, 1.2 h, is not reachable, and the upper end holds. The
  factor of about 10 is the factor of P3's run conditions (11.8), not of the solver.

**The loaded machine.** Absolute times differ by 11.8x between two runs of the same case on the same machine, so only the
shares and the iteration counts are taken as solid. The shares of R1 and R3 agree within 1 point per part, and with R2 and
R5. **Quiet-machine repeat, for the lead** (about 2 min, with nothing else running): P3's own uninstrumented probe,
`RAYON_NUM_THREADS=4 cargo test -p rcfd-turb --release --test f207_channel_les p1_timing_probe_full_mesh_known_miss -- --ignored --nocapture --test-threads=1`.
It prints the set-up and the mean step of steps 2 to 10. It is a record, not a re-judgement: P1's miss stands (rule 2).

**Observation for H1 (not a check).** The largest Courant number grows from 0.67 (step 1) to 1.16 (step 6) in R3, against
P3's estimate of 0.58. Six steps do not show whether this settles.

### The recommended change and its expected gain

Build the pressure CSR and the AMG hierarchy once per step in the coupled (periodic) branch of `solve_pressure_inner`, and
use them for both correctors and for the initial residual. The matrix is the same, and the hierarchy is deterministic, so
every result stays bit-identical (rule 3). Expected gain from R3: half of `ps_amg` and of `ps_csr` is 0.769 s a step
(21.4 %). Most of `ps_res0` is a third CSR build, which adds up to 0.188 s (26.7 % in all). That gives a step of 2.63 to
2.82 s and H1 of 2.2 to 2.4 h. Reusing the hierarchy across steps (F-1131's subject) would save up to all of `ps_amg`
(37.8 %), but it changes the bits.

### Cw

The open copy of Nicoud and Ducros (1999), hal-00910373, was read (`S/nicoud_ducros_1999.md`). The paper does not state
0.325:
- Section 2, the equation after Eq. (13), defines `Cw^2 = Cs^2 alpha` from equal mean subgrid dissipation.
- Table 1 gives alpha 10.52 to 11.27 for six fields, and the text says "0.55 <= Cw <= 0.60 is appropriate for Cs = 0.18".
- Section 3.1 fits Comte-Bellot and Corrsin best with "Cw about 0.5" (about 0.45 on 48^3) and sets "the constant Cw ... to
  0.5".

The repository's 0.325 equals 0.1 x sqrt(10.5625). Cs = 0.1 is the channel value that section 1 names, and alpha 10.56 lies
between fields b and d of Table 1. That is a reconstruction, not the paper's value. Recorded in
`docs/reference-data.d/1184-F-207.part`. Whether P3 should run H1 with 0.325 or 0.5 is not decided here (rule 6: it would
change a default result).

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | `>= 0.95` in R1 and R3 | 0.9976, 0.9992 | yes |
| L1 | owned files only | see the report (`git diff --name-only fa2007c33..HEAD`) | yes |
| L2 | proposal check, process report, links | see the report | see the report |

Not run: no test file, so no gate and no mutation (registered). Deviation: R1 had no pressure split (amendment 1 came after
it).

Actual size: diagnosed; 1 (the follow-up's registration); 0; 1; 175000.

Decision by the registered rule: **diagnosed**. C1 holds in R1 and R3. The ranked list, the two factors and the recommended
change are given from the measurements. F-207 stays **partial**.

### Open questions for the maintainer

1. H1 now. (a) Run H1 as registered (about 3.0 h at R3's rate), after the quiet repeat above confirms the rate. (b) First
   the follow-up below (about 2.2 to 2.4 h), then H1. Recommended: (a). The follow-up is bit-identical, so H1's verdict
   would not change, and waiting for it saves less than an hour.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1184, 2026-12-17, diagnosed (part P4, read and measure): the P3 channel LES case (262 144 cells) takes 3.59 s a step on 4 threads (P3's probe saw 42.3 s under heavier load), so H1 is about 3.0 h; 84 % of a step is the two pressure solves, which with the periodic pair rebuild a CSR and an AMG hierarchy per solve (38 % of the step) for 10 CG iterations each; threads give 1.006x; Cw 0.325 is not in Nicoud and Ducros 1999 (they set 0.5).

> Gap: Met: the synthetic-inflow clause (ADR 1181). Missing: channel LES recovering the log law within 5 percent after a developing length (ADR 1183: case and check H1 in place, H1 not run; about 3.0 h at ADR 1184's measured rate) and decaying isotropic turbulence following Comte-Bellot and Corrsin (ADR 1182, partial). Not delivered: the subgrid and hybrid variants the title lists, case-tree keys for the synthetic inflow.

> Follow-up: "One pressure matrix and AMG hierarchy per PISO step with periodic faces"; deps: none; acceptance: in the coupled branch of the pressure solve the CSR and the AMG hierarchy are built once per step and shared by the correctors and the initial residual; baseline_hashes and the F-207 channel tests unchanged bit for bit; the mean step of ADR 1184's R3 case measured back to back with the base at most 0.85 of it (ADR 1184 expects 0.73 to 0.79).

The same entries are `docs/roadmap/proposals/1184-F-207.json`.

## Addendum 2: the place of the Cw source (2026-12-17)

The source named in addendum 1 as Nicoud and Ducros (1999) is cited at its places in one sentence here, for the process
report's lint: section 2, Eq. (13) and the equation after it, and Table 1; section 3.1; section 1 for Cs = 0.1; doi
10.1023/A:1009995426001, open copy hal-00910373. Nothing above is changed.
