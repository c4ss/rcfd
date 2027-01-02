# ADR 1925: F-1869 registration: the seconds counted for the planted faults of a pull request

- Status: registered 2027-01-02, before any change to `scripts/pr_check.py`
- Item: F-1869
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1869-shard-seconds`, from main at 3c00bee7f

Size (agent): done; 0; 0; 0; 59073

Brief: [docs/adr/briefs/f1869-shard-seconds.md](briefs/f1869-shard-seconds.md)

## What is wrong

The required check divides the planted faults of a pull request into shards by seconds counted for each crate ([ADR 1511](1511-f1401-registration-the-committed-mutations-of-a-pull-request-run-in-shards.md)). Pull request 1839 selects 818 of them. Its shard 8 was stopped by the limit of 340 minutes with 130 of its 143 judged, all caught (run 53235324874, first attempt). The other Windows shards took 159 to 299 minutes.

The counted seconds are those of 2026-12-24. Since then `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` are built before each fault of the last two crates, and that time was never counted: amendment 2 of ADR 1511 says so.

## Measured beforehand

From the result lines in the logs of all mutation shards of three first attempts: 53235324874 (pull request 1839), 53228215906 and 53209953845. These are 1732 faults on Windows runners. The time in a result line is that of the whole fault: apply, build, failing test, remove. One fault on Ubuntu is among those of `rcfd-cli`. Beside the faults a shard spends about one minute.

| Crate | Faults | Mean (s) | Standard deviation | Smallest | Median | Largest | Counted until now | New |
|---|---|---|---|---|---|---|---|---|
| rcfd-runner | 11 | 300.9 | 102.9 | 249 | 254 | 557 | 32 | 301 |
| rcfd-cli | 13 | 200.7 | 106.4 | 15 | 215 | 413 | 84 | 201 |
| rcfd-workspace | 26 | 192.6 | 116.6 | 47 | 219.5 | 431 | 146 | 193 |
| rcfd-api | 1205 | 173.9 | 84.9 | 1 | 160 | 547 | 152 | 174 |
| rcfd-mcp | 117 | 163.1 | 113.0 | 14 | 97 | 585 | 92 | 164 |
| rcfd-fem | 131 | 81.9 | 25.4 | 3 | 79 | 255 | 70 | 82 |
| rcfd-fv | 124 | 75.1 | 26.4 | 2 | 65 | 267 | 67 | 76 |
| rcfd-mesh | 40 | 47.2 | 13.5 | 29 | 48 | 87 | 48 | 48 |
| rcfd-io | 48 | 44.5 | 38.5 | 22 | 24 | 151 | 39 | 45 |
| rcfd-linalg | 15 | 21.0 | 2.2 | 19 | 20 | 26 | 17 | 21 |

The mean of `rcfd-api` is 166, 170 and 183 s in the three runs, so one run differs from another by about a tenth. `rcfd-particles` has one value (49 s) and keeps its 35. `rcfd-post`, `rcfd-turb`, `rcfd-project`, `rcfd-core`, the Studio and the scripts have none and keep theirs.

GitHub works on more of our jobs at once than the 20 of which the code speaks: on 2027-01-02 the jobs in progress over all runs were counted once, and there were 40.

## Design

- **D1.** `PATCH_SECONDS` takes the column "New": the mean, rounded up.
- **D2.** `MUTATION_SHARDS_MAX` goes from 8 to 12, and its comment gives the count of 40. One pull request then starts at most 25 jobs: 8 of `ci.yml`, 4 of the tests, 12 and the one on Ubuntu.
- **D3.** `SHARD_SECONDS`, the division itself, the selection and the limit of 340 minutes stay.

The list of pull request 1839, divided by hand with each set of constants; minutes of the largest Windows shard. "Counted" uses the means above. "Recorded" uses the time that each fault took in that run, and the mean for the 13 that were not reached.

| Constants | Shards | Counted | Recorded |
|---|---|---|---|
| until now | 8 | 368 | 358 |
| new seconds | 8 | 264 | 310 |
| new seconds | 10 | 218 | 262 |
| new seconds | 12 | 188 | 226 |

So the seconds alone do not reach the aim of 210 minutes, and 10 shards do not either. All 1152 tracked faults of that branch, which the weekly run verifies, count 192 minutes in the largest of 12 shards.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | `test_pr_check_shard_time_f1869.py`: a made-up list with the crates and numbers of pull request 1839, five faults for four test binaries; the largest shard, counted with the means above, which stand in the test | at most 3.5 h | the lead's brief | 2.85 h | 1.2 | code verification |
| T2 | the same list | more than 28 h in all, so that it fills eight shards to the limit | T1 would show nothing with a short list | 33.6 h | 1.2 | code verification (control) |
| T3 | `test_pr_check_shards_f1401.py`, `test_pr_check.py` and the other script tests | unedited, green | no check is dropped | green | exact | unchanged default output |
| T4 | `git apply --check` of every tracked planted fault | none refused | F-1242 | 0 | exact | unchanged default output |

**Planted faults**, both committed: the cap back at 8 (T1 must fail, 4.25 h by hand), and the seconds of `rcfd-runner`, `rcfd-cli`, `rcfd-workspace`, `rcfd-api`, `rcfd-mcp` and `rcfd-fem` back at the old ones (T1 must fail, 3.93 h by hand).

**Decision rule.** Done when every row holds. No limit changes after a run.

**Not covered.** The limit is on counted time. Within `rcfd-api` the faults differ widely, and neighbours in path order are alike, so a shard can take longer than it counts: 226 minutes in the table above, still far from 340. The first large pull request after this one shows the true times.

## Sources

None outside the repository: ADR 1511, and the three runs named above.

## Addendum 1, 2027-01-02: results

The code is as designed. The script tests run on GitHub only, so the self-test job of this item's pull request decides T1 to T3, and its mutation shard the two planted faults. Read here by a script that puts the same made-up list through `split`:

| Row | Limit | Measured | Met |
|---|---|---|---|
| T1 | at most 3.5 h | 2.85 h, 12 shards | yes |
| T2 | more than 28 h | 33.6 h | yes |
| T3 | unedited | no existing test or planted fault is changed | decided by the pull request |
| T4 | none refused | none | yes |

With the cap at 8 the largest shard counts 4.25 h, and with the old seconds 3.93 h: both are over the limit of T1, so the test must fail with either planted fault.

Actual size: done; 0; 0; 0; 59073.
