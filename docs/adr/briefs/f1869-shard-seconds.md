# Brief: F-1869, the seconds counted for the planted faults of a pull request (lead, 2027-01-02)

Branch: f1869-shard-seconds
Items: F-1869
ADR: 1925
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 59073

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1925](../1925-f1869-registration-the-seconds-counted-for-the-planted-faults-of-a-pull-request.md).

## Goal

No shard of the planted faults of a pull request as large as number 1839 counts more than 3.5 hours.

## Reading list

- scripts/pr_check.py 21218
- scripts/test_pr_check_shards_f1401.py 10211
- .github/workflows/pr-check.yml 8978
- docs/adr/1511-f1401-registration-the-committed-mutations-of-a-pull-request-run-in-shards.md 18666

## Task

Measure the seconds of one planted fault for each crate from all shards of that pull request and of another large one that has ended. Put the means into `scripts/pr_check.py`, and raise the number of shards from 8 to at most 12 if the numbers ask for it. Add a test that holds the goal, with its planted fault. `test_pr_check_shards_f1401.py` and its faults stay unedited. No check is dropped or shortened, and no time limit is raised.
