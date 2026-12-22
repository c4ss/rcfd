# Brief: F-854, the repeated runs on windows-latest (the lead's message of 2026-12-22)

The lead gave this task by message, without a brief file. The agent copied it here before the registration
[ADR 1326](../1326-f854-registration-repeated-runs-on-windows-latest.md). The lead gave no size: the fifth value is the sum of the reading
list, the others are open.

Branch: f854-windows-repeats
Items: F-854
ADR: 1326
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 64352

## Goal

> F-854, which is now cheap to close: the repeated runs of both tests on windows-latest by a dispatched workflow on a branch, with ADR 0749's registered number of repeats and limits, own ADR 1326, nothing uploaded but text logs. If a repeat misses, record it and its cause; do not change the limit.
>
> /goal F-854's clause is measured on windows-latest with the registered number of repeats, whatever the result.

## Reading list

- docs/adr/0749-f854-registration-two-wall-clock-limits-measured-so-that-load-alone-does-not-fail-them.md 33396
- docs/adr/0750-f854-registration-i2-times-an-increment-of-a-store-with-spare-capacity.md 30956
