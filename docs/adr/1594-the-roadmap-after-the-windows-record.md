# ADR 1594: The roadmap after the decision for windows that Claude opens (record)

Status: RECORDED 2026-12-26 by the lead, from the maintainer's answer of that day. A record of a decision of scope; it registers no
check. The items it enters register their own. It continues [ADR 1532](1532-the-studio-as-windows-claude-opens-record.md); the
research behind it is in [the consequences](../studio-consequences.md).

## The maintainer's answer (2026-12-26)

The lead put five questions with a recommendation each. The answer: "yes to all five, apply the new roadmap".

1. **When the windows have failed.** The limits of section 8 of [the consequences](../studio-consequences.md) are agreed before the
   trial, as [the trial page](../windows-trial.md) states them.
2. **Setting up by hand.** The case file, the command line and changing one value in a window stay. The case editor goes, and it goes
   last.
3. **What the engine always asks the person**, whatever the client's own questions: a run above the budget, a final deletion,
   overwriting changes that the client has not read, and sending pictures or files off the machine.
4. **Where the windows live.** The desktop program first; later one scene directly in the conversation.
5. **The roadmap** is changed as below.

Not part of the answer: moving tests of frozen pages from the required check to a weekly run. That needs the maintainer's approval of
a list by name (F-1239). No test, golden or recorded value changes with this record.

## What changes on the roadmap

Of the 439 items open on 2026-12-24, 399 stay as they are. None of the other 40 was finished before this record.

| What | Items |
|---|---|
| Changed (12) | F-096, F-150, F-267, F-828, F-848, F-985, F-991, F-995, F-1035, F-1126, F-1239, F-1301 |
| Goes on in another item (5) | F-832 in F-1301, F-890 in F-1239, F-974 in F-828, F-981 in F-985, F-1200 in F-1195 |
| On hold (13) | F-737, F-759, F-764, F-768, F-772, F-773, F-785, F-786, F-788, F-793, F-840, F-864, F-1187 |
| Retired (10) | F-092, F-093, F-151, F-264, F-265, F-266, F-293, F-448, F-813, F-830 |

The reason is in the note of each item. The roadmap has no status for retired, held or merged items: they keep the status they had
reached, so the counts of open items still hold these 28.

## New items

| Item | Title in short | When |
|---|---|---|
| F-1456 | every value says whether it can be trusted yet | now |
| F-1457 | text from files is marked as data | now |
| F-1458 | the engine asks before cost, final deletion, an unread overwrite and files that leave the machine | now |
| F-1459 | the MCP server answers with a protocol version that it speaks | now |
| F-1460 | wrong set-ups that the engine must name | now |
| F-1463 | the tool list stays small enough | now |
| F-1461 | what the person said, what the model chose, what is a default | after the trial |
| F-1462 | pictures only by the project's permission | after the trial |
| F-1464 | every feature names its tool, its picture and its refusal | after the trial |
| F-1465 | several clients and the person on one set of windows | after the trial |
| F-1466 | every window as words and by keyboard | after the trial |
| F-1467 | two runs side by side | after the trial |
| F-1468 | structural results in a scene | after the trial |
| F-1469 | step back, tell a story, hand it on | after the trial |
| F-1470 | one scene inside the conversation | after the trial |

"After the trial" means that the maintainer has tried the windows (F-1423) and said go on.

One acceptance differs from the text the maintainer was shown the counts of: F-1458 names all of what answer 3 lists, where its draft
named cost, emptying the trash and files sent to a site.

## Order

First what every pull request waits for: F-1195, F-1239, F-823, F-1196. Then the guards: F-1456, F-1458, F-1460, F-1457, F-1459,
F-1463, with F-1264 and F-1265 (no file outside the project). Beside them the fan (F-1412, F-702) and F-1340 (a runaway run), then F-817
(times measured, which the trial needs) and F-1126 (how a model does with the tools). Until the trial about 55 percent of the effort
goes to the solver, 30 to the product and 15 to the process; this split is a judgement, not a measurement.
