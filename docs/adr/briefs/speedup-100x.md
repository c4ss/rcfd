# Brief: make rcfd's simulations 100x faster (the maintainer's target), default results bit-identical

Branch: speedup-100x
Items: none
ADR: 0943
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-11-30
Size (lead): partial; 1; 6; 3; 18607

This file was written by the agent, not the lead: the lead issued the work as a prompt with no brief file on main, and the
registration (ADR 0943) cites a brief by path. The task below is the prompt's text, shortened only where it repeats the
rules. The Size (lead) line copies the agent's own size of ADR 0943, as the lead gave none, except its last value, which is
the sum of the reading list.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 12991
- docs/ROADMAP.md 3918 (lines 1 to 41 only: the priority statement at its head)

## Task

Goal: make rcfd's simulations 100x faster. Work only in the worktree `E:/projects/cfd/rcfd/.claude/worktrees/speedup-100x`
on branch `speedup-100x` (based on main 37bf9f69). 100x is the maintainer's target. Report honestly what factor is reached
on each simulation; never claim a speed-up that was not measured. Use ADR number 0943 for the registration.

Hard constraints:

- Default results stay bit-identical. `baseline_hashes` and every golden stay unchanged, and are never re-recorded. Every
  existing test passes, and none is ignored, skipped or loosened. This rules out changes that reorder floating-point sums
  on the default path (non-deterministic parallel reductions, fast-math, FMA contraction the code does not already do)
  unless the result bits are shown unchanged.
- Opt-ins are allowed. A faster path that changes results is allowed only as an opt-in: off by default, with its own
  accuracy check against the default path, registered in advance with a limit (rule 15).
- Clean-room. Algorithms come from published literature or first principles, read in this conversation; never vendor
  documentation or code.
- Repository discipline. Never push or merge. Plain commit messages: no trailers, no Co-Authored-By. End only the
  processes you started, and never kill cargo. CARGO_BUILD_JOBS=8. Use
  CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\speedup-100x-scratch\target and scratch files in
  E:/projects/cfd/w49i-work/speedup-100x-scratch.
- Avoid busy files: the MCP server crate, crates/rcfd-io, the sliding and region code
  (crates/rcfd-api/src/sim/sliding.rs and friends), and the rcfd-fem shell and layup code. Another agent on branch
  prune-dead-code is deleting dead code; do not depend on code that has no callers.

Process:

1. Benchmark set: the shipped example cases, flow-solver milestones (cavity, backward-facing step, flat plate, a turbulent
   case, a transient case, a rotating or sliding case), and structural cases (a large static solve, a modal analysis, a
   nonlinear transient). Record wall time, CPU time and, where possible, instruction counts; repeat runs, report the
   median and spread, and prefer instruction counts or single-thread CPU time for the before/after comparison.
2. Profile with the tools available on Windows and find where the time goes.
3. Register before any code: the benchmark set, the measures, the bit-identity checks (`baseline_hashes`, the goldens and
   the full test suite of each crate touched) and, for each opt-in, its accuracy limit.
4. Bit-preserving speed-ups first (allocation and cloning, caching geometry and matrix structure, data layout, sparse
   pattern builds, I/O and logging in the time loop, release profile settings shown not to change bits, parallel loops
   whose results do not depend on thread count), the bits shown unchanged after each.
5. Then opt-in algorithmic speed-ups as separate commits, each with its accuracy check against the default path
   (preconditioners or multigrid settings, the GPU crate, mixed precision, larger stable time steps). Larger changes go in
   the ADR as proposed roadmap items with acceptance texts.
6. Run the registered checks once: the full test suite of every crate touched on a `git archive HEAD | tar -m -x` copy, in
   the background; `cargo test -p rcfd-cli --release --test docs_site` and `python scripts/process_report.py --check`.

Report: the speed-up per benchmark, before and after, default path and opt-in path separately, with the spread; where the
time went; each commit and its effect; the bit-identity evidence; the opt-ins with their measured accuracy; proposed
follow-up items for the rest of the way to 100x, each with an expected factor and how it was estimated; the head sha.
