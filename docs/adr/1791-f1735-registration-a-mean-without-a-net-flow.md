# ADR 1791: F-1735 registration: a mean weighted with a flow that cancels has no value

Status: **REGISTERED 2026-12-31, written before any code of F-1735 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1735-a-mean-without-a-net-flow.md` ([the brief](briefs/f1735-a-mean-without-a-net-flow.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 68953

The complaint: on an opening whose flow turns round, `mass_weighted_average` gives tens of thousands of kelvin for a gas near room temperature while the net flow passes through zero.

## What it does today (read from the code)

The value is `sum phi q / sum phi` over the faces of the patch. Only a net flow below 1e-12 of `sum |phi|` is refused (`stats.rs`; the mean of a section in `section.rs` has the same number). With flow both ways the weights have both signs, so this is no mean of the values any more.

With `P` leaving, `B` coming back, `B < P`, and `q` between `q_min` and `q_max`, the value can lie outside that range by up to `B / (P - B) (q_max - q_min)`. With `r = |P - B| / (P + B)` that is `(1 - r) / (2 r)` times the spread: 0 at `r = 1`, 1 at `r = 1/3`, 4.5 at 0.1, 50 at 0.01.

Who reads the values:

| Reader | A value that is missing or null today |
|---|---|
| `monitors.csv` | a step without a sample is an empty cell |
| `monitors.json`, `monitors.get` | a step without a sample is not in `x` and `y`; the format allows numbers only, and `rcfd report` refuses another |
| the `iteration` event, `residuals.jsonl` | a report that failed is left out; `null` is read as "no value" by `read_residuals`, the charts of the windows, the Studio's series and the extremes of `seek` |
| `metrics.json` | the last `y` of `monitors.json`, for each name in the last line: with a gap at the end this is an older step's value |
| `reports.get`, a study's row, a design's notes | the text of the error |
| the HTML report | the row is left out without a word |
| stop conditions | they look at the samples there are: with a gap, at old ones as if they were of this step |
| the thinning of long series (`decimate_minmax`) | a bucket that begins with a missing value loses its least and greatest value |
| means over iterations | the samples there are |

## Design

**D1. The limit: no value when `|sum phi| < sum |phi| / 3`,** also when all are zero. From there on the number can lie further outside the values on the patch than these are apart, so nothing about the gas can be read from it. That is a property of the formula and needs no knowledge of the case. At or above it the value is what it is today, computed by the same operations. With a one-way flow `|sum phi|` is `sum |phi|` but for rounding, so nothing changes there. Not taken: a limit near zero such as 0.01, which still lets a number through that is 50 spreads off; and a test whether the value lies in the range, which would hide a wrong number only when it is seen to be wrong and keep the same number a step later when it is inside by chance.

**D2. The words:** "no value: the net flow through <patch> is <n> % of the flow both ways, less than a third; a mean weighted with it says nothing about <field>". It is the error of the report, so `reports.get`, studies and designs have it. The HTML report has a line for it in its summary.

**D3. JSON and csv.** The `iteration` event has the report with `null`, and so have `residuals.jsonl` and `metrics.json`; `metrics.json` takes no older step's value. In the csv the cell is empty. In `monitors.json` the step has no sample, as its format has it for every report without a value. A report that fails for another reason is left out as today.

**D4. Stop conditions.** A condition on a report is judged on its samples since the last step without one, and is not met at a step without one. For a report with a sample at each step nothing changes.

**D5. Thinning** takes a bucket's least and greatest value among those there are. Without missing values it picks the same points as today.

**D6. The mean of a section** (`sample_field`, `mean_mass`) keeps to the rule of the report, as ADR 1682 D5 has it: null below the same limit.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| N1 | the function on a patch with fluxes set by hand: one-way, r = 0.5, just above 1/3, just below, 0, all zero | the value equal to the bits of the same sums done in the test; no value for the last three | D1 | as stated | exact | code verification |
| N2 | a value just above the limit and the bound `(1 - r) / (2 r)` spreads, over 1000 random fluxes and values | never further outside than the bound; below r = 1/3 some are further out than one spread | D1 | as stated | 1e-9 relative | code verification |
| N3 | a run whose opening has two faces with `s + 1` and `s - 1` m/s, `s` from 2.75 down to -3 in steps of 0.25; the report of `ux` there | `s + 1/s` at each step but `s` = 0.25, 0, -0.25, which have no value | D1, by hand | rounding | 1e-12 relative | code verification |
| N4 | that run: csv, `monitors.json`, the event, `reports.get` words, the HTML report | an empty cell; no sample and read again by `from_json`; `null`; the words of D2 | D2, D3 | as stated | exact | code verification |
| N5 | that run with a stop condition "below 2.55", judged from the first step without a value on (`s` = 0.25; the sample before it is 2.5) | not stopped at the three steps without a value; stopped at the next one, whose value is -2.5 | D4 | step 14, not 11 | exact | code verification |
| N6 | `report_values` of the runner with `null` in the last line and an older sample in `monitors.json` | null | D3 | null | exact | code verification |
| N7 | thinning of a series with missing values at the start of buckets; and of 1000 random series without any | the extremes are kept; the same points as the rule of today, written out in the test | D5 | equal | exact | code verification |
| N8 | a section with r below 1/3 | `mean_mass` null, the flows as they are | D6 | null | exact | code verification |
| N9 | the existing tests; clippy, fmt, `process_report.py --check` | pass, none edited | rules | pass | exact | unchanged default output |

**Planted faults,** committed: M1, the limit of today (N3 must fail); M2, a stop condition takes the samples there are (N5 must fail); M3, `metrics.json` takes the last sample (N6 must fail).

## Decision rule

**Done** if N1 to N9 are met and the three faults are caught. **Todo** if N1 or N3 fails.

## Not covered

- A run made before this keeps what it wrote.
- Between r = 1/3 and 1 the value can still lie up to one spread outside. It is the ratio of two net flows there and is said to be that in the case schema.
- A live plot fed by `monitors.get` joins the samples on both sides of a gap by a line; the charts of the windows show the gap.
- An average over a cycle of an opening (`sum over time of phi q / sum over time of phi`) is what one wants there; it is another report.

## Addendum 1 (2026-12-31): the results

Run 53020460244 (the pull request's tests and planted faults at commit f817fd094, Linux): **N1 to N8 met.** The planted faults M1, M2 and M3 are caught.

**N9 is open in one point.** All other jobs passed, the Studio job on Windows with them. In the Studio job on Linux (run 53020460246) one of 1254 tests failed, K5 of `screens-f1521.spec.ts`, with "apiRequestContext._wrapApiCall: Target page, context or browser has been closed" and no line of the test. The program had ended as the check wants it, after 10.3 s of 25 allowed; the error comes from a call of Playwright into it. F-1735 changes nothing of the Studio. The repeat of that job was cancelled by the merge, so there is no green one of this commit. No existing test was edited.

## Addendum 2 (2027-01-01): N9

**N9 is met.** The run of main on the commit that brought this item in (bde202011, run 53045109262) is green. In its Studio job on Linux 1258 tests passed and none failed, with K5 of `screens-f1521.spec.ts` among them: the program ended 10.3 s after the last window's close, 25 s allowed. N1 to N9 are met and the three faults are caught, so the item is **done**.
