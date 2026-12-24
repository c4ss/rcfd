# Brief: F-1185, parallel scaling of the default pressure and momentum kernels

From the lead, 2026-12-24, for [ADR 1473](../1473-f1185-registration-parallel-kernels-with-the-bits-of-one-thread.md).

Size (lead): partial; 0; 0; 0; 67284

The lead gave this work in a message, summed up here by the agent. The Size (lead) line is the agent's, its last value the sum of the reading list, added with the results.

- Acceptance (`docs/roadmap.json`): "Every limit not stated here is registered in the ADR before the run. L1 to L3 of ADR 1096 at 16 threads with a median run time at most 0.5 of the same commit's 1-thread median, digests unchanged or the change an opt-in; further limits handed to its registration."
- Read ADR 1096 and the work already done (branches `f1185-*`); take over what is good.
- `run_serial` counts rows, so coarse levels with millions of terms run on one thread: decide by work.
- Look at the parts a fan sector spends its time in: hierarchy, sparse products, prolongator, cycles, turbulence, assembly. A table of each part's scaling at 1, 2 and 4 threads before the code is written.
- Results must not depend on the number of threads: the same bits at 1, 2, 3, 4 and 16, shown by a test.
- Hosted runners have 4 threads: develop there and register a 4-thread limit. The 16-thread row needs the maintainer's machine quiet: one script of at most about 15 minutes, prepared and reported as ready. Until it has run the item is partial.
- New branch `f1185-parallel-kernels`, new worktree, from lead-batch20-1223. At most 2 build jobs and 2 test threads on this machine. Gate branches of its own, deleted afterwards.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1096-f1129-registration-large-mesh-benchmark-set.md 29132
- docs/adr/1467-f1376-registration-a-fan-sectors-steady-iteration-costs-less.md 19135
