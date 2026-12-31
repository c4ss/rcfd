# Brief: F-1735, a mean that means nothing says so (lead, 2026-12-31)

Branch: mean-without-flow
Items: F-1735
ADR: 1791
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): done; 0; 0; 0; 68953

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/0048-wave26c-post-catalogue-export.md 19097
- crates/rcfd-post/src/stats.rs 7569
- crates/rcfd-post/src/monitors.rs 17255
- crates/rcfd-post/src/convergence.rs 8519

## Task (the lead's message, shortened)

> `mass_weighted_average` on an opening gives a value far outside those of the gas while the net flow passes through zero (sum phi q / sum phi). The value must say that it means nothing instead of misleading: empty in the csv, null in JSON, and a word in the text, when |sum phi| is small against sum |phi|. Choose the limit with a reason, register it first; no change where the flow is one-way, bit for bit. Look at who reads these values (stop criteria, Studio charts) so that an empty value breaks nothing. No existing test edited.

## Goal

The task, as ADR 1791 states it.
