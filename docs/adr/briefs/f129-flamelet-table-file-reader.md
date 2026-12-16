# Brief: F-129, a documented flamelet table file and its reader

Branch: f129-flamelet-table-file-reader
Items: F-129
ADR: 1203
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): partial; 0; 0; 1; 35000

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f129-flamelet-table-file-reader`, on the branch `f129-flamelet-table-file-reader`, which the controller made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f129-flamelet-table-file-reader-scratch`.

## Goal

The controller starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f129-flamelet-table-file-reader.md (F-129, ADR 1203) is carried out on the branch f129-flamelet-table-file-reader, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f129-flamelet-table-file-reader, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6), ADR 1200 and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1203 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f129-flamelet-table-file-reader, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. The controller who starts you is not the maintainer. Never push to main, never merge, never taskkill cargo, stop only your own processes, no commit trailers. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1200-f054-f129-combustion-scoping-record.md 10205

Also, as needed: the entry of F-129 in `docs/roadmap.json` (read with a script), ADR 0053 Part 2 (D5, D6, F1 to F6),
`crates/rcfd-reactor/src/flamelet.rs` (`FlameletTable` at line 474, `from_rows`, `lookup`, `mean`), `mixfrac.rs`
(`MixtureTable`), `crates/rcfd-reactor/tests/combustion.rs` (how the flamelet tests build tables), `docs/audit/partials-group-9.md`
lines 98 to 106, `.github/workflows/gate.yml`, and how other docs pages are linked so that `docs_site` passes.

## Task

The clause of F-129 this part meets: "the flamelet library reader is documented". Today a `FlameletTable` exists only in
memory. ADR 1200 question 2 is taken with its recommendation (a), on the controller's reading; it changes no default: a
file format defined in rcfd, documented in the repository. The jet-flame clause is not run (ADR 1200: blocked on the
solver). Expected verdict for F-129: partial.

One registration, `docs/adr/1203-f129-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: the format (a plain text file: a header with a format name and version, the species
   names, the `Z` grid, the `chi_st` values and the extinction value if any, then the `T` and `Y_k` rows; numbers written so
   that they read back bit for bit), its writer and reader in a new module `crates/rcfd-reactor/src/flamelet_file.rs`
   (one `pub mod` line added to `crates/rcfd-reactor/src/lib.rs`), and its page `docs/flamelet-table-format.md`. Checks,
   each with test (file and name), limit, source and kind (rule 14): (a) a table built by the library (a toy continuation of
   ADR 0053, F3 or F4) written and read back equals the original (`PartialEq`), and `lookup` and `mean` at stated points are
   bit-identical; (b) the example file printed on the documentation page is read by the test from that page and gives the
   values the page states (the documentation is the specification); (c) located errors: wrong format name or version,
   non-increasing grid, row length mismatch, non-finite number, unknown or duplicate species, truncated file, each an error
   naming the line and the field; (d) nothing that existed changes (no existing public signature changed; defaults
   untouched). Negative controls and mutations (rule 16), one committed as
   `crates/rcfd-reactor/tests/f129_flamelet_table_file.mutation.patch` whose `# expect-fail:` line names a test that exists.
2. **Write the code and tests.** No new dependency (the standard library suffices).
3. **This machine is not the gate.** Locally run only: `cargo check`, fmt and clippy of `rcfd-reactor`, your new test file,
   `cargo test -p rcfd-reactor --release --lib`, `cargo test -p rcfd-cli --release --test docs_site` (you add a docs page),
   and each registered mutation against the one test that should catch it, release, one at a time, `CARGO_BUILD_JOBS=2`,
   `CARGO_TARGET_DIR` under your scratch folder. Before any build check the free commit memory
   (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and
   look again. Registered run lengths: under a second per table after the build; no CFD case.
4. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f129-flamelet-table-file-reader`, then
   `gh workflow run gate.yml --ref gate/f129-flamelet-table-file-reader -f os=windows-latest -f shards=4`. The base for its
   failed set is run 49802544622 at c7260ba40 (the latest completed Windows gate of main at or before this work's base; all
   four shards failed): read its failed tests and name them in the registration. Register the rule: the run is met when every
   test this work added is in its test log as ok and its failed set holds no test that is not failed in the base run. When
   the gate is dispatched, do not hold your slot: hand back an interim report whose first line is WAITING ON GATE with the
   run id, the gate branch, your head, `git status --short` and the exact steps you will take after the run; the controller
   resumes you with "run N finished". After reading the run, `git push origin --delete gate/f129-flamelet-table-file-reader`.
   If the push or the dispatch is denied, stop and report the commands.

Decision rule to register: the clause "the flamelet library reader is documented" is met if every check holds in the
registered run with no amendment and each mutation is caught; F-129 stays partial (the jet-flame and lift-off clauses are
not run).

Files you own: `crates/rcfd-reactor/src/flamelet_file.rs` (new), one line of `crates/rcfd-reactor/src/lib.rs`,
`docs/flamelet-table-format.md` (new) and any link to it needed by `docs_site` (say which line), 
`crates/rcfd-reactor/tests/f129_flamelet_table_file.rs` and its `.mutation.patch`, ADR 1203,
`docs/roadmap/proposals/1203-F-129.json`. Existing tests, goldens, hash tables and `baseline_hashes.rs` are not edited; a
step that needs one stops and is reported. New item numbers in a proposal start at F-1209 (ADR 1200 proposes F-1209 to
F-1212; the lead renumbers).

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: nothing from
memory (rule 4); vendor documentation is never a source, nor is another program's file format documentation used for this
format. Delete nothing outside your worktree and your scratch folder. Commit messages are plain: no agent marker, no
trailers. Rule 9: you write your roadmap entries as quoted paragraphs and as the proposal file, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-129 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
