# ADR 1680: F-1595 registration: a session that is running attaches to a project, and two projects have windows at once

Status: **REGISTERED 2026-12-27, written before any code of F-1595 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1595-attach-to-a-project.md` ([the brief](briefs/f1595-attach-to-a-project.md)). Rules: `docs/process/agent-rules.md`, version 10. It is coded after F-1596 (ADR 1681 D8) and needs F-1521 (ADR 1625 D6, pull request 1497).

Size (agent): partial; 0; 0; 2; 250000

## Two different cases, read from the code

| | What happens today | Why nothing is said |
|---|---|---|
| A: the plugin is loaded, the folder is not a project | `rcfd-mcp --project <folder>` ends with 2 and a sentence on stderr | Claude Code marks the server as failed; how much of the reason Claude is told depends on its version and set-up |
| B: the plugin is not loaded | no program of rcfd runs | nothing of rcfd is there that could speak. **This is what the complaint tells of:** the start script loads the plugin by `--plugin-dir`, and Claude was started without it |

The code of rcfd can repair A. B needs an entry in the settings of the folder where Claude is started; see the open questions.

## What Claude Code allows

Read on 2026-12-27 at code.claude.com/docs/en, pages `mcp` and `permissions`, not tried yet:

- A server may change its tools while it is connected and send `list_changed`; Claude Code then reads the list again (`mcp`, "Dynamic tool updates").
- The names of the tools and the server's instructions load at the start of a session (`mcp`, "Tool search").
- A tool whose list entry has `_meta["anthropic/requiresUserInteraction"]: true` is asked for on every call, in every permission mode; no allow rule skips it, and without a person the call is denied (`mcp`, "Require approval for a specific tool").
- Claude Code's own rules and additional folders do not limit what a server opens (`permissions`). So the limit has to be the server's.

## Design

**D1. A server that waits.** With `RCFD_MCP_WAIT=1` in its environment, `--project <folder>` on a folder that is not a project does not end the server. It offers one tool, `open_project {path}`, and nothing else: no session tools and no `create_project`, so it can do less than any server today. The variable is set by the plugin's `.mcp.json`. Without it everything is as before, the refusal with 2 included.

**D2. What it says.** Its instructions, which Claude has from the start: "No rcfd project is open: `<folder>` is not a project folder. Projects below it: a, b. open_project opens one for this session; the person is asked. For a project elsewhere, start Claude in its folder." At most 20 projects, at most two folders deep, links not followed. With none, it says how one is made: `rcfd project init`.

**D3. The person's yes.** `open_project` carries the mark above and `rcfd/needsApproval`. A client that does not know the mark uses its usual question. The answer names the folder, the counts of cases and runs, and the instructions that a server with a project gives.

**D4. The sandbox can only become smaller.** The path must be a project folder inside the `--root` with which the server was started, after links are resolved. Everything else is refused: a path outside, a link that leads outside, a folder that is not a project. After the yes the server's root is that project and no longer the folder above it. A server that waits and has no `--root` opens nothing. No call can name a root.

**D5. Once.** A session has one project until it ends. A second `open_project` is not there, so results of two projects are not mixed in one session.

**D6. Files edited by hand.** The plugin's edit hook protects `cases/`, `runs/` and `designs/` only when Claude was started in the project folder. It would not protect a project that was attached. It therefore also refuses for the nearest project folder above the file, inside the folder of the session. That only takes away.

**D7. Two projects on the screen.** `rcfd-studio` has no lock against a second start, and with ADR 1625 D1 each project gets a Studio of its own, started by its own session. What stands in the way of using two:

- both put a window at the top right, one exactly over the other. Each Studio notes its places in its user folder; a window moves by 32 pixels right and down for each window of another living Studio at that place;
- the title is only the window's name. It becomes `<window> · <project>` as soon as another Studio is open, and is as today otherwise;
- both write the same list of recent projects. A lost line there is a small harm, but the file must stay readable, which is checked.

A session never opens windows of another project than its own.

**D8. The tool list.** `open_project` is in the list of a waiting server only. The list with a project (ADR 1599 D1) and the list without `--project` keep their bytes. It is a new tool because the state it belongs to has no other tool that could take an argument, and because the mark of D3 counts for a whole tool.

## Checks

| Id | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | a waiting server: its list, its instructions, with no, two and 25 projects below | one tool, marked; the words of D2; 20 named | D1, D2 | as stated | exact | code verification |
| P2 | `open_project`, then the list | `list_changed` is sent, and the list equals that of `--project` on that folder | the lead's task | equal bytes | exact | code verification |
| P3 | paths outside the root, by `..`, by an absolute path, by a link or junction, in other letter case on Windows; a folder that is not a project; no `--root` | all refused, nothing read or written there, the server still waits | the lead's task: no wider reach | 0 opened | exact | code verification |
| P4 | after attaching: every tool that takes a path, with a path in the folder above | refused | D4 | 0 reached | exact | code verification |
| P5 | a second `open_project` | an unknown tool | D5 | as stated | exact | code verification |
| P6 | without the variable: exit code, words and bytes of both tool lists | as before | rule 3 | equal | exact | unchanged default output |
| P7 | the hook: a file in `cases/` of a project below the session's folder, one above it, one in no project | refused; allowed; allowed | D6 | as stated | exact | code verification |
| P8 | two sessions, two projects, each `open_window` with no Studio open, in the packaged Studio | two Studios, each with its own window; both drawn; no two windows at the same place; both titles name their project | the lead's task | as stated | exact | code verification |
| P9 | one of the two is closed | the other stays, with its picture and its run | ADR 1625 D3 | as stated | exact | code verification |
| P10 | both open a project at the same time, 20 times | the list of recent projects can be read each time | D7 | 20 of 20 | exact | code verification |
| P11 | a real session of Claude Code in a folder above a project: the sentence is known without a question, the person is asked, the tools are there after the yes; with `-p` the call is denied | all four | the pages above | as stated | exact | code verification |
| P12 | the existing tests; clippy, fmt, type checks, `process_report.py --check` | pass, none edited | rules | pass | exact | unchanged default output |

P11 cannot run in a hosted job, because it needs an account and a person. It is written down as steps for the lead and stays open until someone has done them.

**Planted fault,** committed: the path compared as text, without its links being resolved (P3 must fail).

## Decision rule

**Done** if P1 to P12 are met, the fault is caught and case B is answered. **Partial** if P11 or B is open. **Todo** if P3, P4 or P6 fails.

## Not covered

Changing the project in a session. A project outside the folder where Claude was started: that would widen what the session may reach, and D4 refuses it. One Studio process for two projects. Windows of two projects in one session. macOS.

## Open questions for the maintainer

1. **Case B: may the design workspace load rcfd's project server by itself?** It is a permission: from then on every session started in that folder may ask to use rcfd's tools. (a) Yes, by a `.mcp.json` in the workspace that names the program of the snapshot in use by its full path, written anew by the update script. Claude Code asks the person once before it uses such a file, and `open_project` asks again for the project (recommended). (b) Yes, by installing the plugin for the user: it then loads in every folder on the machine. (c) No: a session without the start script keeps having no tools, and only the workspace's `CLAUDE.md` can tell Claude to say so. Nothing of B is done before the answer.
