---
type: source
tags: [adr-thread, studio, ci, testing, flaky-tests, playwright, webgpu, linux]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: the Studio's CI job and its failing tests (F-823, F-1239, F-1241)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (registrations with result addenda, amendments and the lead's answers), 8 ADRs, 2026-11-25 to 2026-12-20.
**How read:** all eight ADRs from the first line to the last (2026-12-22). Of ADR 1289, which belongs to [[adr-thread-studio-reliability]], the addenda and questions only. The logs and reports the ADRs cite were not opened.

The job `studio-web` of `.github/workflows/ci.yml` runs the Electron Studio's unit and end-to-end tests with Playwright on `ubuntu-24.04` and `windows-latest`. Until ADR 0802 it had no engine, so 284 of 880 tests skipped, which Playwright does not count as a failure. Building the engine made them run, and each ADR after that answers a failure this showed: a missing terminal, no graphics card on the hosted machines, a mesh built only to be refused, tests that race, and time limits measured on another machine. Two later items ask for stability itself: F-1239 for the intermittent tests, F-1241 for the weekly Linux run in Docker. None of the three items is done.

## Current state

- **F-823 is partial** in the roadmap, and every one of its five ADRs proposed partial. The job builds the engine, packages the Studio with it and fails on an unregistered skip. The roadmap names what is left: `responsiveness.spec.ts:260` on `windows-latest`, the 20 ms limit of `run-control.spec.ts:268` on Ubuntu, and `a11y.spec.ts:427`, which is not diagnosed. The first two wait for F-991 (a self-hosted runner for timing tests), the third for F-992 (traces kept on failure). Both are todo.
- **The engine is built first** (ADR 0802). The job builds the binaries and the example `f447_bench` in release, with a dependency cache and a limit of 60 minutes. Today's file also builds `rcfd-workspace`, which the ADR did not name.
- **A skip fails the job unless it is accounted for** (ADRs 0804, 0818, 1235). Three kinds pass: a test in `STUDIO_ALLOWED_SKIPS` (8 entries today), a test in `STUDIO_PREMISE_SKIPS` whose reason begins `premise not met:` (1 entry), and any skip whose reason begins with an ADR number. An entry of the allowed list that matches no skipped test also fails the step.
- **WebGPU on the hosted machines** (ADRs 0804, 0818). Ubuntu gets `--ignore-gpu-blocklist --enable-unsafe-webgpu`, which gives a software adapter (SwiftShader, shipped with Electron). Windows gets no switch: with it the views did not draw. So `workspace-first-open.spec.ts:59` skips on hosted Windows with a stated premise.
- **An over-limit mesh is refused without being built** (ADR 0812). `case.facts` takes the cell count from the case's settings first. F-989 (done) extended this to mesh files and the other generators.
- **F-1239 is partial** (ADR 1244). The ADR says that causes were named for 8 of 20 tests; its table names 7 (see the contradictions). The hosted job was green in 0 of 10 runs on Ubuntu and 2 of 10 on Windows, against a limit of 10 of 10 on each. The 30 local runs of the whole suite were not made.
- **What of F-1239 is on main.** The two test edits are, by the maintainer's approval of 2026-12-22 (ADR 1289). The product fixes for the runner's start and for the command palette are not: their commits are not in the history of d9f1af34a. The fix for the canvas panels came from ADR 1289 instead, which advises leaving the one of ADR 1244 out because it still lost 4 of 600 clicks.
- **F-1241 is partial** (ADR 1246). All five runs of the weekly workflow "Studio Linux test (Docker)" had failed. Eight tests are named and left to F-1239. The one change is in `run.mjs`: the summary file now carries its source commit on a hosted runner.
- **The script self-tests job** (ADR 1235, no item) reads a base commit from git and failed on a checkout of one commit. It now fetches the whole history.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0802](../../docs/adr/0802-f823-registration-the-studio-web-job-builds-the-engine.md) | 2026-11-25 (results 2026-11-26) | registration | F-823 | Build the engine in the job so that no test skips for want of it | partial: Windows 880 of 880; Linux container 860 passed, 4 failed, 16 did not run; 3 of 3 mutations seen | 0804 (the four failures) |
| [0804](../../docs/adr/0804-f823-registration-the-four-linux-failures-and-a-skip-step.md) | 2026-11-26 | registration | F-823 | The four Linux failures, and a step that fails on a skip | partial: the four and the 16 after them pass; new: `error-walk.spec.ts:177` over its 60 s, a file refused by Windows, three time limits under load | 0809 (its reading of `error-walk`), 0818 (the empty skip list) |
| [0809](../../docs/adr/0809-f823-registration-error-walk-time-under-webgpu.md) | 2026-11-26 | registration (diagnosis) | F-823 | Where `error-walk.spec.ts:177` spends its time | partial: not in WebGPU; it waits while `case.facts` builds 2,250,000 cells; no code changed | 0812 (the remedy) |
| [0812](../../docs/adr/0812-f823-registration-case-facts-refuses-by-the-counts-estimate.md) | 2026-11-26 | registration (engine) | F-823 | Refuse an over-limit mesh before building it | partial: 0.6 ms instead of 28.7 s; missed only on `npm test` (one 20 ms limit under load, 4 older skips) | |
| [0818](../../docs/adr/0818-f823-registration-the-studio-job-on-the-hosted-runners.md) | 2026-11-26 (read on GitHub 2026-11-27) | registration, 3 amendments | F-823 | The job on GitHub's own runners | partial: Ubuntu passed; Windows 17 failed with the WebGPU switch, 1 failed without it | |
| [1235](../../docs/adr/1235-ci-main-red-registration-script-self-tests-checkout-and-studio-skips.md) | 2026-12-17 | registration (diagnosis + fix) | none | Red CI on main: the script self-tests, and 15 skips on Windows | partial by its letter (the ADR index was not current); 518 tests pass; all 15 skips are records or known misses | |
| [1244](../../docs/adr/1244-f1239-registration-studio-flaky-tests.md) | 2026-12-20 | registration | F-1239 | The intermittently failing Studio tests | partial: 8 of 20 causes named by its own count; hosted 0 of 10 on Ubuntu, 2 of 10 on Windows | |
| [1246](../../docs/adr/1246-f1241-registration-studio-linux-docker-failing-tests.md) | 2026-12-20 | registration | F-1241 | Which tests fail in the weekly Linux Docker run, and why | partial: 8 tests named, no cause shown, no green run made | |

## The causes found, test by test

- **No terminal** (ADR 0804): `claude-code.spec.ts:177` needs `/usr/bin/x-terminal-emulator`. The runner and the image now install `xterm`.
- **A focus read too early** (ADR 0804): `commands.spec.ts:90` read the focus once, one frame before the library gives it back. The control did not reproduce the race. The check now polls for the same value.
- **A process still ending** (ADR 0804): `runner-lifetime.spec.ts:192` looked right after the shutdown. The control found the process in state `D` and gone 500 ms later, so not a zombie, which ADR 0802 had held likely. The clean-up now waits up to 10 s.
- **The engine's queue** (ADR 0809): the Studio asks `case.facts` after every settings change, and the service answers one connection's requests in order. The refusal of the preview therefore waited behind the build of a mesh nobody would see.
- **Two reads of a moving value** (ADR 0818): `workspace.spec.ts:389` read the shown line and the count in separate calls while the run wrote on. The corrected test reads both at once; the old one stays as a skipped record.
- **A label counted as a number** (ADR 0818): `provenance-f828.spec.ts:288` counted the "2" of "WebGL 2" in the fallback label. The corrected test leaves out exactly that label.
- **A checkout without history** (ADR 1235): `test_gate_selection_f1186` reads a commit 709 commits back.
- **An unpainted window** (ADR 1244): `quiet-f995.spec.ts:371` photographs a fully transparent window, which Chromium on X11 does not paint. It failed in 24 of 24 hosted Ubuntu jobs before the edit and in none of ten after.
- **A runner reported ready too soon** (ADR 1244): the start returned before `.rcfd/runner.json` was written (`runner-lifetime.spec.ts:240` and `:259`). Fixed on the branch, not on main.
- **A press cut by a swap** (ADR 1244): a following canvas panel swaps its two views, and a press or the focus landed on the one that was then hidden (`canvas-f1150.spec.ts:167`, `canvas-f1151.spec.ts:193`). The fix on main is the one of ADR 1289.
- **Typed keys lost** (ADR 1244): the command palette's field took the focus one task after the key that opened it (`commands.spec.ts:156`). Fixed on the branch, not on main.
- **A step seen only briefly** (ADR 1244): `runs.spec.ts:231` (G7) looked 13 times in 10 s and missed the short time in which it holds. ADR 1289 took this further: see the contradictions.
- **Cause not shown** (ADR 1244): `run-control.spec.ts:268`, `:324` and `:372`, `responsiveness.spec.ts:260`, `a11y.spec.ts:299`, `:326`, `:403` and `:427`, `provenance.spec.ts:252` and `:379`, `claude-code.spec.ts:177` and `:193`, `provenance-stall-f1000.spec.ts:66`, `structural-run-f990.spec.ts:146`.

## Key numbers and limits

- **Skips before the engine** (ADR 0802): 596 passed and 284 skipped of 880, the same 284 on both systems. All 284 were a missing build.
- **What the job alone does not see** (ADR 0802): without the bench 28 unit tests skip and the job stays green. This is why the skip step exists.
- **Over-limit mesh** (ADR 0812): the refusal took 0.000583 s against a build of 28.712 s, and 7.4 MB of memory against 5,958.2 MB. The estimate equals the built count in 20 of 20 cases, and 44 replies are byte-identical before and after. `error-walk.spec.ts:177` then took 2.7 s on Windows and 2.1 s in the container.
- **The switch on Windows** (ADR 0818): run 45906133164 with it, 17 failed and 806 passed; run 45911324625 without it, 884 passed and 1 failed (`responsiveness.spec.ts:260`).
- **Limits kept** (ADR 0818): 20 ms for the engine's answer to the renderer, 50 ms until it is shown, 100 ms for a task and 150 ms for a frame. None was changed for the hosted machines.
- **The skip step since it was added** (ADR 1235): on `windows-latest` it was reached in 38 of 209 runs on main; 11 passed, all on 2026-11-27, and all 27 after that failed. In the other 171 runs a Playwright test failed first.
- **200 runs of one test alone** (ADR 1244, limit 200 of 200, half of them under load): met by `commands.spec.ts` as a whole file and by `runner-lifetime.spec.ts:240` and `:259`. `canvas-f1150.spec.ts:167` passed 73 of 100 under load, `canvas-f1151.spec.ts:193` 94 of 100 both with and without load. The runs of `runs.spec.ts:231` are invalid: alone, it has no Studio to use. The other 15 tests were not run.
- **Ten hosted runs of one commit** (ADR 1244): `responsiveness.spec.ts:260` failed 7 of 10 on Windows and `run-control.spec.ts:268` 3 of 10 on Ubuntu. Three Ubuntu runs passed every test and failed on a stale `THIRD_PARTY_LICENSES.md`, which was regenerated on main on 2026-12-20 (commit 6939afdab).
- **Linux in Docker** (ADR 1246): `quiet-f995.spec.ts:371` failed 4 of 4 with WebGL, `responsiveness.spec.ts:260` 5 of 6, `runs.spec.ts:231` 2 of 7, `canvas-f1151.spec.ts:193` 1 of 4.
- **A gap in a corrected test** (ADR 0818): the mutation that removes the rule that makes the line follow a live run was not caught by the corrected test. The path by which the line still arrives was not found.

## Open questions

- **For the maintainer:** F-991 needs a machine that they set up (ADR 0818, answer 1). Until then the timing tests stay on hosted machines with their limits unchanged.
- **For the maintainer:** question 4 of ADR 1289, on G7 of `runs.spec.ts`; see [[adr-thread-studio-reliability]].
- **For the lead:** when the runner and palette fixes of ADR 1244 are merged. ADR 1244 says only that they are "not merged yet".
- **Not diagnosed:** why `a11y.spec.ts:427` stays on the quick start after Enter on "Open project…" (ADRs 0818, 1244); why Windows refuses to replace a file in `claude-code.spec.ts:193` (ADRs 0804, 0809). A family of such refusals is explained on [[adr-thread-daily-gate-and-edit-lock]] (ADR 0773), but no ADR here links the two.
- **Answers recorded in these ADRs.** The answers in ADRs 0802, 0804, 0809, 0812 and 0818 were taken by the lead on the maintainer's standing instruction of 2026-11-26 to follow the recommendation. They stand under the heading "Answers of the maintainer", but they are the lead's. The answers in ADR 1235 (2026-12-18 and 2026-12-20) and the hold in ADR 1244 (2026-12-20) are recorded as the maintainer's.

> [!warning] Contradiction
> **What slowed `error-walk.spec.ts:177`.** `docs/adr/0804-f823-registration-the-four-linux-failures-and-a-skip-step.md:274` holds drawing by WebGPU in software to be the likely cause. `docs/adr/0809-f823-registration-error-walk-time-under-webgpu.md:203` measured the page free and the engine busy, on WebGL 2 as on WebGPU. ADR 0804 marked its reading as not shown.

> [!warning] Contradiction
> **How many causes ADR 1244 names.** Its row S1 (line 199) says 8 of 20 tests, with no cause for the other 12. Its table of fixes (lines 189-193) holds 7 tests, and its list of tests without a cause (lines 255-256) holds 14, one of which (`run-control.spec.ts:324`) joined later.

> [!warning] Contradiction
> **Whether the two test edits are approved.** `docs/roadmap.json` (F-1239, gap and note) and `docs/adr/1244-f1239-registration-studio-flaky-tests.md:294` say that 83b19957a and 33875833b are held. `docs/adr/1289-f1164-registration-the-red-studio-web-job-g7-quiet-f995-and-the-following-canvas-panels.md:210` records the approval of 2026-12-22, and both edits are in the tree (`apps/studio-web/tests/e2e/quiet-f995.spec.ts:198`, `apps/studio-web/tests/e2e/runs.spec.ts:275`).

> [!warning] Contradiction
> **Whether looking more often repairs G7.** ADR 1244 (line 277) recommends the edit because `runs.spec.ts:231` failed in none of the twenty hosted jobs after it. ADR 1289 (line 246) finds one failure in 40 repeats with the edit, says that it makes the failure rarer and does not remove it, and calls its own recommendation of it wrong.

> [!warning] Contradiction
> **Whether a cause is known for the Docker failures.** `docs/roadmap.json` (F-1241, gap) and `docs/adr/1246-f1241-registration-studio-linux-docker-failing-tests.md:140` say that no cause is shown for any failing test. `docs/adr/1244-f1239-registration-studio-flaky-tests.md:192`, of the same day, names the transparent window for `quiet-f995.spec.ts:371`, one of the eight.

> [!warning] Contradiction
> **Whether the `studio-web` job has the engine.** The head comment of `.github/workflows/studio-linux-test.yml:3-4` says that the job runs without the engine, so that tests skip there. `.github/workflows/ci.yml:156-160` builds the engine since ADR 0802.

## Related

- [[adr-thread-studio-reliability]] (ADR 1289, F-1164: the red job and the edits of G7, `quiet-f995` and `canvas-f1150`), [[adr-thread-studio-electron]] (the first form of the job, the Linux image, `responsiveness` and `workspace-first-open`), [[adr-thread-studio-canvas]], [[adr-thread-daily-gate-and-edit-lock]], [[adr-thread-linux-against-windows-results]]
- [[doc-test-process]] (section 8 describes the job), [[doc-studio-guardrails]] (the time limits), [[gate]], [[known-miss]], [[mutation-testing]], [[studio]], [[rcfd-runner]]
- [[roadmap-studio-desktop-app]] (F-823), [[roadmap-quality-docs-and-validation]] (F-1239, F-1241)
