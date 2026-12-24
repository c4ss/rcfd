# Brief: F-1238 (lead, 2026-12-24)

Branch: f1238-hdf5-fill-value
Items: F-1238
ADR: 1491
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 111480

The lead gave this work as a message, not as a file; the agent filed it here. The lead's words stand under "Task". The reading list is the agent's, in the form of [the briefs](README.md).

## Goal

/goal An unallocated contiguous HDF5 data set reads as its fill value on today's base, checked against files that the HDF5 library wrote.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1345-f1238-registration-hdf5-fill-value-of-unallocated-contiguous-storage.md 18128
- crates/rcfd-io/src/hdf5/mod.rs 48014
- crates/rcfd-io/src/hdf5/chunk.rs 30997

## Task

> F-1238, ADR 1491: "The HDF5 reader gives the fill value of unallocated contiguous storage"; read the whole entry, notes and dependencies in docs/roadmap.json and any earlier work (git log --all --grep F-1238, also the unmerged branches, as this time). Clean-room: the public HDF5 file format specification only, no library source. Rules: brief and registration alone first; test files made by an independent writer if one is openly usable, with their origin recorded, otherwise say what is missing; readers must refuse with a located error where a value cannot be known rather than invent one; defaults keep their bits for files that read today; no edit of an existing test, golden or mutation patch that is on origin/main; all patches checked; at least two mutations; proposal JSON; hand-back with tip and what is not proven. New branch f1238-hdf5-fill-value in a new worktree from lead-batch20-1223 (if the name exists, add -2). The machine is at about 90 %: 1 build job, 2 test threads. No push.
