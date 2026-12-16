# ADR 1099: F-1132 registration: owner-run IC0 and LDU kernels with 32-bit indices, bit-preserving

Status: **REGISTERED 2026-12-16, written before any code of F-1132 and before any run of its checks.** Before this text
nothing of the work was written, compiled or run, except the release build of the benchmark example of ADR 0943 at two
fixed commits of main (007abb47 and 2b3dff120), started in the scratch folder as the brief asks ("built in your scratch
folder beforehand"); no check was run with them. Results go in addenda at the end; nothing above them is changed after a
run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1132-u32-indices-fused-kernels.md` ([the brief](briefs/f1132-u32-indices-fused-kernels.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1132-u32-indices-fused-kernels`
at 2b3dff120 (the brief's commit, the base of this work), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1132-u32-indices-fused-kernels`, scratch folder
`E:/projects/cfd/w49i-work/f1132-u32-indices-fused-kernels-scratch`, target directories in that folder.

Size (agent): partial; 0; 8; 1; 120000

(Expected partial: the bit-identity rows are expected to hold, but the speed clause K3 is estimated at 0.91 against a
limit of 0.9, see "Arithmetic beforehand". No further registration. Heavy runs: six digest passes (three builds at 1 and
16 threads), the timing run K3, `baseline_hashes`. One question for the maintainer (the scope of the 32-bit storage).
About 120 000 bytes read.)

## The item

F-1132, "32-bit sparse indices and fused IC0 and LDU kernels, bit-preserving", a follow-up (F3) of ADR 0943
([ADR 0943](0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md)). Its acceptance, read from
`docs/roadmap.json` with a script: "Every limit not stated here is registered in the ADR before the run. The 34 digests of
ADR 0943 unchanged, C2's 1-thread CPU time at most 0.9 of the head of ADR 0943." The head of ADR 0943 is 007abb47 (its
addendum 1: "the head is 007abb47"). The brief adds: the order of every floating-point operation is kept, and the
registration says how each fused kernel is shown to give the bits of what it replaces; a matrix too large for 32-bit
indices is refused or kept on the wide path, never truncated; the AMG is left alone but for the index type; public
signatures are kept where possible and every changed one is listed in the report.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0943 (in full); `docs/process/tolerances.md` rows
"Bit-identity of default output" and "Run time or memory, as a budget"; the F-1132 and F-1128 entries of
`docs/roadmap.json` (by a script). Code: `crates/rcfd-linalg/src/matrix.rs` (in full), `precond.rs` lines 1 to 330 (the
preconditioners `Identity`, `Jacobi`, `Ic0`, `Ilu0`, `Chebyshev`), `solvers.rs` lines 1 to 200 (`LinearOperator`, `cg`,
`bicgstab`), `crates/rcfd-fv/src/fvmatrix.rs` (in full), `crates/rcfd-fv/src/pressure.rs` lines 460 to 520 (the pressure
solve calls `FvMatrix::solve` on the default CPU path without AMG, and `solve_amg_with` with it),
`scripts/speed_bench.py` (in full), `crates/rcfd-api/examples/speed_bench.rs` lines 1 to 65 and 211 to 230 (the benchmark
list, the digest, the paths taken from `CARGO_MANIFEST_DIR`), `scripts/process_report.py` lines 520 to 575 (the lint of a
registration). By `grep`: every use of `Ic0`, of `cg(` and of `.matvec(` under `crates/` outside tests, and every
construction `LduAddressing {` (in `rcfd-fv/src/geometry.rs`, two test files of `rcfd-fv` and the tests of
`rcfd-linalg`). `git diff --stat 007abb47 2b3dff120` over `crates/rcfd-linalg` and `crates/rcfd-fv/src` (only
`region_dof.rs` and `sliding_periodic.rs` of `rcfd-fv` changed, neither on C2's path), and over the benchmark's input
files (none changed).

No published source is needed: the kernels compute the same operations as the code of the base, and the argument that
their bits are equal is from first principles (below). DIC itself is the existing code; nothing of it is new.

## Arithmetic beforehand (not a result)

C2 (the 128 x 128 cavity, SIMPLE, 16 384 cells, 32 512 internal faces) spends, by ADR 0943's profile after its D2a,
26.6 % of its 1-thread samples in `Ic0::apply`, 15.1 % in the LDU matvec, 4.1 % in `Ilu0`. The pressure solve is
`FvMatrix::solve`, CG on the `LduMatrix` with `Ic0`, both built at every call.

Per face and per application, the base streams: in `Ic0::apply` 24 bytes in the forward sweep (`lower`, `upper` as
`usize`, the factor) and 24 in the backward sweep, 48 in all; in `LduMatrix::matvec` 32 bytes (two `usize` indices, two
coefficients). The data of one 128 x 128 matrix, about 1.5 MB, sits in the second- and third-level caches, so the time is
set less by memory bandwidth than by the chain of dependent loads and stores through the vector: face `(l, l+1)` writes
`z[l+1]`, which the next owner reads at once. The design below cuts both: 32-bit neighbour indices and one owner index per
run of faces (about 14 bytes per face for the sweep, 22 for the matvec) and the owner's value held in a register across
its run, so a run makes one load and, in the backward sweep and the matvec, one store of the owner's entry instead of one
per face.

Estimate, from these counts and not from any run: the two kernels 20 to 25 % faster, so C2's 1-thread CPU time about
0.42 x 0.22 = 9 % less, a ratio of about 0.91 against 007abb47 (whose linear algebra is that of the base, by the diff
above). The limit 0.9 is the acceptance's; the estimate is just above it, so the expected outcome is partial.

## Design

Two kernels in `crates/rcfd-linalg`, each with the face order of the base kept exactly.

**Owner runs.** A private structure `OwnerRuns` of `matrix.rs`, built from an `LduAddressing`: the faces `0..nf` split
into maximal runs of consecutive faces with the same owner `lower[f]`, stored as the owner and the end face of each run
(`u32`) and the neighbour `upper[f]` of each face (`u32`). The face order is not changed: a run is a range of consecutive
face numbers, so faces that are not sorted by owner give shorter runs and nothing else. It is built only if

- every index converts to `u32` by `u32::try_from` (cells, and run ends up to `nf`), and
- no face has `lower[f] == upper[f]` (the addressing's documented invariant is `lower[f] < upper[f]`; a face with equal
  ends would break the register argument below).

Otherwise it is not built (`None`), and the kernels take the face loop of the base, unchanged, with its `usize` indices:
the wide path. No index is ever cast with `as` to a narrower type, so nothing is truncated.

**K-a, the LDU operator.** A new public type `FusedLdu<'a>` of `matrix.rs`: `FusedLdu::new(&LduMatrix)` borrows the matrix
and builds its `OwnerRuns`; it implements `LinearOperator`. Its `apply(x, y)` first sets `y[i] = diag[i] * x[i]` for every
`i` (as the base), then for each run with owner `l`: `xl = x[l]`, `yl = y[l]`, and for each face `k` of the run in
increasing order, `yl += upper[k] * x[nb[k]]` then `y[nb[k]] += lower[k] * xl`; after the run, `y[l] = yl`. Without runs
it calls `LduMatrix::matvec`.

**K-b, the IC0 sweeps.** `Ic0` keeps its public signature (`Ic0::new(&LduMatrix)`, `Preconditioner::apply`); its private
storage becomes the two factor arrays of the base (`fwd`, `bwd`, the same expressions) and either `OwnerRuns` or the two
`usize` index arrays of the base. `apply`: `z[i] = r_d[i] * r[i]` for every `i` (as the base); forward sweep, for each run
in increasing order: `zl = z[l]`, then for each face `k` in increasing order `z[nb[k]] -= fwd[k] * zl`; backward sweep,
for each run in decreasing order: `zl = z[l]`, then for each face `k` of the run in decreasing order
`zl -= bwd[k] * z[nb[k]]`, and after the run `z[l] = zl`. Without runs, the base's face loops.

**Why the bits are those of the base** (first principles). The base's loops make, per face in a fixed order, one
multiply and one add or subtract into one entry of the output, reading one or two entries. A floating-point result
depends only on the operands and the operations applied to each entry, in their order; operations on different entries do
not affect each other. In a run of owner `l`, every face has `nb[k] != l` (enforced at build), so:

1. no operation of the run writes `x[l]` (`x` is not written at all) or, in the forward sweep, `z[l]`: the value read
   once at the start of the run is the value the base reads at each face;
2. in the backward sweep and the matvec, the only writes to entry `l` within the run are the owner's own updates, and the
   base makes them in the same order with the same operands; holding the partial result in a register and storing it at
   the end gives the same value, since no operation of the run reads entry `l` from memory in between;
3. every other entry `nb[k]` receives the same operations as in the base, in face order, because the faces are visited
   in the base's order (increasing in the matvec and the forward sweep, decreasing in the backward sweep: the runs in
   reverse order and the faces of each run in reverse order give exactly the reversed face order).

Rust neither contracts a multiply and an add into a fused operation nor reassociates floating-point arithmetic without an
explicit call, and the expressions are written as in the base (`yl += a * b`, `z -= a * b`), so the same instructions
compute the same values. This is checked bit for bit (K5), not assumed.

**Callers.** `FvMatrix::solve` and `FvMatrix::solve_amg_with` (`crates/rcfd-fv/src/fvmatrix.rs`) pass
`&FusedLdu::new(&self.a)` to `cg` in place of `&self.a`. Nothing else outside `rcfd-linalg` changes: the public index
arrays of `LduAddressing` and `CsrMatrix` stay `Vec<usize>`, so no reader of them, the AMG included, changes (the brief:
keep the public signatures where possible; F-1130 and F-1131 work on the same crate at the same time). Public signatures
changed: none. Public items added: `FusedLdu` (with `new` and its `LinearOperator` impl), re-exported from the crate root.

## Checks

Runs, each once, in release, with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=3`:

- **R-build**: `build_base.sh` of the scratch folder builds `cargo build -p rcfd-api --release --example speed_bench` from
  `git archive <commit>` extracted into the one path `<scratch>/src`, for 007abb47, 2b3dff120 and the head, and copies the
  executable to `<scratch>/exe/speed_bench_<commit>.exe` (one source path, because the solid benchmarks' digests cover
  report files that contain paths).
- **R-digest** (heavy, six passes, no time read): in `<scratch>`, for each of the three executables, `python
  <worktree>/scripts/speed_bench.py --exe exe/speed_bench_<commit>.exe --threads 1 --repeat 1 --out d_<commit>_t1.json
  --work work` and the same with `--threads default --out d_<commit>_t16.json`: 17 benchmarks at 1 and 16 threads, 34
  digests per executable.
- **R-time** (heavy, waits for the lead, below).
- **R-tests**: `cargo test -p rcfd-linalg --release --test fused_ldu_ic0_bits_adr1099`; `cargo test -p rcfd-linalg
  --release --lib`; `cargo test -p rcfd-fv --release --lib`; the named existing files `cargo test -p rcfd-linalg --release
  --test speedup_bits_adr0943`, `cargo test -p rcfd-fv --release --test amg_default_fluid_adr0743 --test reorder`;
  `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-cli --release --test docs_site`;
  `cargo fmt -p rcfd-linalg -p rcfd-fv --check` (or `python scripts/fmt_check.py` if several `-p` fail on Windows, as in
  ADR 0943); `cargo clippy -p rcfd-linalg -p rcfd-fv --all-targets -- -D warnings`; `python scripts/roadmap_proposals.py
  check --start 1184`; `python scripts/process_report.py --check`.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | Acceptance, the digests: R-digest's 34 digests of the head equal those of 007abb47 (the head of ADR 0943), benchmark by benchmark at 1 and at 16 threads | 0 differing of 34 | acceptance of F-1132; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| K2 | R-digest's 34 digests of the head equal those of the base 2b3dff120 | 0 differing of 34 | rule 3; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| K3 | Acceptance, the time: C2's median 1-thread process CPU time over 5 runs at the head, divided by the same at 007abb47 (R-time) | at most 0.9 | acceptance of F-1132 | 0.91 | 0.99 | unchanged default output |
| K4 | `baseline_hashes` passes at the head, and `git diff 2b3dff120 HEAD -- crates/rcfd-api/tests/baseline_hashes.rs` is empty | pass, file unchanged | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| K5 | The new test file `crates/rcfd-linalg/tests/fused_ldu_ic0_bits_adr1099.rs`: `fused_ldu_matches_ldu_matvec_bits` (`FusedLdu::apply` against `LduMatrix::matvec`, which is unchanged), `ic0_matches_base_sweeps_bits` (`Ic0::apply` against the code of `Ic0` at 2b3dff120 written out in the test) and `cg_route_matches_base_bits` (`cg` with `FusedLdu` and `Ic0` against `cg` with the `LduMatrix` and the test's base `Ic0`: every entry of `x` and the `SolveStats`), on the matrices M1 to M5 below | 0 differing bits | the brief (the order of every floating-point operation kept); tolerance table, "Bit-identity of default output" | 0 | 1 | code verification |
| K6 | Unit tests of `rcfd-linalg` (`--lib`): `owner_runs_refuse_wide_indices` (a face with neighbour `2^32` gives no runs, one with `2^32 - 1` gives runs), `owner_runs_refuse_self_faces` (a face with equal ends gives no runs) and `fused_ldu_wide_path_matches_matvec_bits` (a matrix with a face of equal ends, which takes the wide path, gives the bits of `LduMatrix::matvec`; `Ic0` likewise against its base loops) | pass, exact | the brief (refused or wide, never truncated); rule 3 | pass | 1 | code verification |
| K7 | Existing tests and goldens: `git diff --stat 2b3dff120 HEAD -- crates/*/tests` shows only added files, no golden file changed; R-tests' `--lib` suites of `rcfd-linalg` and `rcfd-fv` and the named files `speedup_bits_adr0943`, `amg_default_fluid_adr0743`, `reorder` pass | pass; 0 changed | rule 3; rule 7 | pass | 1 | unchanged default output |
| N1 | Negative control in K5's file, `negative_control_face_order_changes_bits`: the base matvec and the base forward IC0 sweep, run with the face order reversed, differ from the forward order in at least one bit on M3 | differs | K5 (a comparison that cannot see a reordering is not a check) | differs | 1 | code verification |

The matrices of K5: M1 one cell, no face; M2 a chain of 7 cells; M3 a 40 x 30 grid; M4 a 12 x 10 x 9 grid with its cells
renumbered by a fixed permutation and the faces sorted by owner then neighbour (runs of one to three faces); M5 the faces
of M4 in a fixed shuffled order (owner below neighbour, not sorted: short runs, the order kept). Coefficients from a fixed
linear congruential sequence; for `Ic0` and `cg`, symmetric with a diagonal larger than the row's absolute off-diagonal
sum; for `FusedLdu`, also a non-symmetric set. Right-hand sides and vectors from the same sequence.

**R-time (K3), the timing run, made once after the lead's word.** The executables of 007abb47 and of the head are built
beforehand by R-build. The machine is checked first: the load of the processor and the processes `cargo`, `rustc` and
`speed_bench` running, written in the addendum. Then, in `<scratch>`, back to back:

1. `python <worktree>/scripts/speed_bench.py --exe exe/speed_bench_007abb47.exe --threads 1 --repeat 5 --out t_007abb47.json --work work c2`
2. `python <worktree>/scripts/speed_bench.py --exe exe/speed_bench_<head>.exe --threads 1 --repeat 5 --out t_head.json --work work c2`

The statistic is ADR 0943's: the median of the five values of `cpu_s` (user plus kernel CPU of the process, read with
`GetProcessTimes`), with the minimum and maximum beside it. K3 is the head's median over the base's. About 3 minutes.

## Negative controls and planned mutations

N1 above. Mutations, each applied alone to a `git archive` copy of the head in the scratch folder by exact text
replacement (each old text checked to occur once), each run once against the test that must catch it; MU0, the copy
without a mutation, runs first and must pass K5 and K6. A mutant that does not compile is not a run and is reported.

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | `FusedLdu::apply`: the faces of a run visited in decreasing order | K5 |
| MU2 | `Ic0::apply`: the backward sweep visits the faces of a run in increasing order | K5 |
| MU3 | `OwnerRuns`: the neighbour index converted with `as u32` in place of `u32::try_from` | K6 |
| MU4 | `OwnerRuns`: the refusal of a face with equal ends removed | K6 |

MU1 is committed as `crates/rcfd-linalg/tests/fused_ldu_ic0_bits_adr1099.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-linalg --target-dir target/mutation --test fused_ldu_ic0_bits_adr1099`.

## Decision rule

- **done**: K1 to K7 and N1 met in their registered runs with no amendment, and MU1 to MU4 each caught by its registered
  check.
- **partial**: otherwise, with the defaults bit-identical (K1, K2, K4, K7 met): a missed or unrun K3, a missed K5, K6 or
  N1, an amendment, or a mutation not caught. A miss is recorded with its number and its diagnosed cause (rule 2).
- **todo**: a default bit changed (K1, K2 or K4 missed) and not traced to a cause outside this work; a commit that changes
  a default bit is reverted before the report, and the work is reported without it.

## What is not covered

- The CSR kernels (`CsrMatrix::matvec`, `Ilu0`, used by the non-symmetric momentum solves) keep `usize` indices: the
  item's title names IC0 and LDU, and ADR 0943's estimate F3 included CSR. Proposed as a question below.
- The public storage `LduAddressing::{lower, upper}` and `CsrMatrix::{row_ptr, col}` stays `Vec<usize>`; the 32-bit
  indices live in the kernels' private structure, built per solve (one pass over the faces, about the cost of one matvec).
- Reuse of the runs across solves (the addressing is shared): not done; it would need state on the shared addressing.
- Times at 16 threads and on any benchmark but C2: not registered (the acceptance names C2 at 1 thread).

## Open questions for the maintainer

1. Scope of the 32-bit storage. Options: (a) as registered, 32-bit indices inside the IC0 and LDU kernels only, the
   public arrays unchanged; (b) a follow-up item giving the CSR kernels (`CsrMatrix::matvec`, `Ilu0`) the same private
   32-bit structure, bit-preserving, measured on C2 and C4; (c) change the public index arrays to `u32` across the
   workspace, which edits every reader, the AMG and the FEM code included. Recommendation: (a) now and (b) as a follow-up
   if K3 misses, since (c) touches files other agents own and changes public signatures for little more gain.

## Addendum 1: results (2026-12-16)

Model: Claude Opus 5.5 (`claude-opus-5-5`). Rules: `docs/process/agent-rules.md`, version 6. Code head 70389a1e4 (the
kernels, the test file and the committed mutation); 8fea87416 re-wraps lines of the test file only (rustfmt).

### Commits

| Commit | Content |
|---|---|
| ebe6ecab9 | this registration, alone |
| 868066b98 | `OwnerRuns`, `FusedLdu`, the owner-run sweeps of `Ic0`, the two calls in `fvmatrix.rs`, the test file of K5 and N1, the unit tests of K6 |
| 70389a1e4 | the committed mutation MU1 |
| 8fea87416 | rustfmt of the test file (whitespace) |

### Checks

| Id | Measured | Limit | Met |
|---|---|---|---|
| K1 | 0 of 34 digests differ between 70389a1e4 and 007abb47 (17 benchmarks at 1 and 16 threads); C1 6a25e155711fa481, the value ADR 0943 printed | 0 | yes |
| K2 | 0 of 34 differ between 70389a1e4 and 2b3dff120 | 0 | yes |
| K3 | C2, 1 thread, median CPU of 5: 007abb47 5.328 s [5.125, 5.641], head 5.609 s [5.406, 5.828]; ratio 1.053. Digest 4b2a0072b51edd75 in both | at most 0.9 | no |
| K4 | `baseline_hashes`: 3 passed, 1 ignored (the existing ignore of `rotating_channel_matches_pre_adr0005_hash`); the file unchanged against 2b3dff120 | pass | yes |
| K5 | 0 differing bits: matvec on M1 to M5 with three coefficient sets, `Ic0` on M1 to M5, the CG route on M1 to M5 (1, 1, 11, 12, 13 iterations; `x` and the statistics) | 0 | yes |
| K6 | `owner_runs_refuse_wide_indices`, `owner_runs_refuse_self_faces`, `fused_ldu_wide_path_matches_matvec_bits` pass | pass | yes |
| K7 | under `crates/*/tests` only the two new files added; no golden changed; `rcfd-linalg --lib` 23 passed, 1 ignored; `rcfd-fv --lib` 116 passed, 6 ignored; `speedup_bits_adr0943` 2 passed; `amg_default_fluid_adr0743` 2 passed, 6 ignored; `reorder` 3 passed | pass | yes |
| N1 | on M3 the reversed face order changes 504 entries of the matvec and 1197 of the forward sweep | differs | yes |
| MU0 | the unmutated copy passes K5 (4) and K6 (7) | pass | yes |
| MU1 | caught by K5 (`fused_ldu_matches_ldu_matvec_bits`, `cg_route_matches_base_bits`), applied with `git apply` from the committed patch | caught | yes |
| MU2 | caught by K5 (`ic0_matches_base_sweeps_bits`, `cg_route_matches_base_bits`) | caught | yes |
| MU3 | caught by K6 (`owner_runs_refuse_wide_indices`) | caught | yes |
| MU4 | caught by K6 (`owner_runs_refuse_self_faces`, `fused_ldu_wide_path_matches_matvec_bits`) | caught | yes |

Rule 7: clippy `-p rcfd-linalg -p rcfd-fv --all-targets -D warnings` passes; `docs_site` 2 passed; `cargo fmt --check`
first failed on the new test file (three line wraps), was applied (8fea87416) and then passed.

### The timing run and the machine

Made once, on the lead's word, at 14:46:32 to 14:47:30 UTC, the base and the head back to back. Before it the processor
load read 76 % and one `cargo` process not started by this work was running (pid 50028); after it the load read 57 %.
The lead had reported no compiler and a load of about 19 % shortly before. The run was not repeated.

### Diagnosis of the miss (K3)

The head was 5 % slower, not faster, and the spreads overlap little (base max 5.641, head min 5.406). Not diagnosed by a
profile (none was registered or run). Causes that the run cannot separate:

1. the load of the machine, which changed between the two halves (a compile was running);
2. the kernels' set-up: every pressure solve builds `OwnerRuns` twice (once in `Ic0::new`, once in `FusedLdu::new`), a
   pass over the faces each, against the few CG iterations of a SIMPLE pressure solve at `tol_rel` (the CG of M3 took
   11 iterations); the saving per iteration was estimated, not measured, and may be below this cost;
3. the estimate's premise: the sweeps are bound by the chain of dependent updates through the vector, which the owner
   runs shorten only within a run of one or two faces on a 2D grid.

A follow-up under rule 13 would profile C2 at both commits on a quiet machine and measure the set-up apart from the
sweeps; it is proposed, not made.

### Deviations

- R-digest: the registered command spelled the executable `exe/speed_bench_<commit>.exe`; on Windows that relative path
  with a forward slash did not start the process (`FileNotFoundError` at the first `list` call), and no benchmark ran and
  no digest was written. The same six passes were run with the same relative path written `exe\speed_bench_<commit>.exe`,
  and K3 likewise. Recorded as a deviation, not an amendment: no check, limit, input or set-up changed.
- The head's executable was built from 70389a1e4; the later commit changes whitespace of a test file only.
- fmt as above.

### Size

Size (actual): partial; 0; 8; 1; 125000

(Heavy runs: six digest passes, K3, `baseline_hashes`.)

### Decision

**partial.** The defaults are bit-identical (K1, K2, K4, K7), the kernels give the bits of the base (K5, K6, N1) and the
four mutations are caught, but the speed clause K3 is missed (1.053 against 0.9).

Public signatures changed: none. Public item added: `rcfd_linalg::FusedLdu` (`new`, `matrix`, `matvec`, the
`LinearOperator` impl). Shared solver file changed: `crates/rcfd-fv/src/fvmatrix.rs`, `FvMatrix::solve` and
`FvMatrix::solve_amg_with` (lines 5, 66 to 67 and 84 of the head).

### Open questions for the maintainer

1. As registered: the scope of the 32-bit storage, options (a), (b), (c). Recommendation now: (a) kept, no (b) until the
   follow-up below shows where C2's time goes, since the owner-run kernels did not speed C2 up.
2. Whether to keep the owner-run kernels on the default path although K3 missed. Options: (a) keep them (bit-identical,
   tested); (b) revert the two calls in `fvmatrix.rs` and keep the type for the follow-up; (c) revert the work.
   Recommendation: (b), because a change of the default path that brings no measured gain should not stay on it.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1099, 2026-12-16, partial: owner-run IC0 and LDU kernels with 32-bit indices, bit-identical (34 of 34 digests against 007abb47 and 2b3dff120, baseline_hashes, kernel bits on five matrices, four mutations caught), but C2's 1-thread CPU 1.053 of the head of ADR 0943 against 0.9, on a loaded machine.

> Gap: C2's 1-thread CPU time at most 0.9 of 007abb47 is missed: ADR 1099 measured 1.053 (5.609 s against 5.328 s, median of 5, one run on a loaded machine). Not diagnosed: machine load, the per-solve build of the owner runs, or sweeps bound by dependent updates. Needs a profile of C2 at both commits on a quiet machine and a registered follow-up under F-1132 (rule 13).

## Sources read (2026-12-16)

| citation | status | where | finding |
|---|---|---|---|
| The words "reads entry `l` from memory" in the design (the third clause of "Why the bits are those of the base"): a load from the computer's memory, not a citation; the ADR cites no source from memory, its argument is from first principles | not a source | none | agrees: nothing is taken from a source |

## Amendment 1 (2026-12-16): the default path back to the LDU product of before

Written and committed before the code it covers. The lead's word of 2026-12-16 takes the two recommendations of addendum
1 on the maintainer's standing instruction of 2026-11-26 (take the recommended option): question 1 option (a), the 32-bit
storage stays inside the kernels; question 2 option (b), the two calls of `crates/rcfd-fv/src/fvmatrix.rs` go back to
`cg(&self.a, ...)` (lines 5, 66 to 67 and 84 of 8fea87416), so that the file equals that of 2b3dff120. `FusedLdu`, its
tests and the committed mutation stay.

**The default path and `Ic0`.** `Ic0` keeps the owner-run sweeps inside `Ic0::apply` (its storage is private), and
`FvMatrix::solve` calls `Ic0::new` on every symmetric solve. So after this amendment the default path still runs new code
in the IC0 sweeps, with the bits of before (K1, K2, K5). Whether that should go back too is the same question as
question 2, asked of `Ic0` rather than of the LDU product: the lead's word covers the calls of `fvmatrix.rs` only, so
`Ic0` is not changed here, and it is listed as an open question below.

Checks, each run once at the commit that carries out this amendment, with `CARGO_BUILD_JOBS=2`:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | `git diff 2b3dff120 -- crates/rcfd-fv/src/fvmatrix.rs` is empty | empty | the lead's word of 2026-12-16 (option (b)) | empty | 1 | unchanged default output |
| A2 | K5 (`cargo test -p rcfd-linalg --release --test fused_ldu_ic0_bits_adr1099`) and K6 (`cargo test -p rcfd-linalg --release --lib matrix::tests::`) pass | pass, 0 differing bits | the brief; tolerance table, "Bit-identity of default output" | pass | 1 | code verification |
| A3 | `cargo test -p rcfd-api --release --test baseline_hashes` passes | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| A4 | `cargo fmt -p rcfd-linalg -p rcfd-fv --check` and `cargo clippy -p rcfd-linalg -p rcfd-fv --all-targets -- -D warnings` pass | pass | rule 7 | pass | 1 | code verification |

The decision of addendum 1 (partial) stands; this amendment changes no limit of K1 to K7.

### Open question for the maintainer (from amendment 1)

3. `Ic0`'s owner-run sweeps stay on the default path (bit-identical, no measured gain). Options: (a) keep them; (b) give
   `Ic0` back its face loops of 2b3dff120 and keep `OwnerRuns` for `FusedLdu` only. Recommendation: (b), for the reason
   of question 2: a change of the default path with no measured gain should not stay on it.

## Addendum 2: results of amendment 1 (2026-12-16)

The code of amendment 1 is fb7fab374 (`crates/rcfd-fv/src/fvmatrix.rs` checked out from 2b3dff120); the amendment itself
is 8ba63f17a, committed before it. Each check run once, `CARGO_BUILD_JOBS=2`.

| Id | Measured | Limit | Met |
|---|---|---|---|
| A1 | `git diff 2b3dff120 -- crates/rcfd-fv/src/fvmatrix.rs`: 0 bytes | empty | yes |
| A2 | K5: 4 passed; K6 (`matrix::tests::`): 7 passed, the three tests of K6 among them | pass | yes |
| A3 | `baseline_hashes`: 3 passed, 1 ignored (the existing ignore) | pass | yes |
| A4 | fmt check passes; clippy `-D warnings` passes | pass | yes |

Public signatures changed: none. Public item added: `rcfd_linalg::FusedLdu`, which no caller outside its tests uses now.
Shared solver files changed against 2b3dff120: none (`fvmatrix.rs` is as at 2b3dff120; `Ic0` in `precond.rs` keeps the
owner-run sweeps, bit-identical, open question 3). The decision stays **partial** (K3 missed).

### For the lead: roadmap entries (replace those of addendum 1)

> Status: partial.

> Note: ADR 1099, 2026-12-16, partial: owner-run IC0 and LDU kernels with 32-bit indices, bit-identical (34 of 34 digests, baseline_hashes, kernel bits on five matrices, four mutations caught), but C2's 1-thread CPU 1.053 of the head of ADR 0943 against 0.9; by amendment 1 the FvMatrix solves use the LDU product of before again, FusedLdu kept unused.

> Gap: C2's 1-thread CPU time at most 0.9 of 007abb47 is missed: ADR 1099 measured 1.053 (one run, loaded machine) and its LDU kernel was taken off the default path. Next: a profile of C2 at 007abb47 and at the head on a quiet machine, registered under F-1132 (rule 13), before any further kernel change; Ic0's owner-run sweeps stay on the default path pending question 3.

## Amendment 2 (2026-12-16): `Ic0` back to its face loops of before

Written and committed before the code it covers. The lead's word of 2026-12-16 takes question 3 at option (b), the
recommendation, on the maintainer's standing instruction of 2026-11-26: `Ic0` in `crates/rcfd-linalg/src/precond.rs`
gets back its face loops of 2b3dff120, and the owner runs serve `FusedLdu` only. The whole file is checked out from
2b3dff120; `FusedLdu` and `OwnerRuns` live in `matrix.rs` and need no line of `precond.rs`. After this, no file of the
default path differs from 2b3dff120 (`fvmatrix.rs` by amendment 1, `precond.rs` here); `matrix.rs`, `solvers.rs` and
`lib.rs` differ only by the unused `FusedLdu`, `OwnerRuns` and their tests.

**The tests.** No test is removed or changed. The tests that touch `Ic0` compare it with the sweeps of 2b3dff120 written
out in the test (`ic0_matches_base_sweeps_bits`, the `Ic0` half of `fused_ldu_wide_path_matches_matvec_bits`) or use it
beside `FusedLdu` (`cg_route_matches_base_bits`); with the code of before they still hold and still guard `Ic0`'s bits, so
they stay. The planned mutation MU2 (on `Ic0`'s owner-run backward sweep) no longer has code to act on; it was not
committed, and it is not run again. The committed mutation MU1 is on `FusedLdu` in `matrix.rs`, which this amendment does
not touch.

Checks, each run once at the commit that carries out this amendment, with `CARGO_BUILD_JOBS=2`:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A5 | `git diff 2b3dff120 -- crates/rcfd-linalg/src/precond.rs` is empty | empty | the lead's word of 2026-12-16 (question 3, option (b)) | empty | 1 | unchanged default output |
| A6 | K5 (`--test fused_ldu_ic0_bits_adr1099`), K6 and the rest of `cargo test -p rcfd-linalg --release --lib` pass, no test file changed | pass | the brief; rule 7 | pass | 1 | code verification |
| A7 | the committed patch `fused_ldu_ic0_bits_adr1099.mutation.patch` applies (`git apply` on a `git archive` copy of the head) and K5 fails with it | applies, fails | rule 16 | caught | 1 | code verification |
| A8 | `cargo test -p rcfd-api --release --test baseline_hashes` passes | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| A9 | `cargo fmt -p rcfd-linalg -p rcfd-fv --check` and `cargo clippy -p rcfd-linalg -p rcfd-fv --all-targets -- -D warnings` pass | pass | rule 7 | pass | 1 | code verification |

The decision stays partial (K3 missed); no limit of K1 to K7 changes.

## Addendum 3: results of amendment 2 (2026-12-16)

The code of amendment 2 is 02fb9de88 (`precond.rs` checked out from 2b3dff120); the amendment is 936707150, committed
before it. Each check run once, `CARGO_BUILD_JOBS=2`.

| Id | Measured | Limit | Met |
|---|---|---|---|
| A5 | `git diff 2b3dff120 -- crates/rcfd-linalg/src/precond.rs`: 0 bytes | empty | yes |
| A6 | K5: 4 passed; `rcfd-linalg --lib`: 23 passed, 1 ignored, the three tests of K6 among them; no test file changed | pass | yes |
| A7 | the committed patch applies with `git apply` on a `git archive` copy of 02fb9de88; K5 then fails (`fused_ldu_matches_ldu_matvec_bits`, `cg_route_matches_base_bits`) | applies, fails | yes |
| A8 | `baseline_hashes`: 3 passed, 1 ignored (the existing ignore) | pass | yes |
| A9 | fmt check passes; clippy `-D warnings` passes | pass | yes |

Against 2b3dff120 the branch now changes no file of the default path: `fvmatrix.rs` and `precond.rs` are as they were;
`matrix.rs`, `solvers.rs` and `lib.rs` add only `FusedLdu`, `OwnerRuns` and their unit tests, which no solver calls. Public
signatures changed: none. The decision stays **partial** (K3 missed).

### For the lead: roadmap entries (replace those of addenda 1 and 2)

> Status: partial.

> Note: ADR 1099, 2026-12-16, partial: owner-run IC0 and LDU kernels with 32-bit indices were bit-identical (34 of 34 digests, baseline_hashes, kernel bits on five matrices, four mutations caught) but C2's 1-thread CPU was 1.053 of the head of ADR 0943 against 0.9; by amendments 1 and 2 the default path is that of 2b3dff120 again, FusedLdu kept unused.

> Gap: C2's 1-thread CPU time at most 0.9 of 007abb47 is missed: ADR 1099's owner-run kernels measured 1.053 (one run, loaded machine) and were taken off the default path. Next: a profile of C2 at 007abb47 on a quiet machine, registered under F-1132 (rule 13), to find where its time goes before any further kernel change.
