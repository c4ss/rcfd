# Brief: F-1197 (lead, 2026-12-24)

Size (lead): partial; 1; 0; 2; 16039

/goal The repository says how work reaches main by a pull request, who owns the goldens, and which settings only the maintainer can make.

## What is asked

- ADR 1512, item F-1197, on the branch of F-1405, a draft pull request of its own.
- A CODEOWNERS file for `crates/rcfd-api/tests/baseline_hashes.rs`, the goldens, `docs/process/exceptions/` and the paths of
  existing tests that the registration lists, with a script test that each pattern matches the files meant and no source file.
- `docs/process` states the process of ADR 1144 and the settings of main; the agent rules and the lead's process name the pull
  request as the route. `scripts/push_main.py` stays until a week of merges has gone through pull requests, on the maintainer's word.
- What does not work as ADR 1144 assumed, with GitHub's own pages: the approval of one's own pull request, the merge queue, the push
  of the roadmap job. What the setting for unattributed changes does. The chain of pull requests and its one danger.
- The exact list of required checks, and a script test that each name is produced by a workflow on a pull request to main, with
  the Windows unit tests as the negative control. How the Windows unit tests are covered instead.
- The Studio's two jobs are not required until they are reliable: name what they need.
- Changing a setting of the repository is the maintainer's alone.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
