# ADR 0943: speed-up registration: a benchmark set, the bit-identity checks of the default path, and the limits of the opt-ins

Status: **REGISTERED 2026-11-30, written before any code of the speed-up work and before any run of its checks.** Before
this text nothing of the work was written, compiled or run: the files under "What was read" were read and nothing else was
done. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/speedup-100x.md` (the lead's task text of 2026-11-30, which reached the agent as a prompt; no brief file
existed on main, so the agent writes that text into the brief file in the commit after this one) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `speedup-100x`, at main
37bf9f69. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/speedup-100x`, scratch folder
`E:/projects/cfd/w49i-work/speedup-100x-scratch`, target directory in that folder. No roadmap item: the work is the
maintainer's target "make rcfd's simulations 100x faster", issued by the lead without an F-number.

## The task

The brief, as read: make the simulations of rcfd faster, with 100x as the maintainer's target, and report honestly the
factor reached on each simulation, never a speed-up that was not measured. Binding constraints of the brief:

- **k1** default results stay bit-identical: `baseline_hashes` and every golden unchanged and never re-recorded; every
  existing test passes, none ignored, skipped or loosened; no reordering of floating-point sums on the default path
  unless the result bits are shown unchanged;
- **k2** a faster path that changes results is an opt-in: off by default, with its own accuracy check against the default
  path, registered here with a limit (rule 15);
- **k3** clean-room (rule 4);
- **k4** no push, no merge, plain commits; the busy files (the MCP server crate, `crates/rcfd-io`, the sliding and region
  code of `crates/rcfd-api/src/sim/sliding.rs` and its neighbours, the shell and layup code of `rcfd-fem`) are not
  edited; nothing here depends on code without callers (another branch is deleting such code).

Its process: a benchmark set (B), a profile (P), registration (this file), bit-preserving speed-ups first, then opt-in
algorithmic speed-ups as separate commits, the registered checks run once, and a report with the factor per benchmark,
the profile, the commits, the bit evidence, the opt-ins with their accuracy, and follow-up items toward 100x.

## What was read

AGENTS.md; the rules (version 6, in full); the head of `docs/ROADMAP.md` (the priority statement of 2026-11-30); the
tolerance table `docs/process/tolerances.md` (in full); `docs/adr/briefs/README.md`; the registration ADR 0935 (in
full, for form); `scripts/process_report.py` lines 40 to 80 and 525 to 570 (the kind words and the lint of a
registration). Code, read to find where time can go and what must not change:

- `Cargo.toml` of the workspace (no `[profile.*]` table: the release profile is Cargo's default, `opt-level = 3`,
  `codegen-units = 16`, thin local LTO, no `target-cpu`);
- `crates/rcfd-linalg/src/vecops.rs` (in full: `dot`, `norm1`, `sum`, `axpy`, `xpby`, `scale`, each over
  `par_chunks(CHUNK)` with `CHUNK = 4096`, the reductions summing per-chunk partials in chunk order, and the test
  `reductions_are_bit_identical_across_thread_counts`); `matrix.rs` (in full: `LduMatrix::matvec` a serial scatter,
  `to_csr` with a per-row `Vec` sort, `CsrMatrix::matvec` and `residual` over `par_chunks_mut(CHUNK)`, `matmul`);
  `solvers.rs` lines 1 to 260 (`cg`, `bicgstab`: per iteration one or two operator applications, one or two
  preconditioner applications and three to five rayon reductions or updates, with fresh work vectors per call);
  `backend.rs` (in full: `LinearOptions`, the CPU twin of the device preconditioners);
- `crates/rcfd-fv/src/fvmatrix.rs` lines 60 to 85 (`FvMatrix::solve`: CG with `Ic0` on a symmetric matrix, otherwise
  `to_csr` and BiCGStab with `Ilu0`, both built afresh at every call; `solve_amg_with`); `simple.rs` lines 1 to 250 and
  the outline of `iterate` (lines 816 to 1460: clones of `u`, `p`, `phi`, the momentum matrix and the pressure field per
  iteration; the pressure solve with `amg: false`); `pressure.rs` lines 170 to 225 and 470 to 505 (`PressureControls`,
  `device_solve`, the AMG and DIC branches); `convection.rs` lines 195 to 240 and `diffusion.rs` lines 180 to 260 (the
  assembly as per-face and per-cell `into_par_iter().map(..).collect()`, results independent of the thread count);
- `crates/rcfd-api/src/sim.rs` lines 3600 to 3760 (`Simulation::step`), the line `s.amg_pressure = geom.n_cells() > 2000`
  (transient engines take AMG above 2000 cells); `linsolver.rs` lines 1 to 80 (the case keys `linear_solver.device`,
  `preconditioner`, `chebyshev_degree`, ADR 0038); `solid_case.rs` lines 1 to 140, 640 to 660, 1937 to 2030 (the solid
  case entry points); `crates/rcfd-fem/src/nl_transient.rs` (the list of public functions of `Integrator`);
- `crates/rcfd-api/tests/baseline_hashes.rs` lines 1 to 120 (the FNV-1a digest of the fields and fluxes after 60 steps);
  `si_solid_case_default_bits.rs` lines 1 to 80 (the digests of a solid report and `.vtu`);
- the case files named in B below, and `crates/rcfd-api/tests/registry_setups_w39a.rs` lines 29 to 122 (the flat plate),
  `sliding_case_f303.rs` lines 1 to 130 (the sliding set-up), `crates/rcfd-fem/tests/f703/r_body.rs` lines 1 to 120 and
  958 to 980 (a nonlinear transient `Integrator` set-up);
- `docs/solid-case-file.md` (the table of keys, lines 18 to 60).

Tools found on the machine (looked up, not run as checks): no sampling profiler that works without administrator rights
(`wpr`/`xperf` need them, and the session has none; no `perf` or `valgrind` in WSL, no `sudo`), Visual Studio 18's
`VSDiagnostics.exe` collector (whether it runs without elevation is not known before trying), an NVIDIA RTX 5080 with
CUDA 13.4 (the `cuda` feature of `rcfd-gpu`, ADR 0038), 16 logical processors, about 35 GB of free memory. Hardware
instruction counts are not readable without a kernel profiler, so the comparisons use single-thread CPU time instead.

Arithmetic beforehand, from the code read and first principles, not a result. A rayon parallel iterator called from a
thread outside the pool injects a job and blocks until a worker finishes it, a cost of the order of microseconds per call
whatever the length; a CG iteration on the default path makes five such calls (two `axpy`, two reductions, one `xpby`),
and the momentum and pressure assembly about six per equation. On the 1024 cells of the 32 x 32 cavity a reduction does
about 2000 floating-point operations, well under a microsecond, so on the small 2D cases of the set the fixed cost of
the parallel calls can be of the same order as the arithmetic or larger. A serial run of the same chunks in the same
order gives the same bits: every chunk's partial is the same sequential sum, and the partials are summed in chunk order
either way. That is the basis of D2.

## The benchmark set (B)

Every benchmark runs through the public API in one process of a new example, `crates/rcfd-api/examples/speed_bench.rs`,
named by its first argument: a flow case is `Case::parse_toml_in` (or `Case::load`), `Simulation::new`, then
`Simulation::run(N)` with the fixed step count `N` below; a solid case is `run_solid_case_file` or `run_solid_case_any`
into a directory of the scratch folder; the nonlinear transient is `rcfd_fem::nl_transient::Integrator`. The step counts
cap the run time; they are fixed here from the sizes, not from any run.

| Id | Simulation | Source | Kind | Steps N |
|---|---|---|---|---|
| C1 | lid-driven cavity Re 100, 32 x 32, SIMPLEC | `example-projects/quick-start/cases/cavity-re100.toml` | shipped example, milestone (cavity) | 300 |
| C2 | lid-driven cavity Re 100, 128 x 128, SIMPLE, linear upwind | C1 with `nx = ny = 128`, `algorithm = "simple"` | larger cavity | 100 |
| C3 | heated cavity Ra 1e4 | `example-projects/quick-start/cases/heated-cavity-ra1e4.toml` | shipped example, energy | 200 |
| C4 | backward-facing step Re 400, 200 x 40, SIMPLEC | `example-projects/wind-tunnel/cases/step-re400.toml` | shipped example, milestone (step) | 200 |
| C5 | flat plate Re_L 1e5, 100 x 60 graded | `FLAT_PLATE` of `registry_setups_w39a.rs`, copied into a bench file | milestone (flat plate) | 200 |
| C6 | plane channel, k-omega SST, Re_tau 395 | `cases/channel/sst_channel.toml` | turbulent | 300 |
| C7 | NACA 0012, alpha 4 deg, k-omega SST, O-grid file | `example-projects/wind-tunnel/cases/naca0012-aoa4.toml` | shipped example, turbulent, file mesh | 50 |
| C8 | cylinder Re 100, PISO, 64 x 48 O-grid | `example-projects/wind-tunnel/cases/cylinder-re100.toml` | shipped example, transient | 40 |
| C9 | spanwise-rotating channel (rotating frame) | `cases/rotating_channel/rotating_channel.toml` | rotating | 300 |
| C10 | FAN-01 blade passage, MRF, k-omega SST | `example-projects/axial-fan/cases/fan01-passage-upwind.toml` | shipped example, rotating 3D | 5 |
| C11 | sliding rotor-stator annulus, PISO | the base text of `sliding_case_f303.rs` with `[mesh.sliding] angular_velocity = 1.0`, `nu = 0.01`, its strain initial field and walls, copied into a bench file | sliding | 8 |
| S1 | static, cantilever Hex8 160 x 8 x 8, direct solver | `crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml` with `divisions = [160, 8, 8]` | large static | 1 |
| S2 | static, cantilever Tet10 80 x 4 x 4, CG with aggregation multigrid | `cantilever_tet10_amg_1e8.toml` with `divisions = [80, 4, 4]` | static, iterative | 1 |
| S3 | modal, Hex8 block 40 x 4 x 4, 10 modes | `cantilever_hex8.toml` with `divisions = [40, 4, 4]`, `[analysis] type = "modal"`, `modes = 10` | modal | 1 |
| S4 | nonlinear static, punch block Hex8 16^3, neo-Hookean | `crates/rcfd-api/tests/solid_cases_si/nonlinear_block16.toml` | nonlinear | 1 |
| S5 | linear transient, bar of 20 Hex8, 6284 steps | `crates/rcfd-api/tests/solid_cases_si/transient_bar_fine.toml` | transient | 1 |
| S6 | nonlinear transient, neo-Hookean Hex8 cantilever 8 x 2 x 2 with a tip load, `Integrator` with `NlTransientOptions::new(1e-4)` | written in the example from the set-up of `r_body.rs` lines 958 to 980 | nonlinear transient | 40 steps |

The bench files (C2, C5, C11, S1 to S3) go in a new directory `bench/speed/`. If a set-up of the list is refused by the
code (a parse error or a refusal of the builder), the refusal is recorded and the set-up is corrected by an amendment
before any timed run; this choice is made by the refusal, not by any timing.

**Measures.** For each benchmark and each build, a driver script `scripts/speed_bench.py` runs the example as a separate
process, five times, and records per run: the wall time of the simulation inside the process (printed by the example,
from `std::time::Instant`, set-up included and process start excluded), the process CPU time (user plus kernel, read by
the driver from the operating system after the process ends), and the digest D (below). It does this at
`RAYON_NUM_THREADS=1` (the before/after comparison, the least noisy) and with the default thread count (16, the wall time
a user sees). Reported: the median and the spread (minimum and maximum) of the five. The machine is shared with other
agents, so a ratio is taken between medians measured in the same session where possible; instruction counts are not
available (above).

**The digest D** of a run: FNV-1a 64 over the little-endian bytes of `f64::to_bits` of every value, as
`baseline_hashes.rs` does. Flow: the fields `ux, uy, uz, p, T, k, omega, epsilon, nut` that `Simulation::field` returns
and `Simulation::flux()`, and the number of steps run. Solid: the report JSON without `outputs` serialised by
`serde_json::to_string`, and the bytes of every file written. S6: the displacement, velocity and acceleration vectors
after the last step.

## Design

Two classes of change, each as its own commit or commits, each followed by the digest check B2 on the whole set.

**D1, the profile.** Where the time goes is found first with what the machine allows: the example's own split of set-up
and run time, `VSDiagnostics.exe` with its CPU-usage configuration if it collects without elevation, otherwise timers in
the example around the public calls and, if needed, temporary timers in a scratch copy that are never committed. The
profile is recorded in addendum 1 per benchmark (assembly, linear solves, gradients, allocation, set-up).

**D2, bit-preserving speed-ups** (k1), from first principles, each shown to keep every digest:

- **D2a, the small-size path of the parallel kernels.** In `rcfd-linalg` (`vecops.rs`, `CsrMatrix::matvec` and
  `residual`) and in the assembly loops of `rcfd-fv` that are per-face or per-cell maps, a vector short enough
  (a threshold fixed in the code, a whole number of chunks) runs the same chunks in the same order on the calling thread
  instead of through the pool. Each element and each chunk partial is computed by the same expression in the same order,
  and the partials are summed in the same order, so the bits cannot change (the arithmetic above); the parallel path above
  the threshold is unchanged.
- **D2b, repeated allocation and pattern builds.** Work vectors of the Krylov solvers, `LduMatrix::to_csr`'s per-row
  sorting, the per-iteration clones of `SimpleSolver::iterate` and similar, found by the profile: the same values computed
  into reused or pre-sized storage, or a row sorted in place. No arithmetic is reordered.
- **D2c, caching** of geometry and matrix structure across iterations and steps where the profile shows a rebuild of
  something that does not change (the CSR pattern of an unchanged LDU addressing, for example).
- **D2d, the release profile** (`lto`, `codegen-units = 1`) and `-C target-cpu=native`. Rust does not contract a multiply
  and an add into a fused operation nor reassociate floating-point sums without an explicit call, so neither is expected
  to change a bit; this is checked (B4), not assumed. A change of the workspace's `[profile.release]` would lengthen every
  agent's build on the shared machine, so it is proposed as a named profile `[profile.fast]` that inherits `release`, and
  `target-cpu=native` (a binary that may not run on another processor) is measured only, as a build option for the user.

**D3, opt-in algorithmic speed-ups** (k2), each a separate commit, off by default, reachable through the library API
only (a new case key would change the schema golden, which rule 3 leaves to the maintainer: such keys are proposed as
follow-ups):

- **O1, AMG for the pressure solve of the steady SIMPLE and SIMPLEC engine.** The steady engine calls the pressure solve
  with `amg: false` (CG with DIC); the transient engines already take the aggregation AMG of `rcfd-linalg::amg` above
  2000 cells (`sim.rs`). O1 is a field of `SimpleSettings` (default off) that sets `amg: true` for the steady pressure
  solve, and a setter on `Simulation` that the example calls. The AMG is the existing one (its ADRs are those of
  `amg.rs`); nothing new is derived.
- **O2, the CUDA device for the pressure solve**, the existing case key `linear_solver.device = "cuda"` of ADR 0038, in a
  build with the feature `cuda`; nothing new is written; it is measured as an opt-in.
- **O3**, if the profile shows that the Krylov iterations of a benchmark dominate and O1 does not apply to it, another
  existing preconditioner of `rcfd-linalg` as an opt-in of the same form, named in an amendment before its run.

Mixed precision and larger stable time steps change the discrete solution or the time accuracy enough to need their own
verification; they are proposed as follow-ups with an estimated factor, not built here.

## Checks

Runs, each once, in release, in the worktree with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=8`:

- R0: the set B at 37bf9f69 plus the commit of the example and the driver (no library change), at 1 and 16 threads:
  the reference digests and the reference times.
- R1: after each commit of D2 and D3, the set B at 1 and 16 threads: digests, and the times of the last one.
- R2: at the head, on a `git archive HEAD | tar -m -x` copy in the scratch folder, in the background: the full test
  suite (`cargo test --release -p <crate>`) of every crate touched, `cargo test -p rcfd-api --release --test
  baseline_hashes`, `cargo test -p rcfd-cli --release --test docs_site`, `cargo fmt -p <crate> --check` and `cargo
  clippy -p <crates> --all-targets -- -D warnings`; then `python scripts/process_report.py --check` in the worktree.
- R3: the accuracy runs of O1 and O2 (below), once.
- R4: the set B in the `fast` profile, digests and times, and `baseline_hashes` in that profile.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B1 | `baseline_hashes` passes at the head, the file unchanged (`git diff 37bf9f69 -- crates/rcfd-api/tests/baseline_hashes.rs` empty) | pass, exact | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | the digest D of every benchmark of B, at 1 and 16 threads, after every commit equals R0's | 0 differing digests | k1; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B3 | R2: the full suite of every touched crate passes; the count of ignored tests per crate equals that of 37bf9f69; no file under `crates/*/tests` that exists at 37bf9f69 is changed; no golden file changed | pass; equal counts; 0 changed files | k1; rule 3 | pass | 1 | unchanged default output |
| B4 | R4: every digest of the `fast` profile equals R0's, and `baseline_hashes` passes in it | 0 differing digests | k1; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B5 | the new test `crates/rcfd-linalg/tests/speedup_bits_adr0943.rs`: each kernel of D2a (`dot`, `norm1`, `sum`, `axpy`, `xpby`, `scale`, CSR `matvec`, `residual`) gives the same bits as a reference written in the test as the code of 37bf9f69 (the per-chunk partials summed in order), on lengths 1, 4095, 4096, 4097, 3 x 4096 + 5 and one above the threshold, inside pools of 1, 2 and 8 threads and outside any pool | 0 differing bits | k1; tolerance table, "Bit-identity of default output" | 0 | 1 | code verification |
| P1 | the speed of the default path: the geometric mean over C1 to C11 of the ratio of the median 1-thread CPU time at the head to R0's | `<= 0.5` | tolerance table, "Run time or memory, as a budget" (a ratio `<= 0.5` where a speed-up is the claim) | 0.6 | 0.83 | unchanged default output |
| P2 | as P1, over S1 to S6 | `<= 0.5` | the same row | 0.9 | 0.56 | unchanged default output |
| P3 | the maintainer's target: every benchmark's ratio of the median wall time at its fastest measured path (default or opt-in, 16 threads) to R0's median 16-thread wall time | `<= 0.01` (100x) | the brief (the maintainer's target) | 0.3 | 0.03 | unchanged default output |
| A1 | O1 accuracy: C1 (32 x 32) and C4 run to convergence, `tolerance_u = tolerance_p = 1e-12`, `max_iterations = 20000`, once with the default and once with O1; `max |q_O1 - q_def| / max |q_def|` over the cells for `ux`, `uy` and over the cells for `p - mean(p)`, the largest of the three | `<= 1e-8` | tolerance table, "Same discrete problem by two routes" (`<= 1e-8`) | 1e-10 | 100 | code verification |
| A2 | O1 speed: C2's median 1-thread CPU time with O1 over the default's at the head | `<= 0.5` | tolerance table, "Run time or memory, as a budget" | 0.5 | 1 | unchanged default output |
| A3 | O2 accuracy: as A1 on C1, with `linear_solver.device = "cuda"` (Jacobi) | `<= 1e-8` | tolerance table, "Same discrete problem by two routes" | 1e-10 | 100 | code verification |
| A4 | O2 speed: C2's median wall time with O2 over the default's (16 threads) at the head | `<= 0.5` | tolerance table, "Run time or memory, as a budget" | 1 | 0.5 | unchanged default output |
| N1 | negative control of B2: the digest of C1 with `tolerance_p` changed from 1e-6 to 1e-5 (a one-character change of the input, run once at R0) differs from C1's | differs | B2's row (a digest that cannot see a change is not a check) | differs | 1 | unchanged default output |

The default-path speed rows (P1 to P3) have kind "unchanged default output" because the tolerance table puts run-time
budgets in that kind. P1 to P3 and A2, A4 are measurements of a shared machine: the median of five, with the spread
stated beside it.

## Negative controls and planned mutations

N1 above. Mutations, applied one at a time to a `git archive` copy of the head in the scratch folder by exact text
replacement (each old text checked to occur once), each run once against the test that must catch it:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | the serial path of `vecops::dot` sums the whole vector in one sequential sum instead of per-chunk partials summed in order | B5 |
| MU2 | the serial path of `vecops::sum` sums the chunk partials in reverse order | B5 |
| MU3 | the serial path of `CsrMatrix::matvec` starts each row's sum from the diagonal entry (columns reordered) | B5 |

MU1 is committed as `crates/rcfd-linalg/tests/speedup_bits_adr0943.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-linalg --target-dir target/mutation --test speedup_bits_adr0943`. MU0, the
copy without a mutation, runs first and must pass. A mutant that does not compile is not a run and is reported.

## Size

Size (agent): partial; 1; 6; 3; 400000

(Expected partial: the target 100x (P3) is not expected to be met by the means of the brief; P1 is expected near its
limit. One further registration expected (an amendment or a follow-up for a profile that changes the plan). Heavy runs:
R0, R1 (several), R2, R4 on the shared machine. Three questions for the maintainer (the `fast` profile, case keys for the
opt-ins, the 100x plan). Bytes read: about 400000.)

## Decision rule

There is no roadmap item; the decision is the one the lead records for this work.

- **done**: every row B1 to B5, P1 to P3, A1 to A4 and N1 met in its registered run with no amendment, and MU1 to MU3
  caught.
- **partial**: B1 to B5 met (the defaults bit-identical), some speed-up measured, and any of P1 to P3, A1 to A4 missed,
  not run, or met only after an amendment; or a mutation not caught. A missed speed row is recorded with its number and
  its diagnosed cause, not tuned (rule 2).
- **todo**: any of B1 to B5 missed: a default bit changed. A commit that changes a default bit is reverted before the
  report, and the work is reported without it.

## What is not covered

- Hardware instruction counts (no kernel profiler without elevation on this machine).
- The busy files of k4: the sliding code is benchmarked (C11) but not edited; a profile that points into it is reported
  as a follow-up.
- Distributed runs (`rcfd-dist`), the compressible, VOF and particle engines, the Studio and the MCP server: not in B.
- New case keys for the opt-ins (schema golden, rule 3): proposed, not made.
- Mixed precision, larger stable time steps, a new multigrid: proposed follow-ups with estimated factors.

## Amendment 1 (2026-11-30): S3's eigen tolerance, the registered set-up being refused

Written and committed before any timed run of R0, after one untimed smoke run of the set (each benchmark once at one
thread, to see that each set-up builds; it is not a registered run). S3 was refused by the solver: `solver
lowest_eigenpairs: subspace iteration did not converge in 200 iterations (tolerance 1e-10)`, the residuals of the wanted
pairs being between 7e-13 and 1.02e-9. This is a defect of the set-up (rule 2), not a result. Correction, fixed from
that refusal alone: `[analysis] tolerance = 1e-8` in `bench/speed/s3_modal_hex8.toml` (the largest printed residual,
1.02e-9, is below it by a factor of about 10). Nothing else of B changes. Every other benchmark built and ran.

## Addendum 1: results (2026-11-30)

Model: Claude Opus 5.5 (`claude-opus-5-5`). Rules: `docs/process/agent-rules.md`, version 6.

### Where the time went (D1)

Sampled CPU profiles (the Visual Studio diagnostics collector, CPU usage, read with xperf; shares of the samples):

- C4 at R0, 16 threads: 89.9 % in the thread pool, the kernel and waits. The useful work (`Ic0` 3.5 %, LDU matvec
  1.7 %, `eval_coeffs` 1.2 %) was a small part. The meshes of B (1 000 to 25 600 cells) are far below the size at which
  a rayon job per kernel call pays for itself: each call of `dot`, `axpy` or the assembly loops handed a few
  microseconds of work to the pool.
- C2 after D2a, 1 thread: `Ic0` apply 26.6 %, LDU matvec 15.1 %, pool and kernel 14.2 %, `eval_coeffs` 9.8 %, vector
  kernels 8.1 %, `Ilu0` 4.1 %, gradients about 4 %. The steady SIMPLE pressure solve (CG with DIC) dominates.
- C8 after D2, 1 thread: pool and kernel 32.4 %, preconditioners 13.6 %, CSR matvec 9.8 %, allocation and copies 9.5 %,
  AMG set-up and cycles 7.1 % (set-up `Amg::new` about 4.8 % of the samples; it is rebuilt for each solve).
- S4, 1 thread: the supernodal Cholesky 48.0 %, the FEM element loops and scatter 25.9 %, pool and kernel 12.8 %,
  allocation and copies 9.9 %. The structural cases spend their time in the direct factorisation, which D2 does not
  touch.

### Commits and their effect

| Commit | Change | Effect |
|---|---|---|
| d8c59397 | D2a: the `vecops` kernels, CSR `matvec` and `residual`, and the convection and Laplacian assembly run on the calling thread when `n <= 8 x 4096` or the pool has one thread, over the same chunks in the same order. D2b: `to_csr` sorts rows in one buffer and skips sorted rows; `Ic0` stores its two sweep factors (`a*b` precomputed, `(a*b)*c` unchanged). Test B5 | 34 of 34 digests equal at 1 and 16 threads; most of the measured gain |
| 0d94ea70 | D2a: `CsrMatrix::matmul` (the AMG set-up) is serial for few row blocks. D2b: `eval_coeffs` skips `Empty` patches, whose coefficients equal the buffer's initial value | 17 of 17 digests equal (1 thread); C8 and C10 a few per cent faster |
| b40aa5fc | D2d: `[profile.fast]` (fat LTO, one codegen unit), an opt-in at build time | digests equal (B4); no measurable gain (1-thread CPU, geometric mean fast/release 0.99) |
| 5bf0ba25 | O1: `SimpleSolver::amg_pressure`, off by default | results change (opt-in); see A1 and A2 |
| 007abb47 | O2: the example's option `cuda` (the existing key of ADR 0038) | results change (opt-in); see A3 and A4 |

### Measured times

R0 is at 37bf9f69 plus the example; the head is 007abb47. Each cell is the median of 5 [min, max], in seconds. The O1
and O2 columns are the opt-in path at the head. O1 is timed only on the steady SIMPLE cases it changes; O2 on C1 to C5,
C7 and C8.

| Id | 1 thread CPU s, R0 | 1 thread CPU s, head | ratio | 16 threads wall s, R0 | 16 threads wall s, head | ratio | O1 1 thread CPU s | O1 16 threads wall s | O2 16 threads wall s |
|---|---|---|---|---|---|---|---|---|---|
| C1 | 0.422 [0.328, 0.484] | 0.266 [0.266, 0.281] | 0.63 | 0.487 [0.455, 0.500] | 0.229 [0.198, 0.273] | 0.47 | 0.234 [0.219, 0.281] | 0.253 [0.211, 0.299] | 2.365 [2.249, 2.478] |
| C2 | 10.156 [9.703, 10.438] | 6.438 [6.375, 6.562] | 0.63 | 11.101 [10.912, 12.582] | 5.438 [5.289, 6.519] | 0.49 | 3.484 [3.359, 3.875] | 3.540 [3.236, 3.936] | 10.301 [9.341, 11.226] |
| C3 | 0.922 [0.828, 0.984] | 0.609 [0.547, 0.688] | 0.66 | 1.177 [1.133, 1.237] | 0.495 [0.458, 0.611] | 0.42 | 0.516 [0.469, 0.578] | 0.565 [0.544, 0.672] | 4.219 [3.670, 4.858] |
| C4 | 8.828 [8.344, 9.766] | 4.719 [4.688, 4.828] | 0.53 | 9.792 [9.321, 10.714] | 4.119 [3.887, 4.510] | 0.42 | 2.781 [2.656, 2.859] | 2.936 [2.775, 3.357] | 19.394 [18.591, 20.866] |
| C5 | 3.500 [3.312, 3.594] | 1.812 [1.766, 1.828] | 0.52 | 3.292 [3.243, 3.496] | 1.518 [1.348, 1.613] | 0.46 | 2.188 [2.141, 2.266] | 2.336 [2.203, 2.655] | 12.134 [11.999, 12.995] |
| C6 | 0.391 [0.344, 0.609] | 0.219 [0.188, 0.234] | 0.56 | 0.676 [0.673, 0.712] | 0.150 [0.123, 0.185] | 0.22 | - | - | - |
| C7 | 2.078 [1.984, 2.281] | 1.156 [1.078, 1.188] | 0.56 | 1.974 [1.905, 2.074] | 0.960 [0.862, 1.060] | 0.49 | 0.953 [0.938, 0.984] | 1.021 [0.972, 1.102] | 2.102 [2.092, 2.223] |
| C8 | 0.750 [0.594, 0.781] | 0.547 [0.516, 0.562] | 0.73 | 0.795 [0.752, 0.810] | 0.429 [0.397, 0.477] | 0.54 | - | - | 2.968 [2.792, 3.034] |
| C9 | 0.203 [0.141, 0.297] | 0.109 [0.094, 0.109] | 0.54 | 0.317 [0.307, 0.353] | 0.067 [0.061, 0.087] | 0.21 | - | - | - |
| C10 | 0.562 [0.484, 0.562] | 0.484 [0.469, 0.484] | 0.86 | 0.310 [0.295, 0.313] | 0.219 [0.204, 0.236] | 0.71 | - | - | - |
| C11 | 0.531 [0.438, 0.547] | 0.438 [0.406, 0.469] | 0.82 | 0.531 [0.501, 0.537] | 0.340 [0.288, 0.388] | 0.64 | - | - | - |
| S1 | 0.969 [0.875, 1.312] | 0.891 [0.844, 1.000] | 0.92 | 0.973 [0.894, 0.982] | 0.685 [0.683, 0.805] | 0.70 | - | - | - |
| S2 | 1.578 [1.438, 1.750] | 1.469 [1.375, 1.609] | 0.93 | 1.198 [1.173, 1.225] | 0.864 [0.826, 0.987] | 0.72 | - | - | - |
| S3 | 0.188 [0.172, 0.188] | 0.188 [0.156, 0.250] | 1.00 | 0.167 [0.164, 0.194] | 0.120 [0.108, 0.153] | 0.72 | - | - | - |
| S4 | 54.125 [50.781, 55.516] | 52.797 [52.641, 55.438] | 0.98 | 25.948 [25.297, 27.001] | 20.620 [18.690, 22.195] | 0.79 | - | - | - |
| S5 | 0.047 [0.047, 0.078] | 0.047 [0.031, 0.078] | 1.00 | 0.045 [0.043, 0.057] | 0.041 [0.034, 0.042] | 0.90 | - | - | - |
| S6 | 0.656 [0.406, 0.938] | 0.734 [0.375, 0.859] | 1.12 | 0.317 [0.306, 0.335] | 0.302 [0.260, 0.325] | 0.95 | - | - | - |

C6 and C9 already use the AMG pressure route of the periodic set-up, so O1 leaves their digests unchanged; they were
not timed with it.

### Checks

| Id | Measured | Limit | Met |
|---|---|---|---|
| B1 | `baseline_hashes` passes at 007abb47 in R2 (3 passed; 1 ignored, the same pre-existing ignore as at 37bf9f69); `git diff 37bf9f69 -- crates/rcfd-api/tests/baseline_hashes.rs` is empty | pass | yes |
| B2 | 0 differing digests of 34 at the head (R1, 1 and 16 threads); 0 of 34 after d8c59397; 0 of 17 after 0d94ea70 (1 thread only; the 16-thread pass is the head's) | 0 | yes |
| B3 | R2 on a `git archive` copy of 007abb47: rcfd-linalg 140 passed, 0 failed, 8 ignored; rcfd-fv 1172 passed, 0 failed, 568 ignored; rcfd-api 1791 passed, 0 failed, 528 ignored. The `#[ignore` attributes in the sources number 8, 567 and 507 at both 37bf9f69 and the head (a count from the source, since 37bf9f69 was not run). Changed files under `crates/*/tests`: only two added (B5 and its mutation patch). Changed golden files: 0 | pass; equal counts; 0 changed | yes |
| B4 | 0 differing of 34 in the `fast` profile; `baseline_hashes` passes in it (3 passed, 1 ignored, as in release). Deviation: the first R4 pass used another output folder, and S1 to S5 differed, because their digest covers the report files and those contain the output path. The release build in that folder gives the same digest (S1 `d6aa630d5e3e31b5` from both builds). S1 to S5 were rerun in the registered folder and are equal | 0 | yes, after a rerun |
| B5 | 0 differing kernel results (MU0 run) | 0 | yes |
| P1 | 0.631 (geometric mean over C1 to C11, 1-thread CPU) | <= 0.5 | no |
| P2 | 0.989 (S1 to S6) | <= 0.5 | no |
| P3 | best ratio 0.212 (C9), worst 0.951 (S6); C2 0.319 and C4 0.300, both with O1 | <= 0.01 | no |
| A1 | C1 1.83e-11, C4 5.04e-10 (the largest of ux, uy and p - mean). Every run stopped at the 20000-iteration cap without reaching 1e-12, so the two routes are compared at the same cap | <= 1e-8 | yes |
| A2 | 0.541 (3.484 [3.359, 3.875] over 6.438 [6.375, 6.562]) | <= 0.5 | no |
| A3 | 8.65e-12 (C1) | <= 1e-8 | yes |
| A4 | 1.894 (10.301 over 5.438). The CUDA Jacobi-CG route is slower on every timed case, from 1.9x (C2) to 10.3x (C1) | <= 0.5 | no |
| N1 | C1 with `tolerance_p = 1e-5`: 4929d0d5a28bcae7; C1: 6a25e155711fa481 | differs | yes |
| MU0 | the unmutated copy passes B5 | pass | yes |
| MU1 | caught (20 differing results). Deviation: the script that applied it removed the header line badly and the patch did not apply; it was then applied with `git apply` on the committed file, and caught | caught | yes |
| MU2 | caught (10 differing) | caught | yes |
| MU3 | caught (44 differing) | caught | yes |
| R2 | docs_site passes; fmt passes (`scripts/fmt_check.py`, because `cargo fmt` with several `-p` fails on Windows with os error 206); clippy `-D warnings` passes; `process_report.py --check` fails with 2 failures, after two fixes to the brief (the size of its reading list) (row A1 and `docs/adr/index.md`; see Deviations) | pass | all but `process_report.py --check` |

Other measured facts, which are not registered checks:

- The 16-thread wall ratios of the structural cases (0.70 to 0.95) include variation in machine load, since D2 barely
  touches their hot paths.
- R4's times and the B4 rerun ran beside R2's test builds, so they are not used as times.
- One exploratory 1-thread pass of a `-C target-cpu=native` build gave 34 of 34 equal digests at one thread, and S4
  1.23x.

### Deviations

- R1 after 0d94ea70 was a single 1-thread pass, not 1 and 16 threads; the head's full R1 covers both.
- The B4 rerun and the MU1 application, both above.
- `process_report.py --check` reads row A1 of the registered table with a wrong kind: the check text contains `|`
  characters (`max |q_O1 - q_def| / max |q_def|`) that split its cells. The registration cannot be edited, and the
  kind of A1 is "code verification", as written. The lead may list `0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md: A1`
  in `exceptions/registration-kind.txt`. The check also reports `docs/adr/index.md` as not current, a generated file that
  the lead writes.
- No proposal file. The work has no roadmap item (`Items: none` in the brief), and `roadmap_proposals.py` requires an
  existing item id (`unknown-item`). The follow-ups stand below as quoted paragraphs only.

### Size

Size (actual): partial; 1; 9; 3; 450000

(Nine heavy runs: R0 and R1, each at two thread counts; the O1 and O2 timing passes; R3; R4; R2.)

### Decision

**partial.** B1 to B5 are met, so the default path is bit-identical. The measured speed-up:

- CFD set: 1.6x in 1-thread CPU time (geometric mean), and 1.4x to 4.7x in 16-thread wall time.
- Structural set: about 1.0x in CPU time.

P1, P2, P3, A2 and A4 are missed. The cause, from the profiles: D2's gain comes from removing thread-pool overhead on
small meshes. What is left is the work of the algorithms themselves (IC-preconditioned CG in SIMPLE's pressure solve,
the supernodal Cholesky), and a bit-preserving change cannot reduce that. 100x is not reachable while the default bits
stay unchanged.

### Open questions for the maintainer

1. `[profile.fast]` gave no measurable gain (0.99). Recommendation: drop it, or keep it only as the place for a later
   `target-cpu` decision.
2. O1 as a case key (`[solver] pressure_amg = true`, which changes the schema golden): C2 1.85x, C4 1.70x, C5 0.83x
   (slower), accuracy 5e-10. Recommendation: add the key, off by default, and choose it automatically by mesh size only
   after F1.
3. The 100x plan, made of the follow-ups below. Recommendation: F6 first, so that each later step is measured on large
   meshes; then F1, then F3, before F4.

### Follow-ups toward 100x

The factors below are estimates, made as stated, not measurements.

- F1: a coupled pressure-velocity solve with algebraic multigrid for steady cases. Expected 5x to 10x on steady CFD.
  Estimate: A1's runs hit the 20000-iteration cap on a 32 x 32 cavity, so the cost lies in the segregated outer loop,
  not in the kernels. Published coupled solvers report an order of magnitude fewer outer iterations, at about twice the
  cost per iteration.
- F2: reuse the AMG hierarchy across solves and time steps. Expected 1.05x on C8. Estimate: `Amg::new` is 4.8 % of C8's
  samples.
- F3: 32-bit indices and fused sweeps for the IC0, LDU and CSR kernels (bit-preserving). Expected 1.1x to 1.2x.
  Estimate: IC0 plus matvec are 42 % of C2 and memory-bound; the index bytes fall from 8 to 4, out of 16 to 24 bytes per
  entry.
- F4: a GPU-resident solver (the matrix assembled and kept on the device, AMG or IC on the device), opt-in. Expected 5x
  to 12x on meshes above about 1 million cells, and nothing on B's meshes. Estimate: the device has about 12 times the
  host's memory bandwidth. O2 measured 1.9x to 10x slower on B, the cost being transfers and Jacobi CG.
- F5: modified Newton (the factorisation reused across iterations) for nonlinear structural cases, opt-in. Expected up
  to 1.8x on S4. Estimate: the Cholesky is 48 % of S4.
- F6: a benchmark set of larger meshes (100k to 1M cells) to measure parallel scaling. It is needed before any 100x
  claim, since at B's sizes 16 threads give 1.2x over one.

Together, F1, F3 and F4 multiply to about 30x to 140x, and only on large steady cases. On B's small cases the estimate
stays below 10x.

### For the lead: roadmap entries

> No item. ADR 0943, 2026-11-30, partial: default path bit-identical (34 of 34 digests, baseline_hashes, B5); CFD 1.6x 1-thread CPU and 1.4x to 4.7x 16-thread wall, structural about 1.0x; 100x missed; opt-in AMG pressure (O1) 1.85x on C2 at 5e-10, CUDA (O2) slower.

> Follow-up: title "Coupled pressure-velocity steady solver with AMG, opt-in"; deps []; acceptance "C2 and C4 of ADR 0943 run to 1e-8 with a 1-thread CPU time at most 0.2 of the SIMPLE default's, fields within 1e-6 of the default's converged fields; further limits handed to its registration".

> Follow-up: title "Reuse of the AMG hierarchy across solves"; deps []; acceptance "C8 of ADR 0943 with its digest unchanged and its 1-thread CPU time at most 0.97 of the head of ADR 0943".

> Follow-up: title "32-bit sparse indices and fused IC0 and LDU kernels, bit-preserving"; deps []; acceptance "the 34 digests of ADR 0943 unchanged, C2's 1-thread CPU time at most 0.9 of the head of ADR 0943".

> Follow-up: title "GPU-resident pressure solve for large meshes, opt-in"; deps ["new:large-mesh-bench"]; acceptance "a steady case of 1M cells at most 0.2 of the 16-thread CPU wall time, fields within 1e-8 of the CPU route; further limits handed to its registration".

> Follow-up: title "Modified Newton for nonlinear structural solves, opt-in"; deps []; acceptance "S4 of ADR 0943 at most 0.6 of the head's 1-thread CPU time, displacements within 1e-8 relative of the default".

> Follow-up (key large-mesh-bench): title "Large-mesh benchmark set for parallel scaling"; deps []; acceptance "three cases of 100k to 1M cells, with digests and 1, 4 and 16-thread times recorded at 37bf9f69 and at the head of ADR 0943".

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, drop the build profile fast (c936e65f, before the merge); question 2, no case key for O1 for now; question 3, the 100x plan starts with the large-mesh benchmark set. The study is entered as F-1128 (partial) and its follow-ups as F-1129 to F-1134. Row A1's misread kind is listed in `docs/process/exceptions/registration-kind.txt`.

Merged at 635a1bd1.
