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
