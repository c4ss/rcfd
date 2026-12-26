# Brief: F-1458 (lead, 2026-12-26)

Branch: f1458-person-release
Items: F-1458
ADR: 1596
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): partial; 0; 0; 0; 26298

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A scripted client cannot, in any way the record lists, start a run above the project's budget, delete for good, overwrite a change of the person that it has not read, or send a file off the machine without the person's release; a project without a budget starts runs as before; in a draft pull request with green hosted checks.

## Reading list

- AGENTS.md 462
- docs/process/agent-rules.md 3760
- docs/process/tolerances.md 744
- docs/adr/1594-the-roadmap-after-the-windows-record.md 1056
- docs/studio-consequences.md 4319
- docs/windows-trial.md 1579
- docs/adr/1250-f1034-registration-landing-case-revisions-and-the-start-run-gate.md 9400
- docs/adr/0736-f829-proposal-a-project-trash-with-restore-and-compare-and-set-for-settings-set.md 4978

In part: `docs/adr/0739-f848-proposal-run-sites-a-remote-simulation-service-for-the-studio-cli-and-mcp.md` (6000 of 12766), and the code of `rcfd-workspace`, `rcfd-mcp`, `rcfd-runner` that starts runs.

## Task

F-1458, ADR 1596; the acceptance is in `docs/roadmap.json`, the reasons in `docs/studio-consequences.md`, sections 3 and 4. One mechanism for all four questions. Only the person releases, by a command in a terminal or in the Studio; the record says plainly what the engine can and cannot prevent. Two pull requests: first the mechanism with the budget, then the other three questions and the Studio line. The estimate in a request says how it was made and gives a range; the list of requests says so when nothing is open and names where the budget is set. An existing test or golden that must change is not touched: the exact lines go to the lead, who puts them to the maintainer.
