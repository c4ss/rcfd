# Brief: F-1185, Parallel scaling of the default pressure and momentum kernels on the large-mesh set (where the time goes at 1 and at 16 threads)

Branch: f1185-scaling-profile
Items: F-1185
ADR: 1127
Rules version: 6
Model: Claude Fable 5.2
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1185-scaling-profile`, on the branch `f1185-scaling-profile`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1185-scaling-profile-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1185-scaling-profile.md (F-1185, ADR 1127) is carried out on the branch f1185-scaling-profile, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1185-scaling-profile, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1127 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f1185-scaling-profile, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-1185 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-1185\b" -- docs/adr`), ADR 1096 and its addendum, ADR 0943, `crates/rcfd-api/examples/large_mesh_bench.rs` and `scripts/speed_bench.py`, and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "swarm the parallel scaling item" (F-1185, from ADR 1096: 16 threads give at most 1.23x over one thread on the large-mesh set); the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-1185 is todo, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is where the time goes at 1 and at 16 threads:

A measurement, not a change: for L1, L2 and L3 at 1 and at 16 threads, the share of the run in each kernel (matrix assembly, gradients, the LDU product, the Krylov vector kernels, the Ic0 and Ilu0 set-up and sweeps, the AMG set-up and cycle, the rest), by timers or a sampling profiler, with the method registered before the run and a check that the shares add up to the run (a registered closure limit). State for each kernel whether it runs in parallel today and what bounds it (Amdahl's share from the measured serial fraction, registered as a formula before the run). Instrumentation lives in the example or behind a feature that is off by default; no library file's default path changes. Your report is what the other four parts are judged against: send the table to the lead by message as soon as it exists, before the addendum, and it needs no READY FOR TIMING (shares within one run are not the acceptance's ratio; say what load the machine had).

Your branch starts from `perf-scaling-base`: main with three unmerged, finished branches merged in (F-1129's benchmark set, F-1131's `AmgCache`, F-1132's `FusedLdu`, which no solver calls). Five agents work on F-1185 at once, each on its own files: f1185-scaling-profile (measures where the time goes; changes no library file), f1185-parallel-ldu-kernels (`matrix.rs`, `solvers.rs` of rcfd-linalg: the LDU product and the vector kernels of the Krylov solvers), f1185-parallel-precond-sweeps (`precond.rs`: the Ic0 and Ilu0 set-up and sweeps), f1185-parallel-amg-cycle (`amg.rs`: the smoother, restriction and prolongation of the cycle), f1185-parallel-fv-assembly (rcfd-fv: gradients, fluxes and matrix assembly; not the two AMG call sites of `pressure.rs`). The item's ratio is the sum of the parts: register for your part its own limit on its own kernel (a kernel-level bench you add, 16 threads against 1), and report what the whole set gains with your part alone. The rule that binds every part: the digests of L1 to L3 and of C1 to C11, and `baseline_hashes`, are the same at 1, 4 and 16 threads and the same as at your base; a kernel that cannot run in parallel without changing the order of a floating-point sum is either made parallel in a way that keeps the order (say how), or left serial and reported with the options for the maintainer (an opt-in that changes bits is such an option, not yours to switch on). How threads are started and sized in this repository today (find it: `git grep -n -i rayon`, the thread option of the bench drivers) is used as it is. Before relying on what you remember of a parallel method (level scheduling, colouring, chunked reductions), open and read a published source for it here.

## Task

One registration, `docs/adr/1127-f1185-registration-<slug>.md`, the first commit of this work, alone.

1. **Register before any code**: your part clause by clause, each with the test (file and name) that checks it, its limit
   and the case it runs on, fixed in advance (rule 15) and each limit with its source; the defaults' bits
   (`baseline_hashes` and any golden or hash table the work could touch: unchanged, unless the registration names an
   additive edit, which then waits for the maintainer's word at the merge); negative controls and mutations (rule 16), with
   one mutation committed as a patch whose `# expect-fail:` line names a test that exists and runs. Sources the work depends
   on are opened and read in this conversation (rule 4); none is a vendor's.
2. **Write the code and tests.** Everything new is opt-in: a case, mesh or call that does not ask for it keeps its bits,
   its output and its messages.
3. **This machine is not the gate.** More than ten agents share it. Locally run only: `cargo check`, fmt and clippy of the
   crates you touch, and your own new test files (and each registered mutation against the one test that should catch
   it), with CARGO_BUILD_JOBS=2 and your own CARGO_TARGET_DIR. Register no check that needs an ignored test. A timing is not made on your own: the acceptance's ratio (L1 to L3 of ADR 1096 by `large_mesh_bench`, 16 threads against 1 thread of the same commit, medians of five) is registered with its commands, and when all else is done you stop with a message that begins READY FOR TIMING (head, commands, minutes) and wait for the lead's word, who lets one agent time at once; untimed runs of the bench for digests and for counts are yours to make.
4. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f1185-scaling-profile`, then
   `gh workflow run gate.yml --ref gate/f1185-scaling-profile -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f1185-scaling-profile`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-1185 still
lacks after this part; F-1185 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: the bench example and new files for the instrumentation; no default path of a library file; existing tests, goldens and hash tables not edited; ADR 1127; `docs/roadmap/proposals/1127-F-1185.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1127-F-1185.json`, checked with
`python scripts/roadmap_proposals.py check --start 1186` (new item numbers start at F-1186; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-1185 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
