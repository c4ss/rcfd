# ADR 1162: F-269 registration: a switch that fails the data-gated tests, and the scan of inline test modules

Status: **REGISTERED 2026-12-16, written before any code of F-269 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f269-data-gated-tests-fail-switch.md` ([the brief](briefs/f269-data-gated-tests-fail-switch.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f269-data-gated-tests-fail-switch`, base 4e585de40eaba3e31b20f25f1bf06b3cb3b26c82 (the commit that adds the brief),
worktree `E:/projects/cfd/rcfd/.claude/worktrees/f269-data-gated-tests-fail-switch`, scratch folder
`E:/projects/cfd/w49i-work/f269-data-gated-tests-fail-switch-scratch`.

Size (agent): done; 0; 0; 1; 120000

(Expected done for this registration's part; F-269 itself stays partial, see "Not covered". No further registration
expected for this part; no heavy run; one question for the maintainer; about 120 000 bytes read.)

## What was read

AGENTS.md, the rules (version 6) and the brief, whole. The entry of F-269 in `docs/roadmap.json` (by a script): the
acceptance, the gap ("an environment switch that makes the 12 data-gated tests fail rather than skip, limit headroom on
one stage, a test for the R3 limit, a re-measurement at 5 jobs, scanning of inline test modules, and a slot queue in place
of the directory locks") and the note. The ADRs that name F-269: [ADR 0235](0235-small-follow-ups-sv202-text-map-warm-start-flag-t2-vacuous-pass.md)
part C (the T2 vacuous pass, closed) and ADR 0136 (names F-269 only as the end of a range). [ADR 0127](0127-test-gate-efficiency.md),
[ADR 0128](0128-audit-fixes-runner-claude-project-tsstore-render-api.md) and
[ADR 0129](0129-test-time-limit-jobs5-measurement-limit-audit.md) by search for the open points (0129 lines 164 and 173).
[docs/test-process.md](../test-process.md) section 6 whole (the scanner, its triage, and 6.3 item 3 with the options
for the data-gated tests). `scripts/limit_audit.py` and `scripts/test_limit_audit.py` whole. The skip sites:
`crates/rcfd-reactor/tests/{accel,combustion,reactor}.rs` (their `gri()` helpers, lines 15, 14 and 263, and the tests
that reach them), `crates/rcfd-io/tests/fluent_public.rs` lines 75 to 100 and `crates/rcfd-io/tests/plot3d_public.rs`
lines 1 to 40. The GPU switch this one copies: `crates/rcfd-gpu/src/lib.rs` lines 223 to 238 (`skip_without_device`,
`RCFD_GPU_REQUIRE` on when set, non-empty and not `0`). `scripts/gate_test.py` and `.github/workflows/gate.yml` by
search only (no change to either). No outside source: the work is a test switch and a file filter, from first principles.

## Arithmetic and facts gathered beforehand

1. **No shared helper.** The twelve tests of test-process.md 6.3 item 3 skip at five places: three copies of `gri()`
   (one per rcfd-reactor test file, each `read_to_string(...).ok()?` on the two GRI-Mech files) and the two
   `if !path.exists()` blocks of the rcfd-io files. The non-ignored tests that reach `gri()` (directly or through `i4_run`
   and `i5_run`), found by `tests_in` of the scanner over the three files: accel `d2_gri_h2_air_static_drg`,
   `d3_gri_ch4_air_static_drg`, `d4_gri_h2_air_dynamic_drg`, `i4_gri_h2_air_homogeneous_ignition_ensemble`,
   `i5_gri_h2_air_mixing_layer_ensemble`, `c2_gri_cluster_tolerance_on_the_mixing_layer`; combustion
   `b4_element_conservation_of_the_table`, `b7_ch4_air_equilibrium_table_report`, `p3_progress_variable_from_equilibrium`,
   `p3b_water_progress_variable_is_monotone`; reactor `r3_gri_reads`. With `fluent_public::reads_the_public_elbow_mesh`
   and `plot3d_public::reads_the_public_blunt_fin_grid` that is 13: the 12 of the list and `b4`, whose GRI part is
   skipped (it prints "B4 GRI part skipped") while its toy-mechanism part runs. Ten ignored tests also reach `gri()`.
2. **No data here.** `validation-data/data` does not exist in this worktree (the gate's `git archive` has none either),
   so every one of the 13 takes its skip path today.
3. **Inline modules.** At the base, 150 files under `crates/*/src` contain the text `#[cfg(test)]` and do not match the
   scanner's `*tests*.rs` (by `grep -rl --include=*.rs '#\[cfg(test)\]' crates/*/src | grep -v -E 'tests[^/]*\.rs$' | wc -l`;
   ADR 0129 counted 99 at its time). The scanner at the base prints 321 hits ((i) 38, (ii) 7, (iii) 95, (iv) 181,
   (v) 0) on the base tree, output SHA-256 0261ff85...c12e (in the scratch folder, `base_scan.txt`).

## Which open points of the gap later work has closed or changed

- **Slot queue in place of the directory locks**: moot for the full gate. The full gate no longer runs in local
  slots; it runs on hosted runners as a matrix of shards (`.github/workflows/gate.yml` line 118,
  `shard: ${{ fromJSON(needs.decide.outputs.shards) }}`; ADR 0653 Amendment 3). The local slots of
  test-process.md section 2 remain for local gates; no queue was built. Not covered here.
- **Limit headroom on one stage**: per-test limits now come from a table (`scripts/gate_limits.tsv`, read by
  `scripts/gate_test.py` lines 22 and 214, ADR 0740), which gives any test its own limit; which stage the gap meant is
  not named in ADR 0129 (searched: no "headroom"). Not covered here.
- **A test for the R3 limit** (ADR 0129 line 165, ADR 0119 R3's slope check unguarded): not closed. Not covered.
- **A re-measurement at 5 jobs**: not closed; `--jobs` still defaults to 3 (`scripts/gate_test.py` line 338). Not covered.
- **The switch** and **the scan of inline modules**: open, this registration's part.

## Design

### D1. The switch `RCFD_DATA_REQUIRE`

A module `crates/rcfd-io/tests/data_gate/mod.rs` (one file, test code only) with:

- `required(v: Option<&str>) -> bool`: true when `v` is set, non-empty and not `0` (the rule of `RCFD_GPU_REQUIRE`).
- `missing<T>(what: &str) -> Option<T>`: when `required` of the variable `RCFD_DATA_REQUIRE` holds, panics with
  "RCFD_DATA_REQUIRE is set but <what> is not fetched"; otherwise returns `None` and prints nothing.

The five skip places call it, and nothing else changes in them: in each `gri()`, `.ok()?` becomes
`.ok().or_else(|| data_gate::missing("GRI-Mech 3.0 (validation-data/data/gri-mech-30)"))?`; in the two rcfd-io tests one
line `data_gate::missing::<()>(...)` is added inside the `if !path.exists()` block before the existing `eprintln!`. The
rcfd-reactor files include the module by `#[path = "../../rcfd-io/tests/data_gate/mod.rs"]` (no new crate dependency;
the `#[path]` form is used in `crates/rcfd-fem/tests/sa_temp_predictor.rs` line 7). No line that prints a skip message
is changed, so with the variable unset every test prints and returns exactly as before. Nobody sets the variable:
not `gate.yml`, not `gate_test.py` (neither is touched). Setting it in the gate would need the data fetched there
first, which is the open question below.

### D2. `limit_audit.py --inline`

`files(root, inline=False)`; with `inline` it adds every `crates/**/src/**/*.rs` not already listed whose text contains
`#[cfg(test)]`, and those files are scanned as the others are (the file's own functions count as helpers). `main` takes
`--inline` anywhere in its arguments; the other argument stays the root. With `--inline` the stderr summary line gains
` inline files: K` at its end. Without `--inline` the output (stdout and stderr) is the same bytes as before.

## Checks (rule 14)

Every limit's source is the brief or the parent's acceptance and gap (F-269 in `docs/roadmap.json`), and
test-process.md 6.3 item 3 option (a). Estimates are mine; the margins of exact counts are 1.

| # | Check (test or command) | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | `crates/rcfd-io/tests/data_gate_f269.rs` `off_by_default_and_for_empty_or_zero` (`required(None)`, `Some("")`, `Some("0")` false; `Some("1")`, `Some("yes")` true) | passes | gap: "switch", GPU rule | passes | 1 | code verification |
| C2 | same file, `the_switch_fails_a_missing_data_set_in_a_child_and_its_absence_passes`: runs its own binary on the child test `child_missing_data` with `RCFD_DATA_REQUIRE=1` (exit not 0, stderr names `RCFD_DATA_REQUIRE`) and with the variable removed (exit 0) | both hold | gap: "fail rather than skip" | holds | 1 | code verification |
| C3 | switch off: `cargo test --release -p rcfd-io --test plot3d_public --test fluent_public` and `-p rcfd-reactor --test accel --test combustion --test reactor` (every non-ignored test of the five files) | 0 failed; each of the 13 skip lines of fact 1 printed as at the base | brief: "keeps its skip by default, bit for bit" | 0 failed | 1 | unchanged default output |
| C4 | switch on: the same two commands with `RCFD_DATA_REQUIRE=1` | failed set equals the 13 tests of fact 1 exactly (12 of the list and `b4`) | gap: "the 12 data-gated tests fail" | 13 | 1 | code verification |
| C5 | `git diff <base> <head>` of the five test files | no removed or added line contains `skipped`; only the lines of D1 change | brief: existing tests not edited beyond the twelve sites | holds | 1 | unchanged default output |
| C6 | `scripts/test_limit_audit_inline.py`: in a planted tree, an inline `#[cfg(test)]` module's silent skip (class iv) is listed with `--inline` and not without; a `src` file without `#[cfg(test)]` is not read; the file count in the summary is 1 | passes | gap: "scanning of inline test modules" | passes | 1 | code verification |
| C7 | default output unchanged: the base's `limit_audit.py` (from `git show <base>:scripts/limit_audit.py`) and the head's, without `--inline`, on the head tree: stdout and stderr | byte-equal | rule 3 | equal | 1 | unchanged default output |
| C8 | `python scripts/limit_audit.py --inline` on the head tree | its inline file count equals the count of fact 3's command on the head tree; hits listed (counted, not triaged) | gap | equal | 1 | code verification |
| C9 | `python scripts/test_limit_audit.py` (existing self-test) | passes | ADR 0129 A1 | passes | 1 | unchanged default output |
| C10 | `cargo test -p rcfd-api --release --test baseline_hashes` | passes | the brief, rule 3 | passes | 1 | unchanged default output |
| C11 | `cargo test --release -p rcfd-io -p rcfd-reactor --lib` | passes | rule 7 | passes | 1 | unchanged default output |

Also, not checks of the acceptance: `cargo fmt -p rcfd-io -p rcfd-reactor --check`, `cargo clippy -p rcfd-io -p
rcfd-reactor --all-targets -- -D warnings`, `python scripts/roadmap_proposals.py check --start 1209`,
`python scripts/process_report.py --check` (where only a generated file that is not current may fail).

**The registered run** is local, made once on the final head, in this order: C9, C6, C7, C8, then (CARGO_BUILD_JOBS=2,
own `CARGO_TARGET_DIR`, release) C1 and C2, C3, C4, C11, C10, then C5. The brief's task 4 and the goal's item (5) ask
for one full gate on GitHub; the lead's decision of 2026-12-16 in the same brief says the hosted runners are saturated,
registers a GitHub run as not needed for this work and says "Push nothing". This registration follows the lead's
decision: no push, no dispatch. The reason a full gate adds little here: with the variable unset (as in the gate) the
changed lines run the `None` branch only, which C3 checks.

## Negative controls and mutations (rule 16)

- NC1: C3 is the negative control of C4 (the same tests without the variable pass).
- NC2: in C2 the child run without the variable must exit 0.
- M1 (committed as `scripts/test_limit_audit_inline.mutation.patch`, first line
  `# expect-fail: python scripts/test_limit_audit_inline.py`): `files` ignores `inline`. Must fail C6.
- M2 (scratch copy): `missing` never panics. Must fail C2 (`data_gate_f269`).
- M3 (scratch copy): `reactor.rs`'s `gri()` back to `.ok()?` on the mechanism file. With the variable set,
  `cargo test --release -p rcfd-reactor --test reactor -- r3_gri_reads` must then pass where C4 has it failing: the
  command detects the mutation when its result differs from C4's.
- M4 (scratch copy): `files` adds inline files without the `#[cfg(test)]` filter. Must fail C6 (count 1, the file
  without `#[cfg(test)]` not read).

## Defaults' bits

`baseline_hashes.rs`, every golden, hash table and existing test body: unchanged. The only edits to existing test files
are the five call sites of D1. No additive golden edit.

## Decision rule

Done for this registered part if C1 to C11 hold in the registered run with no amendment, the defaults are bit-identical
(C3, C5, C7, C9, C10) and M1, M2, M4 are caught and M3 detected; partial otherwise. F-269 stays partial: the proposal
file says what it still lacks.

## Not covered

The four other open points of the gap (section above), the triage of the hits the inline scan lists, fetching
`validation-data/data` in the gate and setting `RCFD_DATA_REQUIRE=1` there, and any change to `gate.yml` or
`gate_test.py`.

## Addendum 1: results (2026-12-16)

Code head 5f0cb5dadd02ee41bb0ffe12f42089ddb28ba92f (registration 02f476c4c, base 4e585de40). The registered run was made
once on that head, locally, in the registered order; logs in the scratch folder. No limit was changed, no amendment.

| # | Limit | Measured | Met |
|---|---|---|---|
| C1 | passes | `off_by_default_and_for_empty_or_zero` ok | met |
| C2 | both hold | `the_switch_fails_a_missing_data_set_in_a_child_and_its_absence_passes` ok (3 passed, 0 failed) | met |
| C3 | 0 failed, 13 skip lines | io 2 passed; accel 11, combustion 16, reactor 7 passed, 0 failed; the 13 skip lines printed (D2, D3, D4, I4, I5, C2, B4 GRI part, B7, P3, P3b, R3, fluent, plot3d) | met |
| C4 | failed set = the 13 | failed: fluent `reads_the_public_elbow_mesh`, plot3d `reads_the_public_blunt_fin_grid`, accel c2, d2, d3, d4, i4, i5, combustion b4, b7, p3, p3b, reactor r3: 13, the set of fact 1 | met |
| C5 | no `skipped` line changed | 0 changed lines contain `skipped`; only the D1 lines changed | met |
| C6 | passes | 1 test, OK | met |
| C7 | byte-equal | stdout and stderr equal (321 hits, stdout SHA-256 53852056...0a05) | met |
| C8 | inline count = fact 3 count | 150 = 150; 338 hits ((i) 49, (ii) 8, (iii) 95, (iv) 182, (v) 4), 17 more than the default scan; not triaged | met |
| C9 | passes | exit 0 | met |
| C10 | passes | 3 passed, 1 ignored | met |
| C11 | passes | rcfd-io lib 39 passed, rcfd-reactor lib 0 tests | met |

Mutations (scratch copy `mut` of the head): M1 (committed patch) failed C6, caught; M2 failed C2 at line 36, caught;
M3: with the switch `r3_gri_reads` passed (C4 has it failing), detected; M4 failed C6 (`plain.rs` listed), caught.
NC1 and NC2 held (C3; the child run without the variable exited 0).

Also: `cargo fmt -p rcfd-io -p rcfd-reactor --check` clean; `cargo clippy -p rcfd-io -p rcfd-reactor --all-targets --
-D warnings` clean; `python scripts/roadmap_proposals.py check --start 1209` exit 0; `python scripts/process_report.py
--check`: one failure, `docs/adr/index.md` not current (a generated file, left to the lead by rule 9).

Deviations: C9 was run a second time, only to read its exit status, which the first run's truncated output did not
show; both runs passed. No GitHub gate run, as registered (the lead's decision in the brief). Not run: any full gate.

Size (actual): done; 0; 0; 1; 130000

**Decision by the registered rule: done** for this registration's part (all of C1 to C11 met with no amendment,
defaults bit-identical, every mutation caught or detected). F-269 stays partial.

## Open questions for the maintainer

1. Should the gate fetch `validation-data/data` and set `RCFD_DATA_REQUIRE=1`, so the 13 tests run in the gate? Options:
   (a) yes, a step of `gate.yml` runs `python validation-data/fetch.py fetch` and sets the variable (network in the
   gate, data licences as recorded in the manifest); (b) set it only in the weekly workflow; (c) keep the skip in the
   gate and use the switch by hand. Recommendation: (b), it keeps the daily gate off the network and still runs the 13
   weekly. Not taken: it changes the gate (`gate.yml` is not a file of this work) and the scope of the item.

## For the lead: roadmap entries

> F-269 status: partial.

> Note: ADR 1162, 2026-12-16, part done: RCFD_DATA_REQUIRE=1 (off by default) turns the skip of the 12 data-gated tests (and the GRI part of combustion b4) into a failure, 13 of 13 failed with it and 0 without; scripts/limit_audit.py --inline also scans the 150 src files with inline #[cfg(test)] modules (338 hits against 321), default output byte-equal.

> Gap: Open: fetching validation-data/data in the gate and setting RCFD_DATA_REQUIRE=1 there (ADR 1162 open question 1), the triage of the 17 hits the inline scan adds, limit headroom on one stage, a test for the R3 limit (ADR 0119), a re-measurement at 5 jobs, and a slot queue for local gates (the full gate now runs on hosted shards).

The same entries are in `docs/roadmap/proposals/1162-F-269.json`.
