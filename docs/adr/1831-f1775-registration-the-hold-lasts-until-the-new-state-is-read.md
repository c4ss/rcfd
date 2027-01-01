# ADR 1831: F-1775 registration: the hold lasts until the new state is read

Status: **REGISTERED 2027-01-01, written before any code of F-1775 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1775-the-hold-lasts-until-the-new-state.md` ([the brief](briefs/f1775-the-hold-lasts-until-the-new-state.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 123823

A person stops a replay with the slider. In the other window the replay can go one snapshot further, after the person's key.

## What was found, before this registration

Check C9 of ADR 1552 failed in the Windows job of run 53084010924: the other window showed snapshot 8 of the replay 153 ms after the key, and the place the person chose after 262 ms. The limit is 100 ms. That change was not in the Studio.

The logs of 43 finished jobs of the last runs:

| | Ubuntu, 22 jobs | Windows, 21 jobs |
|---|---|---|
| the other window first shows the chosen place | 55 to 100 ms after the key, median 78 | 166 to 406 ms, median 253 |
| jobs in which it showed one more snapshot of the replay after the key | 4, after 3, 35, 43 and 45 ms | 1, after 153 ms |

In the failed job the two windows changed at most 5 ms apart during the replay (C8). So the way from window to window is fast, and 153 ms is no slow delivery of something older.

**The cause, from reading the code and these logs; no run has shown it yet.** ADR 1552 D7 says that no window shows a further state until the engine knows of the touch. `ProjectSession.byHand` holds the states back, runs the command, and lifts the hold when the command has ended. Only then it reads the windows again. A read of the replay that was under way, or a state for which the last page says "ready" just then, is complete at that moment and is shown, although it is from before the key. Row A1 must show this on the code of today; if it does not, the cause is another one and the repair is not merged.

## Design

**D1.** The hold is lifted after the windows have been read again, not when the command has ended. The reads follow one another, so the state that counts then is of a later moment than the command.

**D2, the hold always ends.** It is lifted when the command fails, when it throws and when the new read fails. On lifting, a state that is waiting is shown if all pages are ready for it; else the time that windows wait for the slowest (5 s) begins again. Without this a window could stay as it is for ever: today the timer that runs out during a hold is not started again.

**D3.** After the hold a replay goes on by itself, also when the new read has failed: the next snapshot is asked for as after any other state.

Nothing else changes: not the order of the commands, not the page that the person touched, no limit and no existing test.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | the session with a stand-in for the engine, two pages, a replay; the command ends while a state of the replay waits for the second page, which then says ready, before the new read is done | no state from before the command is shown after it began; the next one shown has the place chosen | ADR 1552 D7 | as stated | exact | code verification |
| A2 | the same with a read of the replay under way when the command ends | as A1 | ADR 1552 D7 | as stated | exact | code verification |
| B1 | the new read fails; the command is refused; the command throws | the next state that is read is shown | D2 | as stated | exact | code verification |
| B2 | a page never says ready: the time to wait runs out during the hold, and the hold is lifted after it | the state is shown after the time to wait, 50 ms in this test, and not during the hold | D2 | as stated | exact | code verification |
| B3 | the new read fails during a replay | the replay goes on | D3 | as stated | exact | code verification |
| C | the existing tests of the Studio, C8 and C9 among them; type checks, lint, `process_report.py --check` | pass, none edited | rules | pass | exact | unchanged default output |

**Planted faults,** committed. M1: the hold is lifted when the command ends, as in the code of today (A1 and A2 must fail; this is also the proof of the cause). M2: the time to wait is not started again when the hold is lifted (B2 must fail).

## Decision rule

**Done** if A1 to C are met and both faults are caught. If M1 is not caught, the cause above is wrong and this is **todo**.

One run with C9 passed proves little here: it passed in 42 of 43 jobs before. A1 and A2 are the proof.

## A finding that is not repaired here

On Windows the other window shows the place that the person chose 166 to 406 ms after the key, on Ubuntu after 55 to 100 ms. In between are the start of a process of the engine for the command, a new read of the windows, and the load of both pages. Which part takes how long is not measured. C9 does not judge this time. D1 does not add to it, since the chosen place never came before the new read.

## Not covered

- That time itself.
- The sampling of C8 and C9 in the test, which is another question.

## Addendum 1 (2027-01-01): results

Jobs of pull request 1758, runs 53096587659 and 53096587589.

| Row | Ubuntu | Windows |
|---|---|---|
| A1, A2 | met | met |
| B1, B2, B3 | met | met |
| C | met, 1273 tests passed | met, 1264 tests passed |

**Planted faults** (on Windows): M1 caught by A1 and A2, M2 by B2. So the cause is shown: with the hold lifted as the command ends, the old state is drawn. By the decision rule the item is **done**.

**C9 after the change:** the chosen place came to the other window after 78 ms on Ubuntu and 257 ms on Windows, and no older one came after the key. Fifteen more runs of the file on Ubuntu (run 53102545354) gave 57 to 74 ms and no older one. Before the change an older one came in 5 of 43 jobs, so these few runs agree with the repair but do not prove it; A1 and A2 do.

The finding about the time on Windows stays open.
