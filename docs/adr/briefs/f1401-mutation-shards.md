# Brief: F-1401 (lead, 2026-12-24)

Size (lead): done; 0; 1; 0; 16039

/goal The committed mutations of a pull request run in shards, so that a pull request that selects several hundred patches gets a verdict: shown by the script tests, a split of the 589 patches of batch 20 and one hosted run, or a miss recorded as a miss.

## What is asked

- ADR 1511, item F-1401 "The committed mutations of a pull request run in shards". The pull request of batch 20 selects mode all
  and 589 patches; the job `mutations` of `.github/workflows/pr-check.yml` is one job of at most 340 minutes and gets the
  patches through one environment variable, over the 32 767 characters Windows allows.
- A matrix of shards whose count follows from the number of patches and the measured time per patch (from the logs, not
  guessed), every shard well under 340 minutes, the whole under about 3 hours if the 20 concurrent hosted jobs allow it.
- Each shard finds its own part from the repository or a file. Each selected patch runs in exactly one shard, shown by a test
  over the 589. Patches of one crate and one test binary stay together. The Studio is set up only where a Studio patch runs.
  The verdict is green only if every shard ran as planned and passed. What is selected does not change (F-1195's acceptance).
- If it cannot fit, say so with numbers and options; cut nothing.
- No existing test, golden or mutation patch on main is edited; new tests go into a new file; at least two mutations.
- No local cargo build but single short ones with one job; one hosted run at a time; gate branches deleted afterwards.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
