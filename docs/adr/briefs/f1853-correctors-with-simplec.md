# Brief: F-1853, simplec with correctors says which key it needs (lead, 2027-01-02)

Branch: f1853-correctors-with-simplec
Items: F-1853
ADR: 1909
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 21002

The lead gave this work as messages; the agent filed it here in its own words. The reading list is the agent's.

Registration: [ADR 1909](../1909-f1853-registration-simplec-with-correctors-says-which-key-it-needs.md).

## Goal

A user whose `simplec` run with correctors diverges on slanted cells is told the key that cures it, if possible before the run.

## Reading list

- docs/adr/0050-wave27b-robustness-adaptive-stepping.md 21002

## Task

Find out which correctors setting diverges on joined ends but not with an inlet and an outlet. Correct the message at the divergence. See whether the check of a case can say it beforehand as SV341; only if no existing test of ours newly warns with a changed result.
