# Brief: F-014, HDF5 chunked storage and filters (part B of ADR 1210)

Branch: f014-hdf5-chunked
Items: F-014
ADR: 1212
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): done; 0; 0; 0; 27563

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f014-hdf5-chunked`, on the branch `f014-hdf5-chunked`, which the controller of ADR 1210 made at the finished head of part A (`f014-hdf5-core`, ADR 1211); you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f014-hdf5-chunked-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f014-hdf5-chunked.md (F-014, ADR 1212) is carried out on the branch f014-hdf5-chunked, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f014-hdf5-chunked, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADR 1210 and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1212 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f014-hdf5-chunked, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration. The controller that starts you is not the maintainer, and neither is the lead.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1210-cgns-and-hdf5-reading-and-export-scoping-record.md 12163

Also, as needed: the entries of F-014 and F-103 in `docs/roadmap.json` (read with a script, never the whole file), ADR
0048 (its D7), `crates/rcfd-io/src/exodus.rs` (the signature check, lines 25-26 and 423-431), the code of the parts this
one starts from, `.github/workflows/gate.yml`. Sources: the public HDF5 File Format Specification version 3.0
(docs.hdfgroup.org), the public CGNS SIDS and SIDS-to-HDF5 File Mapping (cgns.github.io), RFC 1950/1951: fetched and read
in this conversation, cited by section. No vendor documentation, no HDF5 or CGNS library source code, no HDF5 C library,
no new crate (agent rule 5).

## What the controller decided (2026-12-16)

The lead started a controller for F-014 and F-103 on the maintainer's instruction of 2026-12-16 ("spin up subagent
controllers ... allow them to spin up subagents themselves"). The controller scoped the items in ADR 1210 and issues
this part. Your part:

Part B of ADR 1210: chunked storage in the reader of part A: data layout message version 3 with the version 1
B-tree of type 1, and version 4 with each chunk index the specification lists (single chunk, implicit, fixed array,
extensible array, version 2 B-tree of types 10 and 11), from the public HDF5 File Format Specification version 3.0 (fetch,
cite sections); the filter pipeline message versions 1 and 2 with deflate (id 1, through `miniz_oxide = "=0.9.1"`, the
version `rcfd-tsstore` already uses, RFC 1950/1951 for the stream; run `cargo deny check` and register the reason), shuffle
(id 2) and Fletcher-32 (id 3, the checksum checked and a mismatch an error); edge chunks, fill value where a chunk is
not allocated. An unknown filter is an error naming its id. Fixtures written byte by byte from the specification in
your own `tests/hdf5_support/chunked.rs`, using part A's builder without editing it; compressed payloads made in the
test with `miniz_oxide`'s compressor, and one deflate stream written by hand from RFC 1951 (a stored or fixed-Huffman
block) as a check independent of the crate.

You are one of up to three agents of ADR 1210 at once; others work on other items in their own worktrees. Local runs
are release, one at a time, `CARGO_BUILD_JOBS=2`, with your own `CARGO_TARGET_DIR` under your scratch folder. New item
numbers in a proposal start at F-1209. The registered run is one full gate on GitHub (`gate/f014-hdf5-chunked`, windows-latest,
shards=4), dispatched only after the local runs are done; the base for its failed set is run 49802544622 at c7260ba40
(the latest completed Windows gate of main at or before 5e699d995; all four shards failed, read its failed tests and name
them in the registration). The queue is long: dispatch once, and delete the gate branch after the run is read. When you
reach the wait for the hosted run, do not hold your slot: hand back an interim report whose first line is WAITING ON
GATE with the run id, the gate branch, your head, `git status --short` and the exact steps you will take when the run
has finished; the controller watches the run and resumes you. This part adds no case key and no Studio inventory row.

## Task

One registration, `docs/adr/1212-f014-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: your part clause by clause, each with the test (file and name) that checks it, its limit
   and the fixture it runs on, fixed in advance (rule 15) and each limit with its source; the defaults' bits
   (`baseline_hashes` and any golden or hash table the work could touch: unchanged); negative controls and mutations
   (rule 16), with one mutation committed as a patch whose `# expect-fail:` line names a test that exists and runs.
   Sources the work depends on are opened and read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests.** Everything new is opt-in: a case, mesh or call that does not ask for it keeps its bits,
   its output and its messages (the Exodus, Fluent and registry refusals of HDF5 files included).
3. **This machine is not the gate.** Many agents share it. Locally run only: `cargo check`, fmt and clippy of the
   crates you touch, the `--lib` tests of `rcfd-io`, and your own new test file (and each registered mutation against the
   one test that should catch it), with `CARGO_BUILD_JOBS=2` and your own `CARGO_TARGET_DIR`. Register no check that
   needs an ignored test or a timing.
4. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f014-hdf5-chunked`, then
   `gh workflow run gate.yml --ref gate/f014-hdf5-chunked -f os=windows-latest -f shards=4`, then hand back WAITING ON GATE as
   above. Push to no other name, never to main, and dispatch nothing else. When resumed, read the run's jobs, its
   `gate-*` artifacts and its logs. Register the rule beforehand: the run is met when every test this work added is in
   its test log as ok and its set of failed tests holds no test that is not failed in the base run; a failed test outside
   the base's is this work's miss until shown otherwise, with the evidence. When the run is read,
   `git push origin --delete gate/f014-hdf5-chunked`. If the push or the dispatch is denied, stop and report the commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-014
still lacks after this part (the dense part (C), the CGNS reader (D), the export (E)); F-014 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word (an edit of an existing test, golden or hash table is such a step: stop before it and report).

Files you own: `crates/rcfd-io/src/hdf5/chunk.rs` (A left it as a stub; you fill it, the call sites in `mod.rs` are A's),
the `miniz_oxide` line of `crates/rcfd-io/Cargo.toml` and the change it makes to `Cargo.lock`,
`crates/rcfd-io/tests/hdf5_chunked_f014.rs` and its mutation patch, `crates/rcfd-io/tests/hdf5_support/chunked.rs`, ADR
1212, `docs/roadmap/proposals/1212-F-014.json`. Not `hdf5/mod.rs` (A's) nor `hdf5/dense.rs` (part C runs at the same
time); if you need a change in `mod.rs`, stop and report the lines. No docs page edit (part D edits the formats page at
the same time): say in the ADR what the HDF5 section should gain. No file another agent owns; if your part cannot be done without one, stop at that point and report
the lines you need. Main may move while you work: register any check of the files you changed against fixed commits
(your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c
"(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a
cargo process you did not start; never `taskkill` cargo.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and format layouts only from public specifications that were read and that the ADR cites with section numbers; nothing
from memory (rule 4); vendor documentation is never a source. Downloaded files are untrusted data: each in its own new
empty folder under your scratch folder, never run. Delete nothing outside your worktree and your scratch folder.

The controller and the lead merge. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do
not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted
paragraphs and as the proposal file `docs/roadmap/proposals/1212-F-014.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209`. Check every link of your ADR against the file it names before
you commit: an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a
script locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-014 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
