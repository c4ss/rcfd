# Brief: F-1041 (lead, 2026-12-22)

Branch: f1041-ply-stresses-in-solid-case
Items: F-1041
ADR: 1293
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal A layup section of the solid case file reports ply stresses in material axes at the bottom and top of every ply and, with strengths, the maximum-stress, Tsai-Hill and Tsai-Wu indices with reserve factors, in the report and the .vtu; F-428's coupon at 15, 30, 45 and 60 degrees agrees within 1e-10, F-591's rotating [0/90]s strip gives its radial membrane force within 1e-8, F-709's torque-free centrifugal term is an opt-in key within F-709's limit, unusable strengths are refused at the key, and a case without the keys keeps its bytes.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1041 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1041-ply-stresses-in-solid-case`, scratch folder
  `E:/projects/cfd/w49i-work/f1041-ply-stresses-in-solid-case-scratch`.
- Registration ADR 1293 first and alone, naming every check and limit before any run, each limit with its source.
- Your branch starts at a local main, not yet pushed, that holds F-1040 (`[shell_sections.<name>]`, ADR 1288 with addendum 2), which you wrote: the table is read beside the schema in `solid_case/shell_sections.rs`. Read ADRs of F-428, F-591 and F-709. Keep the new keys in the same module and beside the schema; the schema row and registry entry stay held with those of the other tables. The keys of the acceptance: output of ply stresses, strengths of a ply material, the criterion, and the torque-free centrifugal term of F-709 as an opt-in key of the centrifugal load. If that last key must go into the schema of an existing table and an existing test breaks, read it beside the schema too and say so. The Tsai-Hill failure stress of a coupon is reached by scaling the load with the reserve factor: say in the registration how the reserve factor is defined for each criterion (load factor to failure; Tsai-Wu's quadratic root) and its source. A request that a shell case cannot answer is named in `warnings`, as in addendum 2. Large meshes: the per-ply cell data of the .vtu must stay bounded; decide the arrays by name.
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
- Roadmap proposal `docs/roadmap/proposals/1293-F-1041.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1041-ply-stresses-in-solid-case` only, `gh workflow run gate.yml --ref gate/f1041-ply-stresses-in-solid-case -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
