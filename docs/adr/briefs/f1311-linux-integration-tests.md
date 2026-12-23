# Brief: F-1311 (lead, 2026-12-23)

Branch: f1311-linux-integration-tests
Items: F-1311
ADR: 1380
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 16039

The lead gave this work in two messages, not as a file; the agent filed them here. The lead's words stand under "Task"; the size line and the reading list are the agent's, in the form of
[the briefs](README.md).

The reason in the first message is out of date, as the lead confirmed in the second. F-1191 has run the whole gate on Linux: run 49811006578 of 2026-12-16 at 0c0f3f895, with 122 failed tests, recorded in ADRs 1141 to 1143. F-1191 is a
dependency of this item, and its follow-ups are F-1202, F-1207 and F-1208.

## Goal

/goal Every integration test binary of the full gate run on ubuntu-24.04 at one commit; every failure listed with its cause; each real defect a proposed item with a reproduction; a repeatable way to run it in the process docs, with its cost and a recommendation; the skip list as it would stand today, ready for one decision.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

> F-1311, new, ADR 1380, branch and worktree f1311-linux-integration-tests off lead-batch16-1223 (its present tip): "The integration tests on Linux". Reason: the full gate runs on Windows only and CI on Linux runs only --lib --bins, so nobody knows which of the about 1580 integration test binaries hold there; your run showed three digest tests that fail on the base.
> Acceptance (write it in the brief and the proposal): every integration test binary of the full gate has been run on ubuntu-24.04 at one commit; every failure is listed with its cause in one of these classes: recorded bits that hold on Windows only, a real defect of the product on Linux, a defect of the test, a time limit; each real defect becomes a proposed item with a reproduction; a repeatable way to run it (which inputs, how long, how many machine minutes) is written in the process docs, with a recommendation whether and how often to run it. No recorded value, limit or existing test is edited.
> First look for what exists (F-325, F-857, ADRs on Linux records, the os input of gate.yml). Everything runs hosted: gate.yml with os=ubuntu-24.04 and shards on a gate branch; start it only when gates 51219077974 and 51220926131 are through, so that the landing gates keep their machines. No build here. A schedule or a change of a workflow is only proposed, not made: it costs machine time and is the maintainer's choice.
> /goal Meet it. Brief, registration alone, run, addendum, proposal.

> F-1311: right, my reason was out of date; your scope is accepted. Correct the reason in the brief (F-1191, run 49811006578, 122 failures, ADRs 1141 to 1143) and make F-1191 a dependency. Two additions: (1) check first whether the 6 "beyond tolerance" and the 1 "other" are real defects still open today, since those matter to users; (2) end with the skip list as it would stand at today's commit, row by row with its reason, ready for the maintainer to approve as one decision, and say what a Linux gate would cost and catch with it. The list is not put in force. Waiting for the batch 16b runs as well is right.
