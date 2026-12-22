---
type: source
tags: [adr-thread, studio, runner, flaky-tests, ci, windows]
sources: [adr-thread-studio-canvas]
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: failures of the Studio under load: focus, runner start and case-file writes (F-988, F-997, F-998, F-1000, F-1004, F-1012, F-1164)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (diagnoses and remedies of failures seen in whole test runs, mostly on Windows).
**How read:** all 15 ADRs in full, with every amendment and addendum, on 2026-12-22 (a second reading; the first was by digest).

These items answer failures of the Studio and its runner in whole test runs, mostly on Windows. The method is the same where it could be: reproduce the failure with a trace, name the cause, change one thing, and show that taking the change back brings the failure back. For the refused case-file writes (F-998) the last step never succeeded.

## Current state

- **A popover open after Escape (F-988, F-1000, F-1004, all done).** Three items, three causes. In F-988 a key still in flight opened the popover again after Escape (ADR 0813). In F-1000 Escape came before the new dialog had the focus (ADR 0845). In F-1004 the dialog had lost the focus to no element (ADR 0871); why it loses it is not shown. The final form passes 5 of 5 whole runs (ADR 0881).
- **A trace can hide the failure it looks for.** With its animation-frame loop the last of these failures came in 0 of 8 runs, without a trace in 6 of 13 (ADR 0871). The 16 clean traced runs of ADRs 0851 and 0853 are therefore no evidence that the Studio was sound.
- **A runner started without the caller's handles (F-997, done).** On Windows a runner inherited the pipes of its caller, so a caller that read the output waited as long as the runner lived. The start now passes a list of its three standard handles only, and the caller's pipes end when the caller exits (ADR 0865). It uses one reviewed unsafe module, `crates/rcfd-runner/src/sys/win_start.rs`, on the maintainer's own word of 2026-11-29. Linux and macOS were not run for it. A runner also ends when its project folder is gone and no run is active (ADR 0829).
- **A case file that could not be replaced (F-998, done by the lead's decision).** A new case file is now written plainly; an existing one is still replaced. That this cures the refusal is not shown. The Windows System process was seen holding new files, but no edit was refused in any arm of ADRs 0833 to 0835, and the controls saw too few holds for the registered comparison. The price is that a writer killed half way leaves a partial case file.
- **The packaged Studio in a test (F-1012, done)** no longer sees the caller's engine variables. This one was never random: with the variables set it failed every time (ADR 1148).
- **The red `studio-web` job (F-1164) is partial.** Two of its three failures were faults of the tests. The third, canvas panels that swap their views under a press, was a fault of the product and is fixed (ADR 1289). The maintainer approved three edits of existing specs on 2026-12-22. The edit for G7 of `runs.spec.ts` makes the failure rarer and does not remove it. The wider list of flaky tests is F-1239, also partial ([[adr-thread-studio-ci-job]]).
- **Whose decision.** ADRs 0835 and 0853 end as partial by their own rules. The lead wrote F-998 and F-1000 done on the maintainer's standing instruction; that is not an answer of the maintainer about these items.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0813](../../docs/adr/0813-f988-registration-a-ctrl-i-pressed-before-escape-reopens-the-popover.md) | 2026-11-26 | registration | F-988 | A Ctrl+I just before Escape opens the popover again | done: only one key record per key and a 2000 ms age limit hold; the spec passes 10 of 10, `npm test` 886 passed and 0 failed |  |
| [0829](../../docs/adr/0829-f997-registration-a-runner-without-the-callers-handles-and-its-exit-when-its-folder-is-gone.md) | 2026-11-27 | registration | F-997 | A runner without the caller's handles, and its end with its folder | partial: a runner whose folder is gone ends after 1.013 s (limit 5.0 s); on Windows a caller's output pipe was still held after 3.0 s | [0865](../../docs/adr/0865-f997-registration-windows-start-with-a-handle-list.md) (the inherited handles only; the rule on the missing folder stands here) |
| [0865](../../docs/adr/0865-f997-registration-windows-start-with-a-handle-list.md) | 2026-11-29 | registration | F-997 | Windows start with a handle list | done: with a list of three handles the caller's pipes end 0.0 s after the caller exits (limit 3.0 s), the runner still alive |  |
| [0833](../../docs/adr/0833-f998-registration-the-refused-replace-outside-temp-and-plainly-written.md) | 2026-11-27 | registration | F-998 | The refused replace, outside the temp folder and written plainly | partial: 0 of 900 replaces refused in every arm, also in the control that had to show at least 5; the comparison decides nothing | [0834](../../docs/adr/0834-f998-registration-the-holds-of-a-new-case-file-and-the-plain-write.md) |
| [0834](../../docs/adr/0834-f998-registration-the-holds-of-a-new-case-file-and-the-plain-write.md) | 2026-11-27 | registration | F-998 | What holds a new case file, and the plain write | partial: a plain write refused 0 of 900 edits, but the control saw 0 holds in 450 rounds against a floor of 8, so nothing is decided | [0835](../../docs/adr/0835-f998-registration-the-plain-write-for-new-case-files-only.md) |
| [0835](../../docs/adr/0835-f998-registration-the-plain-write-for-new-case-files-only.md) | 2026-11-27 | registration | F-998 | The plain write for new case files only | partial by its own verdict, item written done by the lead: 0 of 4000 edits refused; the control saw 5 holds in 2000 rounds (floor 8) |  |
| [0843](../../docs/adr/0843-f1000-registration-kk2-under-load.md) | 2026-11-28 | registration | F-1000 | KK2 under load | partial, not merged: Escape fell into a gap of 8 to 27 ms between two popovers; the remedies still failed, KK2 8 of 10 alone, KK4 0 of 5 | [0845](../../docs/adr/0845-f1000-registration-escape-until-focus.md) |
| [0845](../../docs/adr/0845-f1000-registration-escape-until-focus.md) | 2026-11-28 | registration | F-1000 | Escape until the focus is right | partial, remedy merged: the registry closes the popover until its dialog has the focus; KK2 10 of 10 alone, KK2 to KK4 5 of 5 whole runs under load |  |
| [0850](../../docs/adr/0850-f1000-registration-ra-deterministic.md) | 2026-11-28 | registration | F-1000 | A deterministic form of the reproduction | partial: KK6, a unit check with a fake clock, passes 20 of 20 and catches the mutation 20 of 20; KK3 failed in one whole run | [0851](../../docs/adr/0851-f1000-registration-kk3-whole-run-trace.md) (the KK3 question only; KK6 stands) |
| [0851](../../docs/adr/0851-f1000-registration-kk3-whole-run-trace.md) | 2026-11-28 | registration | F-1000 | KK3 traced in a whole run | partial: KK3 passed all 8 traced whole runs without added load; cause not shown | [0853](../../docs/adr/0853-f1000-registration-kk3-trace-under-load.md), [0871](../../docs/adr/0871-f1004-registration-kk3-escape-with-the-focus-lost.md) |
| [0853](../../docs/adr/0853-f1000-registration-kk3-trace-under-load.md) | 2026-11-29 | registration | F-1000 | KK3 traced under load | partial by its own verdict: KK3 passed all 8 traced whole runs under load; the lead wrote F-1000 done and moved KK3 to F-1004 | [0871](../../docs/adr/0871-f1004-registration-kk3-escape-with-the-focus-lost.md) (KK3) |
| [0871](../../docs/adr/0871-f1004-registration-kk3-escape-with-the-focus-lost.md) | 2026-11-29 | registration | F-1004 | Escape with the focus lost | partial for its amendments, remedy holds: Escape also closes when no element has the focus; KK3 5 of 5 whole runs, control fails 10 of 10 | [0881](../../docs/adr/0881-f1004-registration-adr-0871-rows-run-unamended-on-rx2.md) (the counts, run again without an amendment) |
| [0881](../../docs/adr/0881-f1004-registration-adr-0871-rows-run-unamended-on-rx2.md) | 2026-11-29 | registration (re-run) | F-1004 | The rows of 0871 unamended on the final remedy | done, no amendment: on the third form of the remedy KK3 passes 10 of 10 alone and 5 of 5 whole runs, KK8 10 of 10; the control fails 10 of 10 |  |
| [1148](../../docs/adr/1148-f1012-registration-packaged-spec-clears-engine-env.md) | 2026-12-16 | registration | F-1012 | The packaged spec clears the engine variables | done: the spec clears three engine variables in its worker; two whole `npm test` runs, variables set and unset, each 978 passed, 0 failed |  |
| [1289](../../docs/adr/1289-f1164-registration-the-red-studio-web-job-g7-quiet-f995-and-the-following-canvas-panels.md) | 2026-12-22 | registration | F-1164 | The red `studio-web` job | partial: two of three edits hold 20 of 20 on both systems; G7 20 of 20 on Windows, 19 of 20 on Ubuntu; three whole runs not made |  |

## What each ADR found

- **ADR 0813.** Cause (ADR 0813): a second Ctrl+I was still in flight when Escape came. Its request runs two frames and a task later, so it opened the popover again 10 to 15 ms after Escape had closed it. 7 of 10 control runs showed this course. The first remedy kept a single record of the last key. It passed only 9 of 10, and `npm test` had one failure. The second form keeps one record per key and drops records older than 2000 ms. Limit: the failure needs a key that arrives within milliseconds of Escape. Six launches of the control were made without a build and are not counted.
- **ADR 0829.** A runner looks once a second whether its folder, `.rcfd`, the lock and `runner.json` still exist. If one is gone and no run is active, it ends. Active runs are served to their end and nothing is cancelled. The start through the standard library passes every inheritable handle to the child on Windows, so the caller's pipe stayed open as long as the runner lived. A cure needed unsafe code; the maintainer allowed it on 2026-11-29 (option (a)).
- **ADR 0865.** The Windows start calls `CreateProcessW` with a list of the three standard handles, in `crates/rcfd-runner/src/sys/win_start.rs`. The crate lint is `unsafe_code = "deny"`, and this module is the one exception. Four mutations were caught. A small gap remains by design: a start by another thread of the same process in the moment before could still inherit the three copied handles. Linux and macOS were not run for this change.
- **ADR 0833.** tried to repeat the refused replace that ADR 0832 had seen in 15 of 900 edits. It never came, so a remedy could not be judged by it. What it saw instead: the Windows System process held 18 of 300 new files for 141 to 237 ms when they were written through a temporary file and a hard link, and none written plainly. This was not a registered check. Which driver holds the file is not shown.
- **ADR 0834.** `write_new` was changed to create the file, write it without sharing and flush it. This gives up one property: a writer killed half way leaves a partial file. One row was missed by the test's own set-up, a different spelling of the same path. The lead did not merge it alone and asked for the plain write on new case files only.
- **ADR 0835.** Only a new case file is written plainly, by `write_new_case`. All other callers keep the temporary file and the hard link. Six mutations were caught. The comparison again fell short of its floor, so the claim that the plain write avoids the hold is not decided. The cause is not shown beyond the System process. A writer killed half way leaves a partial case file. It is listed, `case_facts` refuses it, and `new_case` refuses to replace it.
- **ADR 0843.** Under load (16 busy threads, 100 % CPU) KK2 failed 3 of 10 alone and in 2 of 2 whole runs. One popover was already removed and the next not yet there, so Escape had nothing to close. The first two remedies passed 8 of 10 alone, and in five whole runs only 1 for KK2, 3 for KK3 and 0 for KK4. They were not merged.
- **ADR 0845.** Cause (ADR 0845): after a step to the next popover, Escape came when the popover was open and its dialog did not yet have the focus. All 7 failures had this course. The registry now handles Escape itself until the dialog has the focus, and a key still in flight counts for that open popover. The one missed row is a mutation caught 2 of 3 times instead of 3 of 3. ADR 0850 repairs that check. In the first `npm test` of the push KK3 failed again.
- **ADR 0850.** KK6 replaces the check that caught its mutation only 2 of 3 times in ADR 0845. It stands and is not superseded. KK3 passed 5 of 5 alone but had failed in 2 of 8 whole runs. That question went on to ADR 0851.
- **ADR 0851.** Seven of the eight whole runs ended with exit 0. The failure was not reproduced, so nothing was changed. ADR 0871 later showed why: the trace had its own animation-frame loop, and with that loop the failure did not come.
- **ADR 0853.** Each of the eight runs under load took 71.9 to 80.9 min and ended with exit 1, with 2 to 7 failures in other specs. F-1000 is done on the results of ADR 0845 for KK2, the only spec its acceptance names, not on ADR 0853 itself.
- **ADR 0871.** Cause (ADR 0871): the dialog had lost the focus to no element at all, so it did not see Escape, and a late key then stepped to the next popover. The trace hid the failure. Without a trace 6 of 13 runs failed, with it 0 of 8; without the trace's animation-frame loop 2 of 4 failed. The first form of the remedy closed the popover in too many cases, the second broke a committed mutation patch, and the third holds. It acts only when the focus is on no element. Why the dialog loses its focus is not shown (line 210).
- **ADR 0881.** All 128 of 128 committed mutation patches still applied. One of the five whole runs ended with exit 1, by `commands.spec.ts:156` and `runner-lifetime.spec.ts:277`, not by KK3.
- **ADR 1148.** The spec of the packaged Studio read `RCFD_BIN`, `RCFD_MCP_BIN` and `RCFD_RUNNER_BIN` from the caller. With them set it failed 5 of 5 times, so this was never a random failure. It now deletes the three variables and restores them afterwards. The Studio itself is unchanged. 21 tests were skipped in both runs.
- **ADR 1289.** G7: the test was wrong. Its window of 120 steps lasts about 0.1 s at 1075 to 1415 steps a second, while the Studio reads the step about every 1.2 s. The approved edit makes the failure rarer: 13 of 20 hosted repeats failed without it, 1 of 40 with it. quiet-f995: the test was wrong. Chromium on Linux does not paint a fully transparent window, so 0 of 5 screenshots came, against 5 of 5 with an opaque window. Canvas: the product was wrong. A panel that follows a run swapped its two views under a press and took the focus with it. After the fix 0 of 600 clicks were lost on each system. One lost click of 600 on hosted Windows, before the final code, is not explained.

## Key numbers and limits

- ADR 1289: the runner writes its status every 100 ms. Above about 1200 steps a second one write is more than the 120 steps the test allows.

## Open questions

- **For the maintainer:** F-1164, question 4 of ADR 1289: (a) keep the approved edit of G7, or (b) hold the shown step to a window in time, which does not depend on the speed of the run. The ADR recommends (b), with 40 hosted repeats per system first. At d9f1af34a the ADR records no answer and (b) is not applied.
- **For the lead:** the three whole `npm test` runs of ADR 1289 wait for the lead's word.

> [!warning] Contradiction
> `docs/roadmap.json` (F-1164) still waits for the maintainer's word on the three edits, and ADR 1289 records it as given on 2026-12-22 (addendum 2). The roadmap is applied by the lead.

> [!warning] Contradiction
> ADRs 0835 (lines 232 to 236) and 0853 (lines 276 to 282) propose partial, and `docs/roadmap.json` has F-998 and F-1000 as done. Both ADRs record this as the lead's decision.

> [!warning] Contradiction
> The roadmap note of F-998 speaks of 0 of 8900 refusals in the run. ADR 0835 (line 207) has that figure for the last edits over several runs; its own run is 0 of 4000 per arm (lines 159 to 161).

> [!warning] Contradiction
> The gap of F-1239 (`docs/roadmap.json:13078`) and ADR 1244 (line 256) list `provenance-stall-f1000:66` as without a cause, while F-1004 is done on ADR 0881.

> [!warning] Contradiction
> ADR 0829's row A1 and ADR 0146's rows C1 and C2 are still kept as ignored tests recorded as known misses, although ADR 0865 (lines 301 to 303) shows them passing.

## Related

- [[adr-thread-studio-canvas]], [[adr-thread-studio-ci-job]], [[adr-thread-flaky-tests-and-red-gates]], [[adr-thread-studio-electron]], [[adr-thread-runner-records-and-run-sites]], [[adr-thread-workspace-layer]], [[adr-thread-daily-gate-and-edit-lock]], [[rcfd-runner]], [[studio]], [[gate]], [[adr-thread-studio-engine-entry-points]], [[roadmap-studio-desktop-app]], [[roadmap-quality-docs-and-validation]]
