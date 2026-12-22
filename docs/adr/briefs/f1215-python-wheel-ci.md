# Brief: F-1215 (the lead's message of 2026-12-22, recorded afterwards)

The lead gave this task by message, without a brief file. The agent that did the work copied the message here on 2026-12-22,
after the runs, so that [ADR 1324](../1324-f1215-registration-ci-job-for-the-python-wheel.md) can cite it. The lead gave no size: the fifth value is the sum of the reading list, the others are open.

Branch: f1215-python-wheel-ci
Items: F-1215
ADR: 1324
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 29882

## Goal

> F-1215, ADR 1324, new worktree and branch f1215-python-wheel-ci off origin/main: a CI job that builds the rcfd_py wheel with maturin on Windows and Linux, installs it in a fresh environment and runs the cavity test. Read the acceptance in full and ADR 1171. All building happens on GitHub's machines; no local cargo, this machine is full.
> - Dispatch only (workflow_dispatch), no schedule and no trigger on every push, unless the acceptance asks for it; say what it costs in minutes.
> - Actions pinned by commit as in the other workflows, permissions contents: read, pip packages with pinned versions, no secrets.
> - Upload nothing: the wheel must not be offered for download and nothing goes to a package index. The test log as text is fine.
> - Try it on a branch gate/f1215-python-wheel; you may push that branch and dispatch the workflow there. A workflow file that is not on the default branch may not be dispatchable: then use a temporary push trigger limited to that one branch name and remove it before the final commit, and say so.
> - Register the rows with ADR 1171's limits first. A negative control: a wheel or test that is wrong on purpose turns the job red.
>
> One run on GitHub builds and tests the wheel on Windows and on Linux with both rows of ADR 1171 met, and the job is ready to merge.

## Reading list

- docs/adr/1171-f083-registration-a-pyo3-wheel-and-the-cavity-in-process.md 29882
