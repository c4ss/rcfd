# Brief: F-1195, the pull request required check

Written by the lead on 2026-12-17, after the work: this item was issued on 2026-12-16 by a message to its agent and no
brief file was committed then. This file records what that message asked, so the registration (ADR 1168) has a brief to cite.

Size (lead): partial; 1; 0; 1; 16039

/goal Meet the acceptance of the roadmap item as written in docs/roadmap.json on branch f1195-pr-required-check, registering ADR 1168 first and alone, and hand back with a hosted gate result.

- Base: batch 4's head 58195c682 (stacked on an unmerged batch, the first items issued that way).
- Task: Build the pull-request workflow and its selector script with script tests, prove it on a draft pull request, change no repository setting, close the draft without merging.
- Rules: AGENTS.md and docs/process/agent-rules.md in full; registration first and alone; push only the gate branch; merge nothing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
