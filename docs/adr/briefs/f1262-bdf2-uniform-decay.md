# Brief: F-1262 (lead, 2026-12-22)

Branch: f1262-bdf2-uniform-decay
Items: F-1262
ADR: 1304
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal With BDF2 on a sliding sector a uniform decaying k and omega stays uniform within 1e-10 and equals the frozen sector within 1e-12 at every step, with its cause isolated by a run, the order and flux balance of ADR 1286 kept and Euler runs bit-identical; or the ADR derives the bound that holds.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1262 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1262-bdf2-uniform-decay`, scratch folder
  `E:/projects/cfd/w49i-work/f1262-bdf2-uniform-decay-scratch`.
- Registration ADR 1304 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at the lead's eighth batch (it holds main of 2026-12-22 and F-1211, F-1247, F-1248, F-1252, F-1118, F-1250, not all on main yet). The item is not in this branch's `docs/roadmap.json` yet: the lead enters it under this number. Its acceptance, which is the target: The run US of ADR 1302 with BDF2 on the sliding sector stays uniform within 1e-10 and equals the frozen sector within 1e-12 at every step (ADR 1302 measured 2.98e-10), or the ADR derives why no source volume gives this together with the second order and registers the bound that holds; the order in time and the k flux balance of ADR 1286 keep their limits; Euler runs keep their bits. Isolate the cause by a run before the registration: ADR 1302 names the D6 source volume of ADR 1286 as probable, derived but not shown. Show first which term gives the 3e-10 (source volume, one of the three old levels, the solver's tolerance, the first BDF2 step after Euler), each switched alone on a scratch copy. If the BDF2 sliding step's results change, say which committed rows of ADR 1286 move and by how much; BDF2 with sliding is library only and has no case key yet, so no default changes. If it is met, F-1252's two missed rows are met too: run them again in the same registered run and un-ignore nothing yourself, but report it. 
- If a registered key, reply field or design choice would break an existing test, stop at that step, build and check
  everything else, and report the test, the line and the options. Additive rows of apps/studio-web/capabilities/inventory.json
  and appended enum values are allowed (the maintainer's standing answer of 2026-12-17): regenerate with
  `npm run capabilities` and RCFD_BIN pinned to your own build. Additive schema golden rows are reported as "additive golden edit".
- Never edit an existing test, golden or hash table beyond what this brief names; never re-record `baseline_hashes`;
  defaults keep their bits. An edit this brief does name is its own commit and is listed in the report.
- About ten agents share the machine: release profile, `CARGO_BUILD_JOBS=2`, one cargo command at a time, CARGO_TARGET_DIR
  under your scratch folder. Before a build check the free memory
  (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB"`, in GB): below 8 GB wait and
  look again. A command of more than two minutes runs in the background. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` on the tracked .rs files of each crate you touched (`cargo fmt -p` can fail here with os error 206), clippy of those
  crates with `-D warnings`, `git apply --check` on every tracked `*.mutation.patch`, `python scripts/process_report.py --check`.
- Roadmap proposal `docs/roadmap/proposals/1304-F-1262.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1262-bdf2-uniform-decay` only, `gh workflow run gate.yml --ref gate/f1262-bdf2-uniform-decay -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
