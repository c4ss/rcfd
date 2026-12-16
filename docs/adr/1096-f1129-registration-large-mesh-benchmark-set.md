# ADR 1096: F-1129 registration: a large-mesh benchmark set of three cases, its digests and its 1, 4 and 16-thread times

Status: **REGISTERED 2026-12-16, written before any code of F-1129 and before any run of its checks.** Before this text
nothing of the work was written, compiled or run: the files under "What was read" were read, and `git` was asked for
the history of named files and commits (below). Results go in addenda at the end; nothing above them is changed after a
run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1129-large-mesh-benchmark-set.md` ([the brief](briefs/f1129-large-mesh-benchmark-set.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1129-large-mesh-benchmark-set`,
made by the lead at 2b3dff120 (`2b3dff120f7bd3f5b51092c941a99e1c56836205`), the commit that adds the brief. Worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1129-large-mesh-benchmark-set`, scratch folder
`E:/projects/cfd/w49i-work/f1129-large-mesh-benchmark-set-scratch` (written `$S` below), every target directory in it.

## The item

F-1129, "Large-mesh benchmark set for parallel scaling", todo, a follow-up of F-1128
([ADR 0943](0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md)). Its acceptance, read
from `docs/roadmap.json` with a script: "Every limit not stated here is registered in the ADR before the run. Three cases
of 100k to 1M cells, with digests and 1, 4 and 16-thread times recorded at 37bf9f69 and at the head of ADR 0943; the set
is the base for every speed-up claim above the 17 cases of ADR 0943." Its clauses:

- **a1** three cases of 100 000 to 1 000 000 cells;
- **a2** the digest of each, at 1, 4 and 16 threads, recorded at 37bf9f69 and at the head of ADR 0943; the brief adds
  the digests at the head of this work;
- **a3** the 1, 4 and 16-thread times of each recorded at 37bf9f69 and at the head of ADR 0943;
- **a4** the set is the base of later speed-up claims: it is committed with a driver that runs it unchanged, and its
  base times are in this ADR.

The fixed commits:

- `<B37>` = 37bf9f69 (`37bf9f690e5f8df850ac5f410aa2f4a6b68a8e88`), ADR 0943's base, plus the example and the case files
  of this work copied in (the example does not exist there; ADR 0943's R0 was "37bf9f69 plus the example" in the same
  way);
- `<B43>` = 635a1bd1 (`635a1bd1101749ae3b9a16fcb87df9468d61cdb2`), the merge of ADR 0943 into main, its head as the
  brief names it, plus the same files;
- `<base>` = 2b3dff120, this branch's base, against which every file-diff check is taken;
- `<H>` the commit that adds the example, the case files and the test; the head of this work is `<H>` or a later commit
  that changes only ADR 1096 and the proposal file.

## What was read

In this conversation: AGENTS.md, the rules (version 6) and the brief, in full; ADR 0943 in full; its example
`crates/rcfd-api/examples/speed_bench.rs` in full; its driver `scripts/speed_bench.py` in full; its bench file
`bench/speed/c2_cavity128_simple.toml`; `example-projects/wind-tunnel/cases/cylinder-re100.toml`; the tolerance table
`docs/process/tolerances.md` (its table, lines 13 to 24); `crates/rcfd-api/src/sim.rs` lines 780 to 1030 at `<base>`
(the generators `cavity_2d`, `cylinder_ogrid`, `box_3d` and the others) and the lines of `run`, `field` and `flux` at
37bf9f69 (`git show`); the patch names of `box_mesh` (`BOX_NAMES` in `crates/rcfd-mesh/src/gen.rs`: `xmin` to `zmax`)
and a `box_3d` flow case (`crates/rcfd-api/tests/wall_pressure_case_f358.rs` lines 50 to 90); the pressure and momentum
controls of the steady engine at 37bf9f69 (`crates/rcfd-fv/src/simple.rs` lines 210 to 222: momentum BiCGStab to a
relative 1e-3 within 200 iterations, pressure CG to a relative 1e-3 within 2000); the folders that the case hash tables
walk (`crates/rcfd-api/tests/case_hashes_w48u.rs` lines 1 to 90, `w48v_case_hashes.rs` lines 1 to 50: `cases/`, the
example projects, every crate's `tests/fixtures/` and the TOML blocks of `docs/`; `bench/` is not among them);
`scripts/process_report.py` lines 500 to 570 (the lint of a registration); the workspace lint table of `Cargo.toml`.

`git` facts, read and not run as checks: `git diff --stat 37bf9f69 635a1bd1 -- crates/rcfd-api/tests/baseline_hashes.rs`
and the same from 635a1bd1 to `<base>` are empty; between 635a1bd1 and `<base>` main changed 23 files under the solver
crates' `src` (5208 lines added, 53 removed), among them `crates/rcfd-api/src/sim.rs` (112 lines) and
`crates/rcfd-core/src/settings.rs`. The API the example needs (`Case::parse_toml_in`, `Simulation::new`, `run`, `field`,
`flux`) exists at 37bf9f69 with the signatures `speed_bench.rs` uses.

## Design

### The set

Three cases, each a scaled copy of a case of ADR 0943's set, chosen so that each later follow-up of F-1128 has its large
counterpart: L1 of C2 (the coupled solver F-1130 and the 32-bit indices F-1132 name C2), L2 of C8 (the AMG reuse F-1131
names C8), and L3 a steady case of one million cells (the GPU-resident solve of ADR 0943's follow-ups names "a steady
case of 1M cells"). They cover the two pressure routes of the default path: CG with DIC in the steady engine (L1, L3)
and the aggregation AMG of the transient engines above 2000 cells (L2), and both 2D and 3D meshes.

| Id | Simulation | Generator and size | Cells | Steps N | Copied from |
|---|---|---|---|---|---|
| L1 | lid-driven cavity Re 100, SIMPLE, linear upwind | `cavity_2d`, `nx = ny = 400` | 160 000 | 15 iterations | `bench/speed/c2_cavity128_simple.toml` (C2) with `nx = ny = 400`, without its `[output]` and `[reports]` |
| L2 | cylinder Re 100, PISO, linear upwind | `cylinder_ogrid`, `nx = 512`, `ny = 384`, `r_in = 0.5`, `r_out = 15`, `grading = 100`, `depth = 0.1` | 196 608 | 16 steps | `example-projects/wind-tunnel/cases/cylinder-re100.toml` (C8) with the mesh 8 times finer in each direction and `dt = 0.0078125` (C8's 0.0625 over 8), without its `[output]` and `[reports]` |
| L3 | lid-driven cube Re 100, SIMPLE, linear upwind | `box_3d`, `nx = ny = nz = 100`, `lx = ly = lz = 1` | 1 000 000 | 3 iterations | C2's physics and solver block; the lid is the patch `ymax` with velocity (1, 0, 0), the other five patches no-slip walls |

The case files go in a new folder `bench/large/` (`l1_cavity400_simple.toml`, `l2_cylinder512_piso.toml`,
`l3_cube100_simple.toml`), which no case or mesh hash table walks. The output and report blocks are left out so that
each run measures the solver alone; nothing else of the copied cases changes. L2's time step keeps C8's Courant number:
every cell size of the O-grid falls by about 8 (both counts times 8, the same grading and radii), so `dt` is divided by
8 (`U dt / dx` unchanged), a power of two as C8's is.

**The step counts, derived so that one run fits the machine.** From ADR 0943's R0 times at 37bf9f69 (1 thread, CPU,
median), the arithmetic done before any run:

- L1: C2 took 10.156 s for 100 iterations of 16 384 cells, 6.2 microseconds per cell and iteration. ADR 0943's profile of
  C2 puts the pressure solve (`Ic0` and the LDU matvec) at about 45 % of it, 2.8 microseconds. The iterations of
  IC-preconditioned CG to a fixed relative tolerance grow as the inverse of the cell size in 2D (the condition number
  grows as `h^-2`, the iteration count as its square root), by 400/128 = 3.1 here, so the pressure part becomes 8.7
  and the rest stays 3.4: 12.1 microseconds, 1.94 s per iteration on 160 000 cells, **29 s for 15 iterations**.
- L2: C8 took 0.750 s for 40 steps of 3072 cells, 6.1 microseconds per cell and step, set-up and process start
  included. The AMG iterations grow slowly with the mesh; with 1.6 times for that and for the cache misses of a larger
  working set, 10 microseconds, 2.0 s per step on 196 608 cells, **31 s for 16 steps**.
- L3: per cell and iteration, a hexahedral cell has 6 faces against 4 (assembly times 1.5) and three momentum
  equations against two (times 1.5), so C2's non-pressure 3.4 microseconds become 7.7; the pressure CG iterations follow
  the inverse cell size, 100 against 128 (times 0.8), at 7 against 5 entries per row (times 1.4), so 2.8 becomes 3.1;
  with 1.5 times for a working set far above the caches, 16 microseconds, 16 s per iteration on 10^6 cells, 48 s for
  3 iterations, and about 4 s for building the mesh and geometry: **52 s**.

The 4 and 16-thread runs are shorter. Five runs per case, build and thread count: about 560 s at `<B37>` and 375 s at
`<B43>` with one thread (ADR 0943's head took 0.63 of R0's CFD time), with 4 threads about 0.4 and with 16 threads
about 0.3 of these, about **27 minutes** in all; 40 minutes is planned.

Memory of L3, from the sizes: 1 000 000 cells and 3 030 000 faces; about ten 8-byte values per face for the geometry
(240 MB), face-node lists (100 MB), about 25 values per cell for the fields and gradients (200 MB), three to four LDU
matrices (56 MB each), the CSR copy and its ILU factor for BiCGStab (7 million entries, about 120 MB each), the Krylov
vectors: about 1.3 GB, at most 3 GB with the allocator's overhead. The machine has about 48 GB of free commit memory now.

### The example

A new example `crates/rcfd-api/examples/large_mesh_bench.rs`, of the form of `speed_bench.rs` and with its command
line, so that `scripts/speed_bench.py` runs it unchanged: `large_mesh_bench list` prints `l1 l2 l3`;
`large_mesh_bench <id> [out_dir]` reads the case file of `<id>` from the repository root (`CARGO_MANIFEST_DIR/../..`),
`Case::parse_toml_in`, `Simulation::new`, `Simulation::run(N)` with the step count of the table, and prints one line of
JSON with the id, the steps run, the digest D, the set-up seconds and the run seconds (`std::time::Instant`). `out_dir`
is accepted and not used; any other argument is refused. The digest D is ADR 0943's for a flow case: FNV-1a 64 over, for
each of the fields `ux, uy, uz, p, T, k, omega, epsilon, nut` that `Simulation::field` returns, the bytes of its name and
the little-endian bytes of `f64::to_bits` of its values, then of `Simulation::flux()`, then of the step count as a
little-endian `u64`. The example uses no API that 37bf9f69 lacks, so the same file builds at `<B37>`, `<B43>` and the
head. Its set table, its digest and its run function are `pub`, so that the test includes the file as a module
(`#[path]`) and checks the code that the timing runs use.

No library file changes. No golden, hash table or existing test changes.

### The test

`crates/rcfd-api/tests/large_mesh_bench_f1129.rs` (header: ADR 1096, F-1129), the example included as a module:

- `set_is_three_cases_of_100k_to_1m_cells` (T1);
- `digest_is_fnv1a_of_fields_flux_and_steps` (T2): L1's file with `nx = ny = 16`, 2 iterations, through the example's
  run function; the digest equals FNV-1a written again in the test over the fields, the flux and the step count of a
  second simulation of the same text run for 2 iterations;
- `digest_sees_one_more_step_and_another_input` (T3, the negative control N1).

## Checks

Runs, each once, in release, `CARGO_BUILD_JOBS=3`, every target directory in `$S`:

- **R0, builds** (beforehand; not a measurement): `git archive 37bf9f69 | tar -x -C $S/b37` and `git archive 635a1bd1 |
  tar -x -C $S/b43`, then into each `git archive <H> crates/rcfd-api/examples/large_mesh_bench.rs bench/large | tar -x`,
  then in each `cargo build -p rcfd-api --release --example large_mesh_bench` with `CARGO_TARGET_DIR=$S/t37` and
  `$S/t43`; the head's in the worktree with `CARGO_TARGET_DIR=$S/thead`.
- **R1, the head's digests** (not a measurement): `python scripts/speed_bench.py --exe
  $S/thead/release/examples/large_mesh_bench.exe --threads <t> --repeat 1 --out $S/r1/head_t<t>.json` for `<t>` = 1, 4,
  16. Its times are not used. A set-up refused here (a parse error, a refusal of the builder, a panic) is a defect of
  the set-up: it is corrected by an amendment committed before any run of R3, from the refusal alone.
- **R2, the checks of rule 7** in the worktree: `cargo test -p rcfd-api --release --test large_mesh_bench_f1129`,
  `--test baseline_hashes`, `--test case_hashes_w48u`, `--test w48v_case_hashes`, `cargo test -p rcfd-api --release
  --lib`, `cargo test -p rcfd-cli --release --test docs_site`, `cargo fmt -p rcfd-api --check`, `cargo clippy -p
  rcfd-api --all-targets -- -D warnings`, `python scripts/roadmap_proposals.py check --start 1184`, and last `python
  scripts/process_report.py --check`.
- **R3, the timing run** (heavy; it waits for the lead, the brief's step 3): with the machine quiet (no `cargo` or
  `rustc` process and the processor load, `Get-CimInstance Win32_Processor` `LoadPercentage`, read and stated
  beforehand), in this order, `<B37>` and `<B43>` back to back at each thread count:

      for t in 1 4 16:
        python scripts/speed_bench.py --exe $S/t37/release/examples/large_mesh_bench.exe --threads t --repeat 5 --out $S/r3/b37_t<t>.json
        python scripts/speed_bench.py --exe $S/t43/release/examples/large_mesh_bench.exe --threads t --repeat 5 --out $S/r3/b43_t<t>.json

  `--threads t` sets `RAYON_NUM_THREADS=t` (16 is set, not left to the default, so the base does not depend on the
  machine's count). The statistic is ADR 0943's: per case, build and thread count, the median and the minimum and
  maximum of the five runs, of the run time inside the process (`run_s`) and of the process CPU time (`cpu_s`, user
  plus kernel); the set-up time (`setup_s`) and the process wall time are recorded beside them.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | a1: T1 `set_is_three_cases_of_100k_to_1m_cells` in `crates/rcfd-api/tests/large_mesh_bench_f1129.rs` (R2): the example's set is exactly `l1`, `l2`, `l3`; each case file parses and `Simulation::new` builds it; the cell count (the length of the field `p`) is 160000, 196608 and 1000000, each within 100000 to 1000000; the step counts are 15, 16 and 3 | pass | the acceptance of F-1129 ("three cases of 100k to 1M cells"); this registration's table of the set | pass | 1 | code verification |
| K2 | a2: the digest D of each case at 1, 4 and 16 threads at `<B37>` and `<B43>` (R3) and at the head (R1), 27 cells; at `<B37>` and `<B43>` the five runs of a cell give one digest | 27 of 27 recorded, one digest per cell | the acceptance of F-1129 ("with digests ... recorded at 37bf9f69 and at the head of ADR 0943"); the brief (the digests at the head) | 27 | 1 | unchanged default output |
| K3 | a3: R3 gives, for each case and thread count at `<B37>` and `<B43>`, five runs without error and their median, minimum and maximum of `run_s` and `cpu_s` | 18 of 18 cells with 5 runs | the acceptance of F-1129 ("1, 4 and 16-thread times recorded") | 18 | 1 | unchanged default output |
| K4 | a4 and the brief's "one run fits the machine": the process wall time of every single run of R3 | `<= 120 s` | tolerance table, "Run time or memory, as a budget" (a stated budget in seconds); rule 7 (a run over about two minutes is a heavy record) | 52 s (L3, 1 thread, `<B37>`) | 2.3 | unchanged default output |
| K5 | T2 `digest_is_fnv1a_of_fields_flux_and_steps` (R2): the example's digest equals FNV-1a over the same bytes, written again in the test | equal | tolerance table, "Bit-identity of default output" (equal hash) | equal | 1 | code verification |
| N1 | T3 `digest_sees_one_more_step_and_another_input` (R2): the digest of the 16 x 16 cavity after 2 iterations differs from that after 3, and from that with `nu = 0.02` in place of 0.01 | both differ | K2's row (a digest that cannot see a change is not a check) | differ | 1 | code verification |
| D1 | `baseline_hashes` passes at the head (R2) and `git diff 2b3dff120 HEAD -- crates/rcfd-api/tests/baseline_hashes.rs` is empty | pass; empty | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| D2 | `git diff --name-status 2b3dff120 HEAD` at the head: every line an added file (`A`), each in the list of owned files below | 0 modified or deleted; 0 outside the list | rule 3; the brief's list of owned files | 0 | 1 | unchanged default output |
| D3 | `case_hashes_w48u` and `w48v_case_hashes` pass at the head (R2) | pass | rule 3; the brief (keep out of the folders the hash tables walk) | pass | 1 | unchanged default output |
| X1 | within each of `<B37>`, `<B43>` and the head, the digest of each case is the same at 1, 4 and 16 threads | 0 differing | tolerance table, "Bit-identity of default output"; ADR 0943 B2 and B5 (results independent of the thread count) | 0 | 1 | unchanged default output |
| X2 | the digest of each case and thread count at `<B37>` equals that at `<B43>` | 0 differing | ADR 0943 B2 (its default path bit-identical to 37bf9f69) | 0 | 1 | unchanged default output |
| X3 | the digest of each case and thread count at the head equals that at `<B43>` | 0 differing | rule 3 (`baseline_hashes.rs` unchanged from 635a1bd1 to 2b3dff120) | 0 | 1 | unchanged default output |

The owned files of D2: `docs/adr/1096-f1129-registration-large-mesh-benchmark-set.md`,
`crates/rcfd-api/examples/large_mesh_bench.rs`, `bench/large/l1_cavity400_simple.toml`,
`bench/large/l2_cylinder512_piso.toml`, `bench/large/l3_cube100_simple.toml`,
`crates/rcfd-api/tests/large_mesh_bench_f1129.rs`, `crates/rcfd-api/tests/large_mesh_bench_f1129.mutation.patch`,
`docs/roadmap/proposals/1096-F-1129.json`.

X1 to X3 compare commits that no code of this work is on: the example only reads what the library computes. They are
recorded with their outcome, and a difference is reported as a finding (with the case, the commits and the two digests);
they do not decide F-1129 (below). Derived quantities, recorded and not checks: per case and thread count the ratio of
the `<B43>` median to the `<B37>` median, and per build the 1-thread median over the 4 and 16-thread medians (the
parallel speed-up the item is named for).

## Negative controls and planned mutations

N1 above. Mutations, applied one at a time to a `git archive <H> | tar -x` copy in `$S/mut` by exact text replacement
(each old text checked to occur once), each run once with `cargo test -p rcfd-api --release --test
large_mesh_bench_f1129` (target `$S/tmut`); MU0, the copy without a mutation, runs first and must pass:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | the example's digest leaves out the step count | T2 (K5) |
| MU2 | `bench/large/l3_cube100_simple.toml` with `nz = 99` | T1 (K1) |
| MU3 | the example's step count of `l2` 16 becomes 17 | T1 (K1) |
| MU4 | the example's digest leaves out the flux | T2 (K5) |

MU1 is committed as `crates/rcfd-api/tests/large_mesh_bench_f1129.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test large_mesh_bench_f1129`. A mutant
that does not compile is not a run and is reported.

## Size

Size (agent): done; 0; 6; 0; 120000

(Expected done: the acceptance asks for records, and their checks are within reach. No further registration expected.
Heavy runs on the shared machine: the three release builds of R0, the mutation copy's build, R1 and R3. No question for
the maintainer expected. Bytes read: about 120000.)

## Decision rule

- **done**: K1 to K5, N1 and D1 to D3 met in their registered runs with no amendment, MU0 passing and MU1 to MU4 each
  caught.
- **partial**: otherwise: any of K1 to K5, N1, D1 to D3 missed, not run or met only after an amendment, or a mutation not
  caught. A miss is recorded with its number and its cause (rule 2).
- X1 to X3 do not enter the rule: they are findings about the commits compared. A difference is reported, and if it
  bears on the set's use as a base, it is put to the maintainer as an open question.

## What is not covered

- Speed-up limits: the acceptance asks for the base times, not for a speed-up; the ratios `<B43>` over `<B37>` are
  recorded, not checked.
- Memory: the peak memory of a run is not measured (the driver reads CPU time only); the estimate above stands for it.
- The opt-ins of ADR 0943 (O1, O2) on the large set, the solid cases, and runs at the head of the later follow-ups: each
  later claim measures them against this base.
- Timing at the head of this work: its library is main's, not a base the acceptance names; its digests are recorded (R1).

## Addendum 1: results (2026-12-16)

Model: Claude Opus 5.5 (`claude-opus-5-5`). Rules: `docs/process/agent-rules.md`, version 6. Commits: 44171ea9a (this
registration, alone), ae883f4e1 (`<H>`: the example, the three case files, the test and its mutation patch), and the
commit of this addendum and the proposal file. No amendment was written: R1 found no refused set-up.

### The runs

- R0: the example built without warnings at `<B37>` and `<B43>` (`git archive` copies with the files of ae883f4e1), and
  at the head; each `list` prints `l1 l2 l3`.
- R1 (the head, once per thread count, times not used): every case built and ran.
- R2: below.
- R3: on the lead's word to start, 15:07:14 to 15:28:53, the six driver runs in the registered order, each once, all
  exiting 0. The machine was not quiet, and the lead said so: one other agent's single-threaded test
  (`coupled_steady_f1130`, pid 14420, about one core of 16) and the maintainer's own programs were running; no `rustc`.
  Processor load (`LoadPercentage`) before: 33, 38, 25, 20 %, with one `cargo` process of the other agent; during the
  16-thread part (15:21:33, this run's own threads included): 88, 69, 83, 46 %; after (15:28:58): 28, 30, 37, 22 %. A
  sample every 30 s through R3 read 8 % to 100 % (median about 48 %). The times below are measurements on this shared
  machine, not on a quiet one.

### The digests (K2, X1 to X3)

One digest per case at every build and thread count. Each of the five runs of every R3 cell gave the same value:

| Case | Digest at `<B37>`, `<B43>` and the head, at 1, 4 and 16 threads |
|---|---|
| L1 | `55395195cb5a7303` |
| L2 | `007cc333ed9869d3` |
| L3 | `7d5336325385940c` |

### The times (K3)

Median of five [minimum, maximum], seconds. `run_s` is the run inside the process; CPU is the process's user plus kernel
time; set-up is the median of `setup_s` (parse and build).

| Case | Build | Threads | run s | CPU s | set-up s |
|---|---|---|---|---|---|
| L1 | 37bf9f69 | 1 | 16.984 [16.895, 17.204] | 18.359 [18.312, 18.641] | 1.251 |
| L1 | 37bf9f69 | 4 | 15.566 [15.201, 15.701] | 21.016 [19.594, 22.062] | 1.294 |
| L1 | 37bf9f69 | 16 | 15.583 [15.393, 15.712] | 37.422 [35.750, 42.906] | 1.237 |
| L1 | 635a1bd1 | 1 | 15.323 [15.073, 15.427] | 16.453 [16.203, 16.594] | 1.238 |
| L1 | 635a1bd1 | 4 | 14.511 [14.436, 14.955] | 19.625 [19.188, 20.672] | 1.206 |
| L1 | 635a1bd1 | 16 | 15.682 [15.082, 21.360] | 38.578 [35.609, 43.094] | 1.286 |
| L2 | 37bf9f69 | 1 | 11.821 [11.721, 12.195] | 13.359 [13.234, 13.656] | 1.530 |
| L2 | 37bf9f69 | 4 | 9.731 [9.461, 10.963] | 14.891 [14.109, 16.578] | 1.556 |
| L2 | 37bf9f69 | 16 | 9.612 [9.516, 9.803] | 23.828 [23.641, 25.281] | 1.478 |
| L2 | 635a1bd1 | 1 | 9.642 [9.441, 10.278] | 11.141 [10.891, 11.891] | 1.510 |
| L2 | 635a1bd1 | 4 | 8.291 [8.130, 8.402] | 13.031 [12.531, 13.688] | 1.502 |
| L2 | 635a1bd1 | 16 | 8.967 [8.450, 17.699] | 24.328 [22.828, 28.688] | 1.622 |
| L3 | 37bf9f69 | 1 | 9.072 [9.067, 9.203] | 14.953 [14.844, 15.078] | 5.848 |
| L3 | 37bf9f69 | 4 | 8.000 [7.746, 8.144] | 16.109 [15.422, 16.281] | 6.090 |
| L3 | 37bf9f69 | 16 | 7.712 [7.614, 7.831] | 21.781 [20.250, 23.016] | 5.551 |
| L3 | 635a1bd1 | 1 | 7.971 [7.921, 8.446] | 13.578 [13.391, 14.266] | 5.589 |
| L3 | 635a1bd1 | 4 | 7.112 [7.075, 7.586] | 14.906 [14.641, 16.406] | 5.677 |
| L3 | 635a1bd1 | 16 | 7.149 [6.973, 11.103] | 20.703 [18.781, 29.547] | 6.001 |

Derived quantities (registered as recorded, not checked):

- 635a1bd1 over 37bf9f69, median `run_s` at 1, 4 and 16 threads: L1 0.902, 0.932, 1.006; L2 0.816, 0.852, 0.933; L3
  0.879, 0.889, 0.927. The 1-thread CPU ratios are 0.896, 0.834 and 0.908. ADR 0943's gain on the small cases (0.53 to
  0.86 in 1-thread CPU) shrinks on these meshes, as its profile led one to expect: the pool overhead it removed is a
  small share here.
- Parallel speed-up, median `run_s` at 1 thread over that at 4 and 16 threads: at 37bf9f69, L1 1.09x and 1.09x, L2 1.21x
  and 1.23x, L3 1.13x and 1.18x; at 635a1bd1, L1 1.06x and 0.98x, L2 1.16x and 1.08x, L3 1.12x and 1.12x. On meshes of
  160 000 to 1 000 000 cells, 16 threads give at most 1.23x over one. This is the item's headline. It was not
  profiled here. The code read for ADR 0943 holds one reading, not a diagnosis: the hot kernels of these paths (the
  serial scatter of `LduMatrix::matvec`, the `Ic0` and `Ilu0` triangular sweeps) are serial, and the parallel vector
  kernels do little work by comparison. The 16-thread CPU time is about twice the 1-thread one, which is the spin of
  idle workers.
- The estimates of the registration were high. L1 took 17 s against 29 s, L2 12 s against 31 s, and L3 9 s of run plus
  6 s of set-up against 52 s. The cost per cell and iteration is below the scaling from C2 and C8, so the step counts
  are smaller than the machine allows.

### Checks

| Id | Measured | Limit | Met |
|---|---|---|---|
| K1 | T1 passes (R2: 3 passed, 0 failed); cells 160000, 196608, 1000000; steps 15, 16, 3 | pass | yes |
| K2 | 27 of 27 cells recorded (18 from R3, 9 from R1), one digest per cell | 27, one each | yes |
| K3 | 18 of 18 cells with 5 runs, 0 errors | 18 with 5 | yes |
| K4 | longest single run: process wall 23.37 s (L1, 635a1bd1, 16 threads) | `<= 120 s` | yes |
| K5 | T2 passes | equal | yes |
| N1 | T3 passes (both digests differ) | differ | yes |
| D1 | `baseline_hashes`: 3 passed, 0 failed, 1 ignored (an ignore already on main); its diff against 2b3dff120 empty | pass; empty | yes |
| D2 | `git diff --name-status 2b3dff120 HEAD`: 8 lines, each `A` and in the owned list (shown in the conversation at the final commit) | 0; 0 | yes |
| D3 | `case_hashes_w48u`: 1 passed. `w48v_case_hashes`: exit 0 with 0 run, 1 ignored | pass | yes, with the deviation below |
| X1 | 0 differing (9 case-build pairs) | 0 | yes |
| X2 | 0 differing of 9 | 0 | yes |
| X3 | 0 differing of 9 | 0 | yes |
| MU0 | the unmutated copy passes (3 passed) | pass | yes |
| MU1 | caught by T2 (`digest_is_fnv1a_of_fields_flux_and_steps` failed) | caught | yes |
| MU2 | caught by T1 | caught | yes |
| MU3 | caught by T1 | caught | yes |
| MU4 | caught by T2 | caught | yes |

R2, besides the rows: `cargo test -p rcfd-api --release --lib` 161 passed, 0 failed, 5 ignored; `cargo clippy -p rcfd-api
--all-targets -- -D warnings` passes. The committed patch applies (`git apply --check`). The results of docs_site,
`roadmap_proposals.py check` and `process_report.py --check` are run on this commit and given in the report.

### Deviations

- `cargo fmt -p rcfd-api --check` did not run: Windows refused its command line (os error 206), as in ADR 0943.
  `python scripts/fmt_check.py rcfd-api`, the repository's batched form of the same check, passes on 343 files.
- D3 named `w48v_case_hashes`, whose only test is an ignored print tool of ADR 0156 with no assertion: its command passes
  and checks nothing. D3 rests on `case_hashes_w48u` alone. The choice was the registration's error; it was not rerun
  with `--ignored`, which would print hashes and compare nothing.
- R3 ran on a machine under load (above), on the lead's word.
- The `docs_site` run made before the registration's commit (the brief asks for its links to be checked) is an extra
  run, not a registered one.

### Size

Size (actual): done; 0; 6; 0; 130000

(Six heavy runs: the builds of `<B37>`, `<B43>`, the head and the mutation copy, R1 and R3.)

### Decision

**done** by the registered rule. K1 to K5, N1 and D1 to D3 are met in their registered runs, with no amendment, and MU1
to MU4 are caught. The set is three cases of 160 000, 196 608 and 1 000 000 cells. Its digests are recorded at
37bf9f69, at 635a1bd1 and at the head, and they agree across all three and across 1, 4 and 16 threads. Its times at 1,
4 and 16 threads are recorded at both bases. Measured on this set, 16 threads give at most 1.23x over one thread.

### Open questions for the maintainer

None of scope. The follow-up below is a proposal for the lead.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1096, 2026-12-16, done: three cases of 160k, 197k and 1M cells (`large_mesh_bench`, `bench/large/`) with digests equal at 37bf9f69, 635a1bd1 and the head at 1, 4 and 16 threads, and five-run times at both bases; 16 threads give at most 1.23x over one thread on them.

> Follow-up: title "Parallel scaling of the default pressure and momentum kernels on the large-mesh set"; deps ["F-1129"]; acceptance "L1 to L3 of ADR 1096 at 16 threads with a median run time at most 0.5 of the same commit's 1-thread median, digests unchanged or the change an opt-in; further limits handed to its registration".
