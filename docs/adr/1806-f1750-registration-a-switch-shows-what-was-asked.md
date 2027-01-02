# ADR 1806: F-1750 registration: a switch shows what was asked of it

Status: **REGISTERED 2026-12-31, written before any code of F-1750 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1750-a-switch-shows-what-was-asked.md` ([the brief](briefs/f1750-a-switch-shows-what-was-asked.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 86326

A person puts the pin on a window and takes it off again at once. The window stays pinned: the second click is lost.

## What was found, before this registration

Check K14 of F-1521 went red once in run 53017860341. Its trace shows the second click 65 ms after the first, and the button still not pressed at that time. The button shows the pin as the engine last told it, and a click sends the opposite of what the button shows. The engine's answer takes a process start and a read of the windows, so "on" was sent twice.

The switches of the windows of a scene, of curves and of a chart, all of them:

| Switch | Shows | Lost click |
|---|---|---|
| Keep this window open (all three windows) | what the engine last told | yes |
| Follow readings (scene) | what the engine last told | yes |
| Loop (clock) | what the person chose, at once | no |
| Live, Play and Pause (clock) | the person's hand until the engine has it (ADR 1552 D7) | no |

## Design

**D1.** A small helper, `Asked`, holds what the person asked of a switch until the engine says the same. The switch shows it, and a click asks for the opposite of what the person has asked last, whatever the page has drawn.

**D2.** One request at a time. Two at once would be two processes of the engine, and either could be the last. What is asked while a request is under way is sent after its answer, and only if it differs from what was sent.

**D3.** When the engine refuses, the switch shows the engine's word again, with the reason as today. When it has accepted and does not say the same within 2 s (another has changed it since), the engine's word counts too.

**D4.** The pin and Follow readings use it. The clock keeps its own (`Hand`): it holds a place and states that are older than the touch, which a switch does not have.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | the helper alone: two and three presses during one request; a refusal; an acceptance that is never told | shown at once; requests in order, never two at a time, none that changes nothing; the engine's word after a refusal and after 2 s | D1 to D3 | as stated | exact | code verification |
| S2 | the packaged Studio: two clicks on the pin, 10 ms apart; the same on Follow readings | pressed and not pressed right after each click; 3 s later the button and the engine have the first state again | D1, D4 | as stated | exact | code verification |
| S3 | the existing tests, K14 among them; type checks, lint, `process_report.py --check` | pass, none edited | rules | pass | exact | unchanged default output |

**Planted faults,** committed: M1, the pin shows the engine's word (S2 must fail); M2, a request does not wait for the one before (S1 must fail).

## Decision rule

**Done** if S1 to S3 are met and both faults are caught. **Todo** otherwise.

## Not covered

- The switches of the settings pages, which are not in these windows.
- Two people at one project: the last request counts, as today.

## Addendum 1 (2027-01-01): the results

Commit 08cf0a5f4, runs 53052651316 (Studio on Linux and Windows) and 53052651377 (tests and planted faults): **S1, S2 and S3 are met on both systems.** Both planted faults are caught: with M1 S2 fails, with M2 two cases of S1. No existing test was edited. The item is **done**.
