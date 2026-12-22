# ADR 1373: F-992 registration: Playwright traces of failed tests in the Studio's CI

Status: **REGISTERED 2026-12-22, written before any code of F-992 and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f992-traces-on-failure.md` ([the brief](briefs/f992-traces-on-failure.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f992-traces-on-failure` at 727bc508a.
Scratch folder `E:/projects/cfd/w49i-work/f992-scratch`. All runs are hosted.

Size (agent): partial; 0; 0; 1; 120000

F-992 depends on F-823, which is partial. This builds on what exists of it: the `studio-web` job, its two systems, its skip
step and its upload (ADRs 0802, 0804, 0818, 1245). F-823's gap (timing specs that fail on hosted machines) is not touched.

## The acceptance

> Every limit not stated here is registered in the ADR before the run. The studio-web job keeps a Playwright trace of each
> failed test (retain-on-failure) and uploads it as an artifact; the effect of tracing on the timing specs is measured over a
> registered number of runs and stays within a registered bound; a11y.spec.ts:427's failure, where it occurs, is diagnosed
> from its trace.

## What was read

`playwright.config.ts`, `tests/support/{studio,launch}.ts`, `responsiveness.spec.ts`, `run-control.spec.ts`, `ci.yml`, ADRs 0818
and 1244 with its addenda 2 to 4, and the installed `@playwright/test` 1.66.0 (`playwright/lib/index.js`,
`workerProcessEntry.js`, `playwright-core/lib/coreBundle.js`). Nothing was run. Two facts shape the design.

1. **`trace: 'retain-on-failure'` alone does not record the Studio's window.** Playwright's recorder starts a trace in each
   context of `_allContexts()`, and these are the contexts of its three browser types. An Electron application's context is in
   none of them. So the trace of a failed test would hold the runner's part only: the steps with their times, the errors and
   the attachments, and no picture of the page. That meets the words of the acceptance, but `a11y.spec.ts:427` could not be
   diagnosed from it.
2. **Today's report already names a person.** Playwright adds the commit's author and committer, with name and email address,
   to the HTML report when it runs in CI. The artifact `studio-web-windows-latest-c91b451a4` on main has them. The same data is
   in the public commit, but a report does not need it.

## Design

- **`tests/support/trace.ts`** (new), imported by `playwright.config.ts`. `RCFD_TEST_TRACE` unset: nothing is changed, no trace.
  `steps`: the runner's part. `windows`: also the Studio's window, except in the spec files of a list in that module. `all`: the
  window in every file (for the measurement). For the window, `_electron.launch` is wrapped: the context of a started
  application is added to the set that Playwright's recorder reads and announced to it as a browser's context is, and taken out
  when it closes. Playwright then starts, cuts and drops the trace per test itself. This uses names that are not public; the
  version is pinned, and the module stops with an error if they are missing. No spec is edited, and a spec that calls
  `_electron.launch` itself is covered.
- **What the window's trace holds:** snapshots of the DOM before and after each action, console lines and the list of requests.
  No screencast (`screenshots: false`): on a machine without a GPU every frame of it is drawn by the processor. No copies of
  the spec files (`sources: false`): they are in the repository.
- **The workflow** sets `RCFD_TEST_TRACE=windows` in the Playwright step.
- **`captureGitInfo` off** in the config, for the commit and the diff.
- **The small files that name the machine:** `test-results-visual/f832/long-tasks.json`, `test-results-visual/f807/p2.json` and a new
  `test-results-visual/machine.json` (processor, count, memory, system, the image's version) join the upload, from passed jobs too.
- **`scripts/check_studio_artifacts.py`** (new) reads every file that would be uploaded, also inside zip files and inside the
  report's embedded zip, and fails on what is listed below. The upload runs only if it passed.
- **Retention** 7 days instead of 14.

## What a trace can contain, and what the check looks for

| Kind | Where it could come from | The check |
| --- | --- | --- |
| paths | stack lines, file requests, the project folder of a test | allowed: they are the hosted runner's own. A home folder of any user but the image's (`runner`, `runneradmin`) fails |
| user names, email addresses | the commit's author, a home folder | the author's and committer's name and address of the built commit fail |
| tokens | the environment, a request, a page | the exact value of every variable of the check's own environment whose name holds TOKEN, SECRET, PASSWORD, CREDENTIAL or PRIVATE_KEY, the job's `github.token` among them, plain, JSON-escaped, URL-encoded and base64; the known forms of GitHub, cloud and model-service keys, of a private key, and of the checkout's basic credential |
| environment | a dump of the variables | the value of `RUNNER_TRACKING_ID`, which every process of the job inherits and nothing prints |

The message names the file and the kind and never the value. **Limit of the check:** it reads text. Words inside a picture are not
seen; the tests that make pictures show example projects only.

## Measuring the cost

Sides: **N** no trace, **S** `steps`, **W** `all`. Timing specs: the files whose limits are of the order of a frame or a task,
`run-control.spec.ts` (20 and 50 ms) and `responsiveness.spec.ts` (100 and 150 ms). The other limits on durations are 400 ms to 15 s;
they are covered by the whole suite (C4). The three sides run on one machine one after the other, in an order that rotates; a
triple is one unit. The statistic is the median over the triples of side minus N, with its 95 % interval from 10000 resamples of the triples
(seed 992).

Known unreliable lines (ADR 1244 addenda 2 and 4): `stop_run` swings by the frame Chromium waits for after a key press, so that its
interval at 59 pairs was 7 ms wide. With `DeferRendererTasksAfterInput` off it was 0.6 ms wide. The rule is therefore read with the feature off,
and the job's own setting is measured beside it. A wait that ran to its 10 s (the settled-first case) has no value; the pair drops
from that line, and its number is given.

| id / check | limit | source of the limit | estimate | margin | kind |
|---|---|---|---|---|---|
| C1 `run-control`, feature off, 40 triples on each system: each action's received and shown time | the interval's upper end at most 1.0 ms and 2.5 ms | 5 % of the spec's own 20 and 50 ms; a twentieth is below the spread between machines (addendum 4: medians 1.6 to 17 ms) | S 0.1; W 3 ms | S 10; W under 1 | solution verification |
| C2 `responsiveness`, 20 triples on each system: the longest task and the longest held frame of the first pass | the upper end at most 5 ms and 7.5 ms | 5 % of the spec's 100 and 150 ms | S 1; W 20 ms | S 5; W under 1 | solution verification |
| C3 failed runs in C1 and in C2, side against N, each system | one-sided Fisher p at least 0.05 | the usual level | equal | none | solution verification |
| C1b `run-control` as the job runs it, 20 triples on ubuntu | reported, no limit | the known unreliable line | none | none | solution verification |
| C4 the whole suite as the job runs it, 3 runs with the final setting and 3 with N, on each system | no test fails in 2 or 3 of the 3 with traces and in none of the 3 without; the median duration of the Playwright step at most 10 % longer, and the job within its 60 min | the job's limit; 10 % of 20 min | 5 % | 2 | unchanged default output |
| T1 a planted failing test in the job: its artifact holds a `trace.zip` with the runner's steps and snapshots of the window, `playwright show-trace`'s own reader opens it; a planted passing test leaves none | both | acceptance | yes | exact | code verification |
| T2 every failed test of C4 with traces has its `trace.zip` in the artifact; with the window where a window was open and the file is not on the list | all | acceptance | yes | exact | code verification |
| P1 unit tests of the check: a planted token in a plain file, in a zip, in a zip in a zip, in the report's embedded zip, and in each form above; a personal name, address and home folder; the environment's value; a clean folder | each planted one fails, the clean one passes, the value is never printed | the lead's brief | yes | exact | code verification |
| P2 hosted, a test that puts a planted token on a page and fails: the check fails and nothing is uploaded | both | the lead's brief | yes | exact | code verification |
| P3 every artifact of C4 passes the check; and read again on this machine | 0 findings | the lead's brief | 0 | exact | code verification |
| K1 the artifact of a job holds `long-tasks.json`, `p2.json` and `machine.json` with the processor's name; retention 7 days | all | the lead's brief | yes | exact | code verification |
| K2 size of an artifact of C4 | at most 100 MB | a fiftieth of a download that is still quick; today 2 MB | 20 MB | 5 | code verification |
| A1 `a11y.spec.ts`, the whole file with the final setting, 15 times on each system | each failure of `:427` is diagnosed from its trace | acceptance | 0 to 5 failures | - | solution verification |
| X without `RCFD_TEST_TRACE` no trace is made (C4's N) and no existing spec is edited | 0 traces, 0 edits | rule 3 | 0 | exact | unchanged default output |

**The rule for "costs nothing that counts".** For each of the two files, by itself and on both systems together: if W meets C1 (or C2)
and C3, the window is traced there. If W misses, the file goes on the list and keeps S, if S meets the same limits. If S misses too, the
file gets no trace at all. A miss, or an interval too wide to tell, counts as a cost. The workflow's comment names the files on the list and why.
The final setting is what C4, T2 and A1 use.

**Validity.** Each check is run once. A check whose set-up fails before its first value is repaired and started again, and that is
said. A triple in which a side gave no result file is dropped and counted; more than 4 of 40, or 3 of 20, make the check invalid.

## Negative controls and mutation

P1 and P2 are the negative controls of the check; the planted passing test of T1 is that of "on failure". The committed mutation
makes the check skip the insides of zip files; its unit tests must fail (`scripts/test_check_studio_artifacts.mutation.patch`).

## Decision rule

Done if every row with a limit is met and each failure of `:427` in A1 or C4 is diagnosed. If `:427` does not fail in any of these
runs, "where it occurs" is met without a diagnosis, and that is said. Anything else is partial.

## Not covered

The timing specs' failures themselves (F-991, F-1239); a trace of a test run by hand; the content of pictures; macOS.
