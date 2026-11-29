# Brief: F-997, A runner started on Windows without the caller's handles: one reviewed unsafe module with a handle list

Branch: f997-windows-start-handle-list
Items: F-997
ADR: 0865
Rules version: 5
Model: Claude Opus 5.5
Issued: 2026-11-26
Size (lead): done; 1; 0; 0; 94717

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f997-windows-start-handle-list`, on the branch `f997-windows-start-handle-list`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f997-windows-start-handle-list-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f997-windows-start-handle-list.md (F-997, ADR 0865) is carried out on the branch f997-windows-start-handle-list, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f997-windows-start-handle-list, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat origin/main..HEAD` shows the registration of ADR 0865 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the output of the registered run is shown of fmt and clippy of the crates touched, their `--lib` tests and the named test files, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; a run already shown is not made again; (6) `git status --short` is empty, nothing is pushed or merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 100 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/0829-f997-registration-a-runner-without-the-callers-handles-and-its-exit-when-its-folder-is-gone.md 17499
- docs/adr/0146-job48l-runner-output-early-exit-windows-inherited-handles.md 39661
- crates/rcfd-runner/src/sys.rs 22157

Also in the repository, as needed: docs/adr/0143-job48i-native-runner-start-unix-zombies-linux-known-misses.md (decision 1, the runner started directly), docs/adr/0038-wave22-gpu-cuda.md (D2, the lint pattern of `rcfd-gpu`:
its `Cargo.toml` and `src/cuda/launch.rs`), `crates/rcfd-runner/src/client.rs` (ensure), `crates/rcfd-runner/tests/gone_f997.rs`
(A1, the check that shows the pipe held), docs/adr/0828-f978-registration-process-view-rows-and-runner-teardowns.md (the runner teardowns), the run tools' start in `crates/rcfd-workspace/src/runs.rs`.

## What the lead decided (2026-11-29)

F-997 is partial on clause a: on Windows a runner started by `rcfd-runner ensure` or the run tools inherits every inheritable
handle of its caller (ADR 0829 A1: the parent's stdout held at 3.0 s), and no fix is possible without unsafe code. The
maintainer said yes in person on 2026-11-29 to ADR 0829 question 1, option (a): one reviewed unsafe module in `rcfd-runner`.
Agent rules version 6 names it in rule 5. The lead scopes the lint as `rcfd-gpu` does (ADR 0038 D2): `rcfd-runner` stops
inheriting the workspace lint table, copies every other entry, and sets `unsafe_code = "deny"`, with `allow` in that module
alone; the workspace's `forbid` is unchanged. This is a further registration under F-997 (rule 13).

## Task

One registration, `docs/adr/0865-f997-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any run**: the module (its path, under `#[cfg(windows)]`) and its whole unsafe surface: the Win32 calls
   (`InitializeProcThreadAttributeList`, `UpdateProcThreadAttribute` with `PROC_THREAD_ATTRIBUTE_HANDLE_LIST`,
   `CreateProcessW` with `EXTENDED_STARTUPINFO_PRESENT`, `DeleteProcThreadAttributeList`, `CloseHandle`) declared by hand
   with `extern "system"` (no new crate, rule 5), each `unsafe` block with a `// SAFETY:` comment naming the invariant it
   relies on; the handles listed (the runner's own standard streams only, as ADR 0146 and design A of ADR 0829 name them);
   the creation flags kept from the present start (detached, no window, new process group as the code has them now); the
   command line quoting (as std's quoting of the same arguments, checked by a test); where the present start calls it
   (ensure and the run tools); the lint change in `crates/rcfd-runner/Cargo.toml` with every other workspace lint entry copied,
   and a check that `unsafe` anywhere else in the crate fails to build. The checks: ADR 0829's A1 turned around (a parent
   whose stdout is a pipe starts a runner and exits, and the pipe reaches its end within a registered time while the runner
   lives), with the negative control on the code before the change (A1 as measured, the pipe held); the runner's other
   behaviour unchanged (every existing runner start test, `gone_f997.rs` B1 and B2, ADR 0828's teardowns); Linux and macOS
   code unchanged; negative controls and mutations (rule 16: a handle left out of the list, the attribute not set, the
   handle list not inherited, the quoting changed), one committed as a patch with `--target-dir target/mutation`; the numbers
   fixed in advance (rule 15).
2. **Build** the module and its calls. Nothing else unsafe; no new crate; no default change.
3. Every test that starts a runner ends it (ADR 0828's helpers).

Decision rule to register: done for F-997 if clause a holds on Windows (the pipe reaches its end within the registered time
while the runner lives, and the control holds it), every existing runner test passes, the unsafe surface is the registered
one alone and each mutation is caught; partial otherwise.

Open questions for the maintainer, with options and a recommendation: any question of scope.

Files you own: the new module in `crates/rcfd-runner/src/`, the start calls in `crates/rcfd-runner/src/sys.rs` and
`client.rs` as the registration names them, `crates/rcfd-runner/Cargo.toml` (the lint table), new tests in
`crates/rcfd-runner/tests/`, ADR 0865, `docs/roadmap/proposals/0865-F-997.json`. No solver files, no Studio files. Do not run the
Studio's `npm test`. CARGO_BUILD_JOBS=8.

## Common to this work

The acceptance of F-997 in `docs/roadmap.json` is the measure (read it with a script, never the whole file). A band or a
decision rule is registered before the run and is not changed after it; a result that misses is recorded as a miss with
its number; a run that does not decide is recorded as not deciding. No test is ignored, skipped, removed or quarantined
to make a run pass; a registered miss is held as the repository holds known misses (rule 2), with its limit intact.

Clean-room: reference values only from published sources that were read and that a page of the repository records with
their citation; nothing from memory (rule 4); vendor documentation is never a source.

Use your own target folder under the scratch folder for every cargo command (`CARGO_TARGET_DIR`). Other agents run on
this machine at the same time and own other files; a test that fails on a file refused by the operating system under
that load is reported, not retried until it passes. Delete nothing outside your worktree and your scratch folder.

The lead merges with `scripts/push_main.py`. Do not push and do not merge. Commit messages are plain: no agent marker,
no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your
roadmap entries as quoted paragraphs and as the proposal file `docs/roadmap/proposals/0865-F-997.json`, checked with
`python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit
(`cargo test -p rcfd-cli --release --test docs_site`): an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the result with its numbers against what
was registered; mutations or negative controls; deviations; what was not run; open questions with options and a
recommendation; the result of `python scripts/process_report.py --check`; your verdict by the registered rule.
