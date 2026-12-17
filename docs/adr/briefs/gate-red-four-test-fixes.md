# Brief: the four tests that keep the full gate on main red, and the flaky negative control

Branch: gate-red-four-test-fixes
Items: none
ADR: 1113
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): done; 0; 0; 0; 15400

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version in the
registration. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/gate-red-four-test-fixes`, on the branch `gate-red-four-test-fixes`, which the lead made at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/gate-red-four-test-fixes-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/gate-red-four-test-fixes.md (ADR 1113) is carried out on the branch gate-red-four-test-fixes, checked out in E:/projects/cfd/rcfd/.claude/worktrees/gate-red-four-test-fixes, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the registration of ADR 1113 as the first commit of this work, alone, and each of the five fixes in a commit of its own that names the test; (3) for each of the five tests, the cause is shown reproduced or shown from the code before its fix, and every registered check is listed with its limit, its measured result and met or missed as it came out; (4) the registered run is the one full gate run on GitHub that the brief describes, shown by its number with its list of failed tests; (5) the local output of fmt and clippy of the crates touched, and `python scripts/process_report.py --check`, where only a generated file that is not current may fail; (6) `git status --short` is empty, nothing is pushed but the one branch gate/gate-red-four-test-fixes, which is deleted from origin after its run is read, nothing is merged, and no file is changed but the ones the brief names; (7) the last message is the report the brief asks for, with the head sha. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 120 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in the registration.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702

Also, as needed: the logs and attribution files of gate run 49646095945, already downloaded to `E:/projects/cfd/w49i-work/gate-red-diagnosis/` (read only), `.github/workflows/gate.yml`, `scripts/gate_test.py`, and the five test files below with the commits named.

## What the lead decided (2026-12-16)

The scheduled full gate on main was green from 2026-11-22 to 2026-11-29 and has been red on every run since 2026-11-30. A read-only diagnosis of run 49646095945 at c7260ba40 found four tests that fail every time and one that fails on and off; none is a wrong numerical result. The maintainer's word of 2026-12-16 ("issue the gate fix agent") allows the edits of the existing tests named here, which rule 2 otherwise forbids, and nothing beyond them:

1. `rcfd-fem sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` (ADR 0799, F-672), red since 2026-12-01. The diagnosis: f622503c5 (F-1038, ADR 0937) added `shell_orientation: Option<Vec3>` to `ElementBlock`, whose derived Debug text the test hashes, so H_S and H_F changed while H_W, which has no mesh text, did not. First show that this is the whole cause: with the field taken out of the Debug text in a scratch copy (not committed), the stored record is reproduced. Only then re-record the two Windows values. The Linux record is re-recorded only from a Linux gate value, never guessed: if it cannot be shown here, say so and leave it.
2. `rcfd-workspace view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (ADR 1070, F-1006), red since it arrived. The diagnosis: the test builds its project under `std::env::temp_dir()`, which is not canonical on the runner, while the workspace root is, so the mesh path is refused as outside the project. Fix the test's set-up (canonicalise its folder as the repository's other tests do); change no library line unless you show the library is wrong, in which case stop and report.
3. and 4. `rcfd-api feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` (ADR 0966) and `feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` (ADR 0965), red since 2026-12-06. The diagnosis: both sweep every `crates/*/tests` folder, and 5574d364c (F-1116, ADR 1078) committed three deliberately invalid cases s11, s12 and s13 under `crates/rcfd-mcp/tests/validate_case_feature_rules_f1116/`. Make the sweep leave out that folder by name, with a comment that says why; do not move F-1116's files and do not weaken what the sweep asserts of every other file.
5. `rcfd-project write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (ADRs 0834 and 0835, F-998), red in 8 of 16 runs. The diagnosis: the readers must catch an 8 MiB file half-written, and on the runner the write sometimes ends first (`full 116, partial 0, absent 775`). Make the control deterministic (the writer writes a part, signals, a reader reads, the writer finishes) so that it shows the same thing every time; if that cannot be done without changing what the control shows, stop at this test and report.

Each diagnosis was read from logs and diffs, not reproduced: confirm it before you change the test. If one is wrong, do not fix a different thing: report what you found.

## Task

One registration, `docs/adr/1113-gate-red-registration-<slug>.md`, the first commit of this work, alone: the five tests, the cause of each with how it is confirmed, the edit of each (the least edit that removes the cause), and the checks. Then one commit per test.

Local runs: only the five test files, the crates' fmt and clippy, with CARGO_BUILD_JOBS=2 and your own CARGO_TARGET_DIR under the scratch folder; many agents share this machine. Before any build check the free commit memory (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreeVirtualMemory/1MB"`, in GB): below 12 GB, wait and look again. Never end a cargo process you did not start.

The registered run is one full gate on GitHub, made once, on your final head: `git push origin HEAD:refs/heads/gate/gate-red-four-test-fixes`, then `gh workflow run gate.yml --ref gate/gate-red-four-test-fixes -f os=windows-latest -f shards=4`, then wait for it in the background (`gh run watch <id> --interval 300`; about two hours). Push to no other name, never to main. Registered rule: met when the run has no failed test. A test that fails is listed with its message; it is not re-run to pass. When the run is read, `git push origin --delete gate/gate-red-four-test-fixes`. If the push or the dispatch is denied, stop and report the commands.

Files you own: the five test files named above (for 2, the test module in `crates/rcfd-workspace/src/view/pictures.rs`), ADR 1113. No library code, no golden, no hash table other than the two values of test 1, no `baseline_hashes.rs`, no roadmap file, no generated page.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Check every link of your ADR against the file it names before you commit.

## Report (under 400 words)

The commits; for each test the confirmed cause, the edit and its local result; the gate run's number and its failed tests, if any; what was not confirmed or not done; the result of `python scripts/process_report.py --check`.
