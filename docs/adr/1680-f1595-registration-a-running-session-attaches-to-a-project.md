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

## Answer of the maintainer and case B (2026-12-27, before any code)

Question 1: **(a)**. The lead relayed it with its record (point 53, approved 2026-12-27 18:16 UTC): a `.mcp.json` in the design workspace that names the project server of the snapshot in use by its full path, written anew by the update script; not the plugin for the whole user; only projects inside that folder; the person is asked for each project.

The workspace is not in this repository and a session may be working there, so the lead writes both files, and only once the snapshot in use has the waiting server of D1. An older `rcfd-mcp` ends with 2 on this folder, and Claude Code then shows a server that failed.

**B1. The file** `.mcp.json` in the workspace folder; `<workspace>` is its full path with `/`, `<id>` the snapshot in use:

```json
{
  "mcpServers": {
    "rcfd": {
      "type": "stdio",
      "command": "<workspace>/rcfd/snapshots/<id>/bin/rcfd-mcp.exe",
      "args": ["--project", "<workspace>", "--root", "<workspace>"],
      "env": { "RCFD_MCP_WAIT": "1" }
    }
  }
}
```

Full paths and no variable: the page on MCP says that `CLAUDE_PROJECT_DIR` is not set where a `.mcp.json` of a project is expanded.

**B2. The change of `update-rcfd.ps1`:** `Set-Current` writes the file after the pointer, so that `-Use` and an update both do it. It leaves the file alone when the snapshot does not have the waiting server, and takes away one that names an older snapshot:

```powershell
function Set-Current([string]$id) {
  if (-not (Test-Path (Join-Path $store "$id\bin\rcfd.exe"))) { throw "There is no complete snapshot $id." }
  Set-Content -Path $pointer -Value $id
  # Claude started in this folder gets rcfd's tools: it may open one project below it, and asks for each (ADR 1680 D1).
  $file = Join-Path $PSScriptRoot '.mcp.json'
  $server = Join-Path $store "$id\bin\rcfd-mcp.exe"
  if ((& $server --help | Out-String) -match 'RCFD_MCP_WAIT') {
    $here = $PSScriptRoot -replace '\\', '/'
    [ordered]@{ mcpServers = [ordered]@{ rcfd = [ordered]@{ type = 'stdio'; command = $server -replace '\\', '/'
      args = @('--project', $here, '--root', $here); env = @{ RCFD_MCP_WAIT = '1' } } } } |
      ConvertTo-Json -Depth 5 | Set-Content $file
  } elseif (Test-Path $file) { Remove-Item $file }
  Write-Host "In use: $id. Close Studio and Claude and start them again to change over."
}
```

So `rcfd-mcp --help` names the variable; that is part of D1 and of check P1.

**B3. What is not known** and belongs to P11: whether a session that `start.ps1` starts in `projects/<name>` reads the `.mcp.json` two folders above. If it does, it has the plugin's server with its project and a second one that waits and can open another project after the person's yes. The page counts a plugin's server as a duplicate only when the command is the same, and here it is not. In a session with `-p` such a file is used without the question; `open_project` is then denied, so nothing opens.

## Amendment 1 (2026-12-27, before any code): five points the code needs

**A1. When it waits.** Only when the folder is there and holds no `rcfd-project.json`. A folder that is not there and a project that cannot be read are refused with 2 as today, also with the variable: neither is a folder that waits for a project. `--canvas` and `--screens` belong to a Studio with a project, and with them the server does not wait. Started with the variable in a folder that is a project, the server is that of today.

**A2. One sentence for every refusal of D4.** `open_project` answers the same words for a path outside, a path that is not there and a folder that is no project, so that it does not tell what lies outside the root. On Windows a path to another machine (`\\server\share`) is refused by its form, before the system looks for it, unless the root itself lies there. A relative path starts at the folder of `--project`. The root itself may be opened, once it has become a project.

**A3. The step of D7.** Counting the windows of the others lets two Studios come to the same step when windows open in turn. Instead each Studio takes the lowest free step at a place and keeps it as long as it has a window there. A step is a file in the user folder made with "only if it is not there", so two Studios that start at once cannot both have it; the file of a program that no longer runs counts as free. Two windows of the same Studio at one place lie over each other as today. The step goes to the inside of the screen (32 pixels per step, left at the places on the right, up at those at the bottom): to the right and down, as D7 says, would push the window's close button off the screen at the place that is used when none is named.

**A4. The hook in case B.** The hook of D6 is part of the plugin. A session that has the tools by the `.mcp.json` of case B alone has no hook, so Claude Code's own rules, and not rcfd, decide about edits by hand in `cases/`, `runs/` and `designs/`.

**A5. The texts of B1 and B2** were read against the code to be written: both hold. `<workspace>/projects/<name>` is two folders deep and so is named in the instructions.

## The steps of P11 (2026-12-27, not done yet)

For a person with a Claude account, once the snapshot in use has the waiting server and the workspace has its `.mcp.json`:

1. Start `claude` in the workspace folder, without the start script, and accept the server when Claude Code asks. Ask "is an rcfd project open?": the answer names the projects without a tool call.
2. Say "open projects/<name>": Claude Code asks for `open_project`, also after an earlier yes to the server. Say no once: nothing is open. Say yes: `project_info` answers, and `list_runs` is there.
3. Ask for a project outside the workspace: refused, with the words that Claude is to be started there.
4. `claude -p "open projects/<name> with open_project"` in the workspace: the call is denied.
5. Start a session by `start.ps1 <name>` and list the servers with `/mcp`: is the workspace's server there too (B3)?

## Amendment 2 (2026-12-27, nothing of B is written yet): the server beside the Studio, and the start script

**A5 was wrong about B1.** The project server starts the Studio only when it lies in one, at `<studio>/resources/bin` (ADR 1625 D5). The snapshot has the programs twice: in `bin/`, where the server finds no Studio, so `open_window` is refused when none is open, and in `studio/resources/bin/`, where it does. B1 and B2 therefore name the second:

- B1: `"command": "<workspace>/rcfd/snapshots/<id>/studio/resources/bin/rcfd-mcp.exe"`
- B2: `$server = Join-Path $store "$id\studio\resources\bin\rcfd-mcp.exe"`

**The start script** `start.ps1` changes with F-1546 (ADR 1625 G2), for the same reason and because the main window it hides is no longer there: what it would minimise now is a window of Claude or the small one.

- The line of the search path becomes `$env:PATH = "$snap\studio\resources\bin;$env:PATH"`, so that the plugin's server and hook are those beside the Studio.
- Everything from the comment "Only the screens that Claude opens" to the end of the `foreach` goes. In its place: `if ($StudioOnly) { Start-Process "$snap\studio\rcfd-studio.exe" -ArgumentList "`"$folder`""; return }`. With Claude no Studio is started: the first `open_window` does it.
- The last line loses its `if (-not $StudioOnly)`.
- The comments at the top: `-StudioOnly` shows the windows that Claude has left open, or how it opens one.

`watch.ps1` uses `tools\watch.py` alone, starts no Studio and stays as it is.

## Amendment 3 (2026-12-28): the step of A3 without removing a file

The first full run of the pull request failed an existing test that lets no Studio code remove a file beyond a fixed list, and A3's step was a file that is removed when it is given back. Now Studios only add lines to the file of a step: the process id when one asks for it, the same with a minus when it gives it back. The first running program that has asked and not given back has the step. Of two that start at once both read the same order, so they still cannot both have it. A file above 64 KiB whose step nobody has begins anew; only two Studios that do this at the same moment could stand at one step, one window over the other. Everything else of A3 stays.
