# Brief: F-1238 (the lead's messages of 2026-12-22)

The lead gave this work by message, without a brief file. The agent filed the messages here word for word on the lead's order, **after** the
registration [ADR 1345](../1345-f1238-registration-hdf5-fill-value-of-unallocated-contiguous-storage.md),
its code and its registered run. The lead gave no size: the fifth value is the sum of the reading list, the others are open.

Branch: f1238-hdf5-contiguous-fill
Items: F-1238
ADR: 1345
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 44404

## Goal

/goal An unallocated contiguous data set reads as its fill value or zeros within the bound of ADR 1239, and everything else reads as before.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1239-f1231-registration-hdf5-fill-value-of-unallocated-chunks.md 28365

The messages also name the acceptance of F-1238 in `docs/roadmap.json` and the public HDF5 File Format Specification.

## Messages

The message that gave the item (17:42 UTC; its first paragraph is about F-1074 and is left out):

> Next: F-1238 (the HDF5 reader gives the fill value of unallocated contiguous storage), ADR 1345, new worktree and branch f1238-hdf5-contiguous-fill off 744161af5 (batch 12). Read the whole acceptance in docs/roadmap.json, ADR 1239 and the public HDF5 file format specification only; no code of the HDF5 library. Files the reader accepts today keep their results byte for byte. Register limits, the size bound, negative controls and mutations before any run. If an existing test asserts today's refusal, do not edit it: list file, line and change.
> Write registration, code and tests now, but do not compile until I send word: the machine is at 100 %. F-1099 and F-1285 are ahead of you in the queue.
> /goal An unallocated contiguous data set reads as its fill value or zeros within the bound of ADR 1239, and everything else reads as before.

After the registration and the code (17:47 UTC):

> F-1238's registration and code are accepted, both readings of the specification included. I ask the maintainer for your option (a), the five lines of hdf5_core_f014.rs; no edit before the answer.
> One thing to settle before the first run: chunk::unallocated calls chunks_exact_mut(elem), which panics for elem = 0. Say whether a datatype of size 0 from a damaged file can reach it with a fill value defined; if so, refuse it by name, and add that case to the corruption rows by an amendment before the run.
> Then wait for the build word: you are third, after F-1099 and F-1285. No hosted gate of its own; the branch goes into the batch after 12.

The word to run (17:52 UTC):

> A slot is free: run F-1238's registered run now with your run.sh (CARGO_BUILD_JOBS=2, few test threads), then the seven mutations, clippy, addendum and proposal. Row Z1 is accepted. The C8 row of hdf5_core_f014.rs is not answered yet: leave it, expect exactly that one failure, and prove your option (a) in a scratch copy.

After the report (18:13 UTC):

> F-1238 is accepted: partial today, done once the maintainer approves your option (a) for hdf5_core_f014.rs and L1 passes.
> Brief: write docs/adr/briefs/f1238-hdf5-contiguous-fill.md with my messages on F-1238 word for word, as the other agents do for theirs, say that it was filed after the registration, and cite it in an amendment. That is no invention: the messages were the brief. L1: the two generated pages are stale on the base and I regenerate them at the merge; I run the check there and L1 is judged on that result. Say so in the amendment, L1's first result kept.
> The branch stays out of batch 13 until the answer on C8. Then hold; I come back with the answer or a new item. Report the new tip in one line.
