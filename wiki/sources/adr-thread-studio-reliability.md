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
**How read:** by digest (title, status, roadmap note, answers), except ADR 1289, whose questions, answers and last two addenda were read in full. Measured numbers are left out for that reason.

Each item here began with one test that failed only in a whole run or under load. The method is the same each time: reproduce the failure with a trace, name the cause, change one thing, and show that taking the change back brings the failure back.

## Current state

- **A popover open after Escape (F-988, F-1000, F-1004, all done).** A key press still in flight opened the provenance popover again after Escape, and Escape did nothing when the focus had been lost. ADR 0881 closed the last of these.
- **A runner started without the caller's handles (F-997, done).** On Windows a runner inherited the pipes of its caller, so a caller that read the output waited as long as the runner lived. The start now passes a list of its three standard handles only. It uses one reviewed unsafe module, `crates/rcfd-runner/src/sys/win_start.rs`, on the maintainer's own word of 2026-11-29. A runner also ends when its project folder is gone.
- **A case file that could not be replaced (F-998, done).** The operating system holds a file for a moment after it is written, and a replace in that moment is refused. A new case file is now written plainly; an existing one is still replaced.
- **The packaged Studio in a test (F-1012, done)** no longer sees the caller's engine variables.
- **The red `studio-web` job (F-1164) is partial.** The maintainer approved three edits of existing specs on 2026-12-22. Two of them hold in 20 of 20 repeats on both systems. The edit for G7 of `runs.spec.ts` passed 20 of 20 on Windows and 19 of 20 on hosted Ubuntu: it makes the failure rarer and does not remove it (ADR 1289, addendum 3). The wider list of flaky tests is F-1239, also partial.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0813](../../docs/adr/0813-f988-registration-a-ctrl-i-pressed-before-escape-reopens-the-popover.md) | 2026-11-26 | registration | F-988 | A Ctrl+I just before Escape opens the popover again | done |  |
| [0829](../../docs/adr/0829-f997-registration-a-runner-without-the-callers-handles-and-its-exit-when-its-folder-is-gone.md) | 2026-11-27 | registration | F-997 | A runner without the caller's handles, and its end with its folder | partial: the inherited pipes still held | [0865](../../docs/adr/0865-f997-registration-windows-start-with-a-handle-list.md) |
| [0865](../../docs/adr/0865-f997-registration-windows-start-with-a-handle-list.md) | 2026-11-29 | registration | F-997 | Windows start with a handle list | done |  |
| [0833](../../docs/adr/0833-f998-registration-the-refused-replace-outside-temp-and-plainly-written.md) | 2026-11-27 | registration | F-998 | The refused replace, outside the temp folder and written plainly | partial | [0835](../../docs/adr/0835-f998-registration-the-plain-write-for-new-case-files-only.md) |
| [0834](../../docs/adr/0834-f998-registration-the-holds-of-a-new-case-file-and-the-plain-write.md) | 2026-11-27 | registration | F-998 | What holds a new case file, and the plain write | partial | [0835](../../docs/adr/0835-f998-registration-the-plain-write-for-new-case-files-only.md) |
| [0835](../../docs/adr/0835-f998-registration-the-plain-write-for-new-case-files-only.md) | 2026-11-27 | registration | F-998 | The plain write for new case files only | done on acceptance; the comparison of holds never showed the cause |  |
| [0843](../../docs/adr/0843-f1000-registration-kk2-under-load.md) | 2026-11-28 | registration | F-1000 | KK2 under load | partial | [0853](../../docs/adr/0853-f1000-registration-kk3-trace-under-load.md) |
| [0845](../../docs/adr/0845-f1000-registration-escape-until-focus.md) | 2026-11-28 | registration | F-1000 | Escape until the focus is right | partial | [0853](../../docs/adr/0853-f1000-registration-kk3-trace-under-load.md) |
| [0850](../../docs/adr/0850-f1000-registration-ra-deterministic.md) | 2026-11-28 | registration | F-1000 | A deterministic form of the reproduction | partial | [0853](../../docs/adr/0853-f1000-registration-kk3-trace-under-load.md) |
| [0851](../../docs/adr/0851-f1000-registration-kk3-whole-run-trace.md) | 2026-11-28 | registration | F-1000 | KK3 traced in a whole run | partial | [0853](../../docs/adr/0853-f1000-registration-kk3-trace-under-load.md) |
| [0853](../../docs/adr/0853-f1000-registration-kk3-trace-under-load.md) | 2026-11-29 | registration | F-1000 | KK3 traced under load | done; KK3 went to F-1004 |  |
| [0871](../../docs/adr/0871-f1004-registration-kk3-escape-with-the-focus-lost.md) | 2026-11-29 | registration | F-1004 | Escape with the focus lost | partial | [0881](../../docs/adr/0881-f1004-registration-adr-0871-rows-run-unamended-on-rx2.md) |
| [0881](../../docs/adr/0881-f1004-registration-adr-0871-rows-run-unamended-on-rx2.md) | 2026-11-29 | registration (re-run) | F-1004 | The rows of 0871 unamended on the second remedy | done |  |
| [1148](../../docs/adr/1148-f1012-registration-packaged-spec-clears-engine-env.md) | 2026-12-16 | registration | F-1012 | The packaged spec clears the engine variables | done |  |
| [1289](../../docs/adr/1289-f1164-registration-the-red-studio-web-job-g7-quiet-f995-and-the-following-canvas-panels.md) | 2026-12-22 | registration | F-1164 | The red `studio-web` job | partial |  |

## Key numbers and limits

- ADR 1289: the runner writes its status every 100 ms. Above about 1200 steps a second one write is more than the 120 steps the test allows.

## Open questions

- F-1164, question 4 of ADR 1289: (a) keep the approved edit of G7, or (b) hold the shown step to a window in time, which does not depend on the speed of the run. The ADR recommends (b); it is not applied.

> [!warning] Contradiction
> `docs/roadmap.json` (F-1164) still waits for the maintainer's word on the three edits, and ADR 1289 records it as given on 2026-12-22 (addendum 2). The roadmap is applied by the lead.

## Related

- [[adr-thread-studio-canvas]], [[adr-thread-studio-electron]], [[adr-thread-runner-records-and-run-sites]], [[adr-thread-workspace-layer]], [[adr-thread-daily-gate-and-edit-lock]], [[rcfd-runner]], [[studio]], [[gate]], [[adr-thread-studio-engine-entry-points]], [[roadmap-studio-desktop-app]], [[roadmap-quality-docs-and-validation]]
