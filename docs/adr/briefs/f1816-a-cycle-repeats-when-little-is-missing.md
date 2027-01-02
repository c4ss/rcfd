# Brief: F-1816, a cycle repeats only when little is still missing

Branch: f1816-repeat-judges-what-is-missing
Items: F-1816
ADR: 1872
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; -; -; -; 27863

The lead gave this work by message, after F-1812 and F-1790. The agent put it on record here, so that the registration has a brief to cite.

/goal In a small case the changes of a cycle that counted as repeated added up to six times the last one afterwards. Behind a key, a cycle counts as repeated only when its last change and the estimate of what is still missing are both within `repeat_tolerance`.

1. The rule of today stays the default, with the same bits.
2. The key asks for at least four passes, since the estimate needs three changes.
3. The first check is the creeping bar of F-1812: the default says repeated at 2.1e-4 in pass 2, with 1.2e-3 to come.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1868-f1812-registration-the-last-pass-of-a-cycle-that-does-not-repeat.md 11350
