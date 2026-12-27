# Brief: F-1477, why a vent with a loss coefficient of 10 fails with simplec, also with the boundary key

Branch: f1477-strong-vent
Items: F-1477
ADR: 1609
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 114878

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The acceptance of the follow-up strong-vent-with-boundary-key in docs/roadmap/proposals/1587-F-1446.json, word for word, in a draft pull request with green hosted checks.

1. Start at ADR 1587: the loop between flow and lagged pressure at the outlet, and its control, which makes this case worse, so the cause is another one.
2. Name the cause and show it by a control that removes only it, before any repair. A stability estimate of the lagged vent pressure against the flow, checked at K = 1, 2.5 and 10, may be the shortest way.
3. Defaults stay bit-identical. No edit of existing tests or goldens; list them for the lead.
4. Tests hosted only, at most 2 runs at once.
5. In crates/rcfd-fv/src/simple.rs only `iterate` and the flux corrections of simplec matter.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1587-f1446-registration-the-duct-with-a-resistance-outlet-under-the-boundary-key.md 28187
- docs/adr/0102-wave41b-simplec-boundary-compensation-forward-vent.md 26011
- crates/rcfd-api/src/bc_cat.rs 44167
