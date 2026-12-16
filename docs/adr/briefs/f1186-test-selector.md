# Brief: F-1186, Select the test binaries a change affects, for push_main and for a dispatched gate (the selector script and its replay over main's history)

Branch: f1186-test-selector
Items: F-1186
ADR: 1133
Rules version: 6
Model: Claude Fable 5.2
Issued: 2026-12-16
Size (lead): partial; 1; 0; 1; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/f1186-test-selector`, on the branch `f1186-test-selector`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/f1186-test-selector-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/f1186-test-selector.md (F-1186, ADR 1133) is carried out on the branch f1186-test-selector, checked out in E:/projects/cfd/rcfd/.claude/worktrees/f1186-test-selector, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1133 as the first commit of this work, alone, and every amendment before the code or run it covers; (3) every registered check is listed with its limit, its measured result and met or missed as it came out, and a miss recorded as a miss meets this goal: no limit changed after a run, no test ignored, skipped, removed, loosened or run again to pass; (4) every registered mutation is listed with the test that caught it, or as not caught; (5) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its failed tests against the base run's and the lines of this work's tests, together with the local output of fmt and clippy of the crates touched, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/f1186-test-selector, which is deleted from origin after its run is read, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged except as the brief's list of owned files says, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the verdict done or partial by the registered rule. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the entry of F-1186 in `docs/roadmap.json` (acceptance, gap and note, read with a script, never the whole file), the ADRs that name it (`git grep -l "F-1186\b" -- docs/adr`), ADR 1132, ADR 1072 and ADR 1101 (the docs readers and the built group, whose scan you extend and do not replace), ADR 0776, `scripts/push_main.py` (`make_plan`, `cut`, the docs readers), `scripts/adr_test_index.py`, `scripts/gate_attribute.py` (its `direct` and `dependency` relations), and `.github/workflows/gate.yml`.

## What the lead decided (2026-12-16)

The maintainer's instruction of 2026-12-16: "yes, scope both and swarm F-1186 and F-1187" (the items of the scoping record ADR 1132: running only the tests a change affects); the registered run is a full gate on GitHub, as the maintainer set for this wave that day. F-1186 is todo, and is issued with the unmet prerequisites its entry lists, on that instruction. Your part is the selector script and its replay over main's history:

`scripts/select_tests.py`: for a range of commits, the test binaries of every touched crate and its dependents (cargo metadata), the binaries whose sources name a changed file outside src/ in a literal (ADR 1072's scan extended to `cases/`, `validation-data/`, `example-projects/`, `meshes/` and the `tests/` data folders; a test that lists a folder reads every file in it), and `ALL` for a registered select-everything list (Cargo.lock, manifests, the toolchain and cargo config, the gate and selector scripts, the workflows) and for a changed file that no rule places. Then the replay that is the item's acceptance: over every first-parent commit of main since 2026-11-12, against the gate runs' recorded outcomes (artifacts of the scheduled gates, read with `gh`, and those already in `E:/projects/cfd/w49i-work/gate-red-diagnosis/`, read only), no test newly failing for a cause in code is unselected; the list of such tests and of those set aside as timing, flaky or environment is registered with its reasons before the replay is run; the median share of recorded test seconds selected is measured against a limit registered before. Planted failures in a leaf crate, a root crate and a test-data folder (the last is the case a crate rule alone misses). Last, the one call in `make_plan` so that push_main's plan uses the selector, with the plans of the last 40 merges compared before and after (each the same or explained). What the Studio web tests and the script tests need is stated, as a rule or as left to all-or-nothing as now.

Four agents work on F-1186 and F-1187 at once, from main fd2a333d6, each on its own files: f1186-test-selector (a new script `scripts/select_tests.py` with its tests and its replay, and the one call of it in `make_plan` of `scripts/push_main.py`), f1186-gate-selection-input (`scripts/gate_test.py` and `.github/workflows/gate.yml`: the gate runs a given set of binaries), f1187-leftout-run (`scripts/push_main.py`'s budget cut, ledger line and the start of the left-out run; not `make_plan`'s selection), f1187-gate-ledger (a new script that writes a finished gate's line and its escapes to the ledger). The interfaces between you, fixed here so that no one waits: (i) `python scripts/select_tests.py --base REV [--head REV]` prints one `crate/binary` per line, or the single line `ALL`, and exits 0; `--explain` adds the reason per line; (ii) `python scripts/gate_test.py --only-file PATH` runs only the binaries listed one per line in PATH (`crate/binary`), still sharded, and a name it does not find is an error; (iii) `gate.yml` takes two more dispatch inputs, `select_base` (a revision: the gate runs the selector for select_base..its head and runs that set) and `only` (a list of `crate/binary`: find and state GitHub's limit on a dispatch input by reading its documentation, and choose what happens above it), and with neither input, and on the schedule, it runs everything exactly as now. If an interface must change, say so to the lead by message at once and carry on with the stated one. Read the scoping record `docs/adr/1132-running-only-the-tests-a-change-affects-scoping-record.md` first; its numbers come from scouts and are not verified: measure your own. This work changes scripts and a workflow, not Rust: its registered run is the script tests (`python scripts/test_*.py` of the scripts you touch, all of the existing ones unchanged and passing; an existing script test that would have to change is the maintainer's to allow: stop and report), not a full gate; register the full gate run as not needed and say why, except where a dispatched run is itself your check (f1186-gate-selection-input), and then it is a selected run of few binaries, pushed as `gate/<your branch>` and deleted after. Runners are saturated today: dispatch nothing you do not need. The scheduled full gate and `baseline_hashes` are never weakened, and a fault of the selector selects everything. New item numbers in a proposal start at F-1191.

## Task

One registration, `docs/adr/1133-f1186-registration-<slug>.md`, the first commit of this work, alone.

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
   it), with CARGO_BUILD_JOBS=2 and your own CARGO_TARGET_DIR. Register no check that needs an ignored test or a timing.
4. **The registered run is one full gate on GitHub**, made once, on your final head:
   `git push origin HEAD:refs/heads/gate/f1186-test-selector`, then
   `gh workflow run gate.yml --ref gate/f1186-test-selector -f os=windows-latest -f shards=4`, then wait for it in the background
   (`gh run watch <id> --interval 300`; a gate takes about two hours). Push to no other name, never to main, and dispatch
   nothing else. Read the run's jobs, its `gate-*` artifacts and its logs. Main's own gate is red (a fix is in work on another branch): the base is run
   49646095945 at c7260ba40 (three of four shards failed in the step tests). Register the rule beforehand: the run is met
   when every test this work added is in its test log as ok and its set of failed tests holds no test that is not failed in
   the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. When the
   run is read, `git push origin --delete gate/f1186-test-selector`. If the push or the dispatch is denied, stop and report the
   commands.

Decision rule to register: done for the registered part if every clause holds in the registered run with no amendment,
the defaults are bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-1186 still
lacks after this part; F-1186 itself is done only when its whole acceptance is met.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs
the maintainer's word.

Files you own: `scripts/select_tests.py`, its new tests and replay script; in `scripts/push_main.py` only the selection in `make_plan`; existing tests, goldens and hash tables not edited; ADR 1133; `docs/roadmap/proposals/1133-F-1186.json`. No file another agent owns; if your part cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head). Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as
a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms
and reference values only from published sources that were read and that a page of the repository records with their
citation; nothing from memory (rule 4); vendor documentation is never a source. Delete nothing outside your worktree and
your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit
`docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and
as the proposal file `docs/roadmap/proposals/1133-F-1186.json`, checked with
`python scripts/roadmap_proposals.py check --start 1191` (new item numbers start at F-1185; other agents propose items
at once, so the lead renumbers at the merge). Check every link of your ADR against the file it names before you commit:
an ADR is append-only and a wrong link cannot be corrected (the gate runs `docs_site`; check the links by a script
locally).

## Report (under 450 words)

The registration's commit and the others; what was registered before the run; the gate run's number and the result with
its numbers against what was registered; mutations or negative controls; deviations; what was not run; every shared file
or public signature changed; what F-1186 still lacks; open questions with options and a recommendation; the result of
`python scripts/process_report.py --check`; your verdict by the registered rule.
