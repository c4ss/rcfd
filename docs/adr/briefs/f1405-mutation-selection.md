# Brief: F-1405 (lead, 2026-12-24)

Size (lead): partial; 1; 0; 0; 16039

/goal In a pull request a planted fault runs only where its test was chosen for the change, and a weekly run on main covers them all.

## What is asked

- ADR 1517, item F-1405, on the branch of F-1404, its own draft pull request. The maintainer answered "yes pls do" on 2026-12-24 to:
  "May planted faults in pull requests run only if their test was also chosen for the change, with a weekly run of all planted
  faults on `main` as a safety net (item 78)?"
- A patch selected only because its crate is touched runs only if the test binary of its expect-fail command is in the selection. A
  patch in the diff, or one that patches a changed file, runs always. Mode all and any fault of the selector run all as before.
  A patch whose command names no recognisable test binary (scripts, Studio) runs as before.
- F-1195's place says that its acceptance was changed by this answer.
- A scheduled weekly workflow on main runs every committed patch in shards, when neither the daily nor the weekly gate runs, and
  its red result names the patches not caught. It uses the shard code of F-1401. Both parts reach main together.
- No existing test is edited: if one forbids it, stop.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
