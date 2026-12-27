# ADR 1632: F-1526 registration: the EPA data of the Honda L15B7 engine and the TCC-III record

REGISTERED 2026-12-27, written before any code of F-1526 and before any run of its checks. It answers the lead's task of that day for item 4
(new:engine-data) of the engine programme, ADR 1628 (not on this branch). Rules: `docs/process/agent-rules.md`, version 10. Written by Claude
Opus 5.6 (`claude-opus-5-6`).

## What was read

All opened on 2026-12-27; nothing of it is committed.

| Key | Source |
| --- | --- |
| E1 | US EPA, "2016 Honda 1.5L L15B7 Engine Tier 2 Fuel - Test Data Package", version 2018-05: `https://www.epa.gov/sites/default/files/2019-02/2016-honda-1-5l-l15b7-engine-tier-2-fuel-test-data-package-02-04-19.zip`, 24,874,306 bytes, sha256 `52f65436e65b59493eda45a4693a8a457897c367d3cba36fc0cd1efe5cb60cbd`. Inside: file 1 (contents, citation), 3a (test report), 4 (workbook "Test Data"), 6 (fuel analysis 25842) |
| E2 | EPA page "EPA Disclaimers", `https://www.epa.gov/web-policies-and-procedures/epa-disclaimers` |
| E3 | EPA page "Benchmarking Advanced Low Emission Light-Duty Vehicle Technology", which links E1 |
| T1 | DataCite records of the four TCC-III sets: 10.7302/Z2MS3QP3, 10.7302/Z2H41PCD, 10.7302/Z2CC0XNP, 10.7302/Z2HQ3X4S |
| T2 | `https://deepblue.lib.umich.edu/robots.txt`, the host of the TCC-III files |

**Terms.** E2, "Copyright Status": "These documents may be freely distributed and used for non-commercial, scientific and educational purposes.
Commercial use of the documents available from the EPA websites may be protected under the U.S. and Foreign Copyright Laws. Individual documents
on the EPA website may have different copyright conditions, and that will be noted in those documents." The package itself has no licence; file 1
asks for a citation, which the manifest carries. So the data are fetched by the user and neither the file nor a table of it is committed.
TCC-III: the records give CC BY 4.0 for the first three and CC0 1.0 for the fourth.

**TCC-III is recorded, not fetched.** T2 shuts out the crawlers of AI companies by name, Anthropic's among them, so no file or page of that host
was read, and without the files there is no checksum. The four sets enter the manifest as `unresolved` with that reason and the place where a person
can download them. A script that fetches them is possible once a person has downloaded them and the checksums are pinned.

## What the workbook holds

Read with a script of its own (Python, not committed) before this was written, so rows A1 and Q1 to Q5 below are known to hold for that script. They
test the reader, not the data.

| Sheet | Rows, first at row 6 | What (E1, file 3a, Table 7 and "Test Data Collection and Analysis") |
| --- | --- | --- |
| Steady State | 190 | averages at held speed and pedal, stoichiometric; 13 of them with zero or negative torque, without BSFC |
| Steady State with Transmission | 25 | idle and lowest loads, through the car's transmission |
| High Load Initial | 65 | a window of at least 0.5 s within 2 s of reaching the wanted torque, before the mixture is enriched |
| High Load Final | 65 | after the control has settled, often rich and with less torque |

Row 4 has the names, row 5 the units, and the sheet "Test Parameter List" the meaning of the 31 columns. Three facts matter to whoever compares with it:

- BMEP is `4 pi T / V` with V = 1495.0 cm3 in every row. A comparison by torque with another displacement is off by its ratio.
- BSFC is flow over power, from the fuel meter; where the meter column is missing or empty (all of High Load Initial, two rows of Final), from the
  injector estimate. BTE uses 42.898 MJ/kg, the 18443 BTU/lb of file 6.
- The row of the acceptance is row 11 of High Load Initial: 0.5 s of a transient at lambda 0.98 with spark 4.3 degrees **after** top dead centre. The
  settled row at that speed has 192.7 Nm. The plan's 16.5 bar is therefore a short-time value.

Standard uncertainties (3a, Table 8): speed 0.302 rpm, torque 0.135 Nm, fuel 0.0100 g/s steady and 0.0409 g/s transient.

## Design

- **D1** `validation-data/f1526-engine-manifest.json`, format of F-125, with a manifest of its own as F-126 and F-133 have: an existing test allows only
  three hosts in `manifest.json`. `fetch.py` and `rcfd data` take it by `--manifest`. A manifest may name the `user_agent` of its requests; without it
  `fetch.py` sends what it sent. This one uses a generic name.
- **D2** `rcfd_io::engine_data`: reads the package from its bytes. A zip reader (central directory, stored or deflated, sizes bounded) on the inflater the
  crate has; the workbook's sheets by name through its relations; cells by a small scan. No new third-party crate.
- **D3** Columns are found by name, never by position, since High Load Initial has 30 and the others 31. A unit that differs from the recorded one, an unknown,
  repeated or missing name is an error. An empty cell is `None`, never zero.
- **D4** Types: `Sheet`, `Quantity` with name, unit, meaning and calibration status as in the parameter list, `EngineRow` with the workbook's row number and
  `get(Quantity) -> Option<f64>` in the source's units; `speed_rpm`, `torque_nm`, `bmep_bar` always exist.
- **D5** The displacement and heating value above are constants of the module, with their place.
- **D6** Tests that need the package skip with a line that says so and names the command; with `RCFD_DATA_REQUIRE=1` (ADR 1162) they fail instead.

## Checks

File `crates/rcfd-io/tests/engine_data_f1526.rs`. A and Q need the package; M, S and N are offline, on a workbook that the test builds with numbers of its own.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | exactly one row of High Load Initial rounds to 1502 rpm; it reads 196.5 Nm, 16.5 bar, 139.8 kPa | half a unit of the last digit | acceptance | 0.011 Nm, 0.016 bar, 0.006 kPa | 3 or more | code verification |
| A2 | git tracks no file of the package (`validation-data/data/` is ignored; no `local` entry in the manifest) | 0 | acceptance | 0 | exact | code verification |
| A3 | without the package the tests pass and say "SKIPPED" with the command | as named | acceptance | - | exact | code verification |
| Q1 | rows per sheet 190, 25, 65, 65 | exact | E1 | 0 | exact | code verification |
| Q2 | BMEP `= 4 pi T / 1495.0 cm3`, all 345 rows, relative | 1e-12 | definition; rounding of 17 printed digits | 5e-16 | 2000 | code verification |
| Q3 | BSFC `=` flow over power, all 332 rows that have it, relative | 1e-12 | definition | 5e-16 | 2000 | code verification |
| Q4 | BTE `= 1 / (BSFC x 42.898 MJ/kg)`, the same rows, relative | 1e-12 | definition; E1 file 6 | 5e-16 | 2000 | code verification |
| Q5 | names, units, meanings and status of the 31 quantities equal the parameter list | exact | E1 | 0 | exact | code verification |
| M1 | the manifest validates; checksum, size and terms of the package; four TCC-III records with licence and reason; host list | exact | ADR 1110 pattern | 0 | exact | code verification |
| S1 | a made workbook, stored and deflated, with columns in another order, an empty cell, a text entity: the values come back bit for bit | exact | the test's own numbers | 0 | exact | code verification |
| N1 | refused with a clear error: another unit, unknown column, repeated column, missing column, missing sheet, a text where a number belongs, truncated archive at every length, a declared size over the bound | an error each | rule D3 | - | exact | code verification |

Mutations, each on a scratch copy: a column read by position (S1); the unit check left out (N1); an empty cell read as zero (S1). The second is committed.
No solver is touched, so no row of kind validation: the item claims no agreement with a measurement, it hands the measurement over.

A and Q can only be proven where the package is present. No job of the repository fetches data, so they need one hosted run that fetches the file, which the lead
starts.

Size (agent): done; 0; 0; 0; 1500000

## Decision rule

**done** if every row holds, A and Q in a run with the package present. **partial** if M, S and N hold and A or Q was not run or missed. Otherwise **todo**.

## Not covered

The Tier 3 package of the same engine, the ALPHA maps and the Toyota data of the plan (same host, same form; an entry each when an item needs them). The TCC-III
files. Unit conversion, interpolation and any comparison: they belong to F-1531.

## Addendum 1: the brief, 2026-12-27

The brief of this item is `docs/adr/briefs/engine-data.md`. The lead gave it as a message; it was filed after this registration was committed, and changes nothing above.

## Addendum 2: state before the hosted run, 2026-12-27

Code, tests, manifest and one mutation patch stand. No test has run: tests run on the pull request only.

| Id | State |
| --- | --- |
| A1, Q1 to Q5 | hold for the independent Python script, on the fetched package: the row reads 196.4886 Nm, 16.5160 bar, 139.8055 kPa; 190, 25, 65 and 65 rows; Q2 5e-16 at most over 345 rows, Q3 and Q4 over 332. **Not yet run with the Rust reader**: every existing job skips them |
| A2 | `git ls-files validation-data/data` lists nothing; the test runs on the pull request |
| A3, M1, S1, N1 and the committed mutation | run on the pull request |

`fetch.py` fetched the package with this manifest and found the checksum. Its other manifests get the same requests as before.

Differences from the registration: the mutations "column by position" and "empty cell as zero" were not run, since nothing is run on this machine; only the
committed one (no unit check) is, on the pull request. One request to a page of the TCC-III host was tried and failed before any answer; no other was made after its `robots.txt` was read.

**Decision, for now: partial**, by the registered rule, until A and Q have run with the package present.

Size (actual): partial; 0; 0; 0; about 1200000

## For the lead: roadmap entries

Status of F-1526: partial.

> ADR 1632, 2026-12-27, partial: the EPA test data package of the Honda L15B7 is fetched by its own manifest with terms and checksum, and rcfd_io::engine_data reads its four tables as typed rows with checked units. The four TCC-III sets are recorded with their licences and not fetched. No data file is committed.

> The tests on the real package (the row at 1502 rpm, the row counts and the three identities) skip in every existing job, since none fetches data: one hosted run with the package and RCFD_DATA_REQUIRE=1 decides them. The TCC-III files must be downloaded by a person before their checksums can be pinned.
