# ADR 1088: F-1158 registration: inspect_mesh on every build family of main, the registry families included

Status: **REGISTERED 2026-12-05, written before any change of F-1158 under it and before any run of its checks.** What
was done before this text: `git fetch origin` and `git merge origin/main` (a plain merge, no conflict) on the branch at
357b0cbbc, which made the base `<M>`; reading (below). No file was changed after the merge and nothing was compiled or
run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05. It
answers the brief `docs/adr/briefs/f1158-inspect-mesh-new-families.md` ([the brief](briefs/f1158-inspect-mesh-new-families.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1158-inspect-mesh-new-families`. Scratch folder `E:/projects/cfd/w49i-work/f1158-inspect-mesh-new-families-scratch`
(this work's files under its `a1088`).

Size (agent): done; 0; 9; 1; 60000

## Why

[ADR 1074](1074-f1158-registration-inspect-mesh-on-every-build-family-and-solid-only-files.md) decided **done** on its
base 7a8190ea7, where the build families were the seven flow families and `box` and `fan_blade`. The lead could not
merge it: main now holds the four families of F-1098
([ADR 1020](1020-f1098-registration-build-recipes-of-the-benchmark-registry.md)), `registry_cavity_2d`,
`registry_channel`, `registry_box` and `registry_backward_step`, so ADR 1074's K0 (the families built are every build
family) misses on main in each of the lead's three runs. ADR 1074's verdict stands for its base. This registration runs
ADR 1074's checks again on the code merged with main, with K0, F1 and F3 extended to every build family listed on the
merged base.

## The fixed commits

- `<M>` = e7b593967 (`e7b593967c9d590112571179976e63f99a325bd5`): the merge of origin/main into this branch, parents
  357b0cbbc (ADR 1074's addendum 2, the branch) and `<P>`. The base of every file-diff check (G0, N1, N2).
- `<P>` = 75f4174e6 (`75f4174e6e24ba1024a0bc5b0a8bdcdee09464f0`): origin/main when merged, the merge's main parent.
  It holds F-1089 (ADR 1003's `add_native`) and F-1098, and not F-1158's code (`git show <P>:inventory.rs` has
  `add_native` and no `solid_inventory`). The byte-equality check D1 compares the head's replies with `<P>`'s: `<M>`
  already holds F-1158's code, so a comparison with `<M>`'s replies could not see whether the replies other than the
  solid-only ones keep main's bytes (b4). `<P>` is a fixed commit, never the moving origin/main; this reading of the
  lead's "the merge commit is the fixed base" keeps ADR 1074's D1 unchanged in meaning (its base then had F-1089 and not
  F-1158, as `<P>` has).
- `<R>` this registration; `<H>` the commit of the extended test (the code of every run); `<F>` the final commit with
  addendum 1.

`git diff --stat 357b0cbbc <M>` over `crates/rcfd-workspace/src/inventory.rs`, `crates/rcfd-workspace/src/meshes.rs` and
`crates/rcfd-mcp/tests/common` is empty: main changed none of the files F-1158's code and test depend on beyond
`build.rs` (three edits for `registry`) and the new `build/registry.rs`.

## What was read

In this conversation: AGENTS.md, the rules (version 6) and the brief, in full, again after the conversation was
summarised; ADR 1074 (written here); `crates/rcfd-workspace/src/build/registry.rs` in full at `<M>` (the four families,
their parameters, `build` writes a finite-volume mesh with an empty `recipe_counts` and a build recipe of form 1);
`git diff 357b0cbbc <M> -- crates/rcfd-workspace/src/build.rs` (`mod registry`, `family_names` lists the registry names
between the flow and the solid names, `build_mesh` calls `registry::build`, `verify_built`); of ADR 1020 its D1 and D2
(lines 95 to 130) and the rows R1 and D1; of `crates/rcfd-workspace/tests/build_mesh_registry_f1098.rs` its head and
its inputs P1 to P4 (lines 1 to 40 and 220 to 250); the meshes of `cases/channel/case.json`,
`cases/backward_step/case.json` and `cases/cavity/case.json`; `origin_of` of `inventory.rs` (lines 798 to 804).

**What follows for the checks.** The registry families' files are native files with a finite-volume mesh, a build
recipe and an empty `recipe_counts`: `inspect_mesh` takes ADR 1003's path for them, unchanged, and no code is expected
to change. ADR 1074's F1 item (iii) required `recipe_counts` "not empty"; for a registry build the file's own is empty,
so (iii) is read here as "equal to the file's own", with "not empty" kept for the eight builds of ADR 1074 and "empty"
for the four registry builds (each as the file's own).

## Design

ADR 1074's design D1 to D3, unchanged. No library change is planned; if one were needed this registration would not
cover it (it would be a new registration). The test file `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs` (new
with ADR 1074, not on main) gains the four registry builds of Q and names ADR 1088 in its head; nothing else of it
changes in meaning.

**The added builds of Q** (name: family, params), from F-1098's inputs: `g1`: `registry_cavity_2d` {`n` [32, 64, 128],
`level` 1} (ADR 1020's P1); `g2`: `registry_channel` with the mesh params of `cases/channel/case.json` ({`n` [40, 60, 1],
`l` [6.28, 2.0, 0.1], `y_grading` {`symmetric` 10.0}, `two_d` true}, ADR 1020's P2); `g3`: `registry_box` {`n` [4, 3,
2], `l` [1.0, 0.5, 0.25], `x_grading` {`expansion` 2.0}} (ADR 1020's P3); `g4`: `registry_backward_step` with the mesh
params of `cases/backward_step/case.json` ({`l_in` 10.0, `l_out` 40.0, `h_in` 8.0, `step` 1.0, `depth` 0.1, `n` [40,
160, 32, 8]}, ADR 1020's P4), each written in the test.

Files to change: the test file, this ADR, `docs/roadmap/proposals/1088-F-1158.json`.

## Checks (rule 14)

Q is ADR 1074's project with the four builds `g1` to `g4` added (14 builds); the set E is ADR 1074's with `inspect_mesh
{path}` of `meshes/g1.rcfdmesh` to `g4` added after `r8` (the test builds the list from its flow builds). Every other
input is ADR 1074's.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K0 | b2 | ADR 1074 K0 on `<H>`: the names in `build_mesh {family: "nope"}`'s refusal equal, as a set, the 13 families of Q's builds (`k0_the_families_built_are_every_build_family`) | equal sets, 13 names | the acceptance (b2: every build family on main at the base); ADR 1074 K0 | 13 | 1 | code verification |
| F1 | b2 | ADR 1074 F1 on the 12 flow builds `c`, `r1` to `r4`, `r6` to `r8`, `g1` to `g4`, with item (iii) as read above (`recipe_counts` equal to the file's own key by key; not empty for the first 8, empty for `g1` to `g4`) (`f1_flow_families_report_the_file_own`) | 12 of 12 builds, 0 differing items | the acceptance (b2); ADR 1074 F1; ADR 1003 C1 | 0 | 1 | code verification |
| F2 | b2, b3 | ADR 1074 F2, unchanged (`f2_solid_only_files_are_reported_as_the_file_holds`) | 3 of 3 files, 0 differing items | ADR 1074 F2 | 0 | 1 | code verification |
| F3 | b2 | ADR 1074 F3 with the 14 builds: their rows `origin` `built`, `si` `imported`, `st` null; every other row the five keys; `r6` used_by [`cases/r6.toml`] (`f3_list_meshes_gives_the_origin_of_every_family`) | 16 of 16 origins as stated; 0 other rows with another key | ADR 1074 F3 | as stated | 1 | code verification |
| F4 | b2 | ADR 1074 F4 (`f4_a_case_on_a_new_family_reports_the_same`) | equal | ADR 1074 F4 | equal | 1 | code verification |
| F5 | b2, b3 | ADR 1074 F5 over the replies of F1 to F4, the registry ones included (`f5_replies_stay_under_the_budget`) | at most 36 000 bytes each | ADR 1074 F5 (the acceptance of F-1023) | under 12 000 | 3 | code verification |
| F6 | b3 | ADR 1074 F6 (`f6_a_truncated_solid_file_is_refused_with_its_place`) | refused as stated | ADR 1074 F6 | as stated | 1 | code verification |
| F7 | b2, b3 | ADR 1074 F7 (`f7_inspect_and_list_write_nothing`) | 0 files changed | ADR 1074 F7 | 0 | 1 | code verification |
| D0 | b4 | ADR 1074 D0 on the replies of F1, F3, F4 and the set E that name no solid-only file (`d0_no_other_reply_gains_a_solid_key`) | 0 replies | ADR 1074 D0 | 0 | 1 | unchanged default output |
| D1 | b4 | ADR 1074 D1 against `<P>`: the replies of the set E at `<H>` and on a `git archive` of `<P>` with the test file of `<H>`, in the same fixed folder; every reply that names no solid-only file equal byte for byte, the three solid-only ones a 1003 refusal holding "holds a solid mesh only" at `<P>` and a result at `<H>` (`d1_other_replies_keep_their_bytes_against_the_base`) | every other reply equal byte for byte; the three as stated | ADR 1074 D1 (the acceptance b4; tolerance table row "Bit-identity of default output") | equal | 1 | unchanged default output |
| G0 | b4 | `git diff --stat <M> <H> -- crates/rcfd-mcp/tests/golden crates/rcfd-mcp/src crates/rcfd-api/tests/baseline_hashes.rs crates/rcfd-workspace/src` | empty | rule 3; ADR 1074 G0 | empty | 1 | unchanged default output |
| N1 | b4 | `git diff --name-only <M> <F>` | exactly the test file, this ADR and `docs/roadmap/proposals/1088-F-1158.json` | the lead's word (only the test changes); rule 3 | 3 files | 1 | unchanged default output |
| N2 | b4 | `git diff --name-only <M> <R>` | this ADR alone | the lead's word (the registration alone, before any change) | 1 file | 1 | unchanged default output |
| DE | b4 | ADR 1074 DE at `<H>`, the same commands and test files, and `rcfd-workspace` `build_mesh_registry_f1098` and `build_mesh_solid_f1097` added | 0 failed, files unedited | rule 3; rule 7; ADR 1074 DE | 0 failed | 1 | unchanged default output |
| B1 | b4 | `cargo test -p rcfd-api --release --test baseline_hashes` at `<H>` | pass, file unedited | rule 3 | pass | 1 | unchanged default output |
| P1 | b1 | `git apply --check` of `inspect_mesh_families_f1158.mutation.patch` without its first line at `<H>`; its `# expect-fail:` line names a test of the file | applies; the test exists | rule 16 | applies | 1 | code verification |
| P2 | b1 | for every file `git ls-files '*.mutation.patch'` lists at `<H>`, `git apply --check` of it without its first line, in a `git archive` of `<H>` (a scratch script) | every patch applies, except the one of `canvas-f1150`, which the lead names as known not to apply; it is recorded and does not decide; any other that does not apply is a miss | rule 16; the lead's word of 2026-12-05 | 0 other patches | 1 | code verification |
| L1 | b1 | after addendum 1: `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at e7b593967c9d590112571179976e63f99a325bd5 --start 1162 docs/roadmap/proposals/1088-F-1158.json` | exit 0 each | rule 7; rule 9 | exit 0 | 1 | code verification |

### The registered run

Each command once, in this order, every shell with `CARGO_TARGET_DIR` the scratch folder's `target` (in the worktree),
`CARGO_BUILD_JOBS=8`, and `TMP` and `TEMP` the scratch folder's `tmp`: (0) before the commit of `<H>`,
`python scripts/fmt_check.py rcfd-workspace rcfd-mcp` and `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets --
-D warnings` (reported); (1) the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` at `<H>`
(not a check); (2) the base record: `git archive <P>` into `a1088/base-src`, the test file of `<H>` copied in,
`CARGO_TARGET_DIR` the new folder `a1088/target-base`, `F1158_REPLIES=<scratch>/a1088/base.json cargo test -p rcfd-mcp
--release --test inspect_mesh_families_f1158 d1_ -- --ignored --nocapture`; (3) at `<H>`: `cargo test -p rcfd-mcp
--release --test inspect_mesh_families_f1158 -- --test-threads=1 --nocapture`, then D1 with `F1158_REPLIES` and
`F1158_BASE`; (4) G0, N2, P1, P2; (5) DE as ADR 1074's step 5 with `--test build_mesh_registry_f1098 --test
build_mesh_solid_f1097` added to the `rcfd-workspace` command, then B1; (6) the mutations; (7) after addendum 1: L1, N1
and `python scripts/process_report.py --check` (only a generated file that is not current may fail; left to the lead).

## Negative controls and mutations (rule 16)

ADR 1074's controls (F6, D0, `si`). Mutations: ADR 1074's MU1 to MU6, the same text changes and guards, and MU7, each
run once, each from its own fresh copy: `git archive <H>` extracted into the new folder `a1088/mu<k>/src` (a path with
no "tests" above the copy), the change made there by a scratch script, the guard (the guard text present and the file
differing from `<H>`'s), then `cargo test -p rcfd-mcp --release --test inspect_mesh_families_f1158 --no-run` (compiled
first) and the run of every non-ignored test of the file with `--test-threads=1`, `CARGO_TARGET_DIR` the new, empty
folder `a1088/mu<k>/target`. A guard that fails or a copy that does not compile is not a run. One catcher each:

| Id | Mutation | Guard | Catcher |
|---|---|---|---|
| MU1 | ADR 1074 MU1, the committed patch (unchanged) | `n.mesh.is_some())` | F2 |
| MU2 | ADR 1074 MU2 | `element_set_names().take(0)` | F2 |
| MU3 | ADR 1074 MU3 | `"elements": s.nodes().len()` | F2 |
| MU4 | ADR 1074 MU4 | `nm.recipe.is_none() {` | F2 |
| MU5 | ADR 1074 MU5 | `rc.pop_last();` | F1 |
| MU6 | ADR 1074 MU6 | `whole["solid"] = Value::Null;` | D0 |
| MU7 | `inventory.rs`, `origin_of`: before the arm of `built`, an arm giving `recipe` for a recipe whose first step's `family` starts with `registry_` (the registry builds' origin wrong) | `starts_with("registry_")` | F1 |

The committed mutation stays ADR 1074's patch, unchanged, first line `# expect-fail: cargo test --release -p rcfd-mcp
--target-dir target/mutation --test inspect_mesh_families_f1158 f2_solid_only_files_are_reported_as_the_file_holds`.

## Decision rule

**done** for F-1158 if every check (K0, F1 to F7, D0, D1, G0, N1, N2, DE, B1, P1, P2, L1) is met in its one run with
no amendment of this ADR, and each of MU1 to MU7 is caught by its named catcher; **partial** otherwise, naming the
check that missed or the mutation that was not caught or not a run. `process_report.py --check` is reported; a failure
that is only a generated file not current does not decide.

## Not covered

As ADR 1074, and families merged on main after `<P>`.

## Open questions for the maintainer

ADR 1074's question 1 (the case form of a solid case), unchanged, recommendation (a).

## Amendment 1: the scratch script of P2 (2026-12-05)

Written after the registered run of P2 and before any corrected run of it; nothing above is changed. Every check of
steps 2 to 4 was run once (their results go in addendum 1); DE, B1 and the mutations have not been run.

**The defect.** The scratch script of P2 (`a1088/p2.py`) handed each patch to `git apply --check -` through a pipe
opened in text mode. On Windows a text-mode pipe writes every line end as CR LF, so `git apply` saw patches whose
lines no longer match the LF files of the copy: all 258 patches were reported as not applying. A diagnosis on one
patch (the committed patch of this item, which P1 found applying with `git apply --check` in the worktree) shows it:
the same bytes given as bytes give exit 0, given as text exit 1 ("patch does not apply"). So the run of P2 did not
measure the patches; it is recorded as not deciding (258 of 258 reported, the cause the script's pipe).

**The correction.** The script gives each patch body (the file's bytes after its first line) to `git apply --check -`
as bytes, unchanged; the copy (`a1088/p2src`, the `git archive` of `<H>`), the list of patches, the limit, its source and
the kind are P2's. The corrected script is run once. By the decision rule this amendment makes the item **partial**
whatever the corrected run gives; an unamended run of these checks completes it (rule 13).

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`) after the runs; nothing above is changed. Commits: the merge e7b593967
(`<M>`), the registration 71312d9bf (alone, before any change), the extended test 5ad6c20ff (`<H>`, the code of every
run), amendment 1 30c4bf985 (alone, before the corrected run of P2), then this addendum with
`docs/roadmap/proposals/1088-F-1158.json` (`<F>`). Step 0 before `<H>`: `fmt_check.py rcfd-workspace rcfd-mcp` exit 0;
clippy first refused the length 6.28 of the registry's channel case (`clippy::approx_constant`), which the test now
allows with the comment F-1098's test gives it, then exit 0. The set-up build at `<H>` exit 0. The base record ran once
on a `git archive` of `<P>` with the test file of `<H>` (24 replies). Each check ran once, except P2 (amendment 1).

### Checks

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| K0 | equal sets, 13 names | the refusal lists the 13 names Q builds, the four registry_* included | met | code verification |
| F1 | 12 of 12 builds, 0 differing items | 0 differing; g1 to g4 recipe equal to the recipe file's and the file's own, built, recipe_counts empty as the file's, counts equal (g1 4096 cells, g2 2400, g3 24, g4 7680, each with faces, internal, boundary and points equal); the eight of ADR 1074 as there | met | code verification |
| F2 | 3 of 3 files, 0 differing items | 0 differing | met | code verification |
| F3 | 16 of 16 origins; 0 other rows with another key | 33 rows, 16 of 16, 0 other rows changed, r6 used_by cases/r6.toml | met | code verification |
| F4 | equal | equal | met | code verification |
| F5 | at most 36 000 bytes | largest 5516 | met | code verification |
| F6 | refused as stated | 1003, names meshes/st.rcfdmesh | met | code verification |
| F7 | 0 files changed | 42 files, 0 changed | met | code verification |
| D0 | 0 replies | 35 replies, 0 | met | unchanged default output |
| D1 | every other reply equal; the three as stated | 21 of 21 other replies equal byte for byte to `<P>`'s (the four registry builds included); sb, sf, si refused at `<P>` with 1003 and the solid-only message, results at `<H>` | met | unchanged default output |
| G0 | empty | empty | met | unchanged default output |
| N1 | the 3 files | in addendum 2 | see addendum 2 | unchanged default output |
| N2 | this ADR alone | `git diff --name-only <M> 71312d9bf` lists this ADR alone | met | unchanged default output |
| DE | 0 failed | lib 18 (1 ignored) and 33; the ten rcfd-mcp files 60 passed; build_mesh_registry_f1098 5, build_mesh_solid_f1097 5 (1 ignored), calculix 1, exodus 1, import_units 8, mesh_f272 7; case_hashes_w48u 1, errors_catalogue 5, w48v 1 ignored; 0 failed | met | unchanged default output |
| B1 | pass | 3 passed, 1 ignored (the file's own) | met | unchanged default output |
| P1 | applies; the test exists | `git apply --check` exit 0 | met | code verification |
| P2 | every patch applies but canvas-f1150's | first run: not deciding (258 of 258 reported, the script's text-mode pipe; amendment 1); corrected run once: 258 patches, 1 does not apply, `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` (the known one) | met (after amendment 1) | code verification |
| L1 | exit 0 each | in addendum 2 | see addendum 2 | code verification |

### Mutations

Each run once from its own `git archive` of 5ad6c20ff under `a1088/mu<k>/src` and its own empty target folder; each guard
found its text and the file differing from `<H>`'s; each copy compiled before its run.

| Id | Catcher | Failed in its run | Caught |
|---|---|---|---|
| MU1 (committed) | F2 | F2 (9 differing items) | yes |
| MU2 | F2 | F2 (3) | yes |
| MU3 | F2 | F2 (3) | yes |
| MU4 | F2 | F2 (7), F5, F7 | yes |
| MU5 | F1 | F1 (8 of 12 builds: the registry builds have no counts to drop) | yes |
| MU6 | D0 | D0, F2 | yes |
| MU7 | F1 | F1 (4 of 12, g1 to g4), F3 (12 of 16) | yes |

Deviations: amendment 1 (P2's script). Not run: nothing registered was left out. No process of these runs is left
running; the mutation and base target folders were removed from the scratch folder.

Actual size: partial; 1; 10; 1; 70000.

### Decision

By the registered rule: **partial**. Every check was met and each of MU1 to MU7 was caught by its named catcher, but
the rule asks for no amendment, and P2 needed amendment 1 (a defect of the scratch script, not of the code or the
patches). An unamended run of these checks, as amended, completes the item (rule 13).

### Open questions for the maintainer

ADR 1074's question 1, unchanged, recommendation (a).

### For the lead: roadmap entries

> Status of F-1158: partial.

> ADR 1088, 2026-12-05, partial: on the code merged with main (e7b593967) inspect_mesh's mesh_origin, recipe and provided equal the file's own on all 13 build families (the four registry_* of F-1098 included) and list_meshes gives origin built on each; solid-only native files reported as ADR 1074; 21 other replies equal byte for byte to main's (75f4174e6); 7 of 7 mutations caught by their named catchers; one amendment (P2's scratch script read the patches through a text-mode pipe).

> Gap of F-1158: ADR 1088's checks met, but after one amendment (the scratch script of P2, every committed mutation patch applies, passed the patches through a text-mode pipe on Windows); an unamended run of ADR 1088's checks as amended completes the item (rule 13).

The same entries are `docs/roadmap/proposals/1088-F-1158.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (e17692a93); nothing above is changed, and this addendum adds no link. L1: `cargo test -p
rcfd-cli --release --test docs_site` with addendum 1 and the proposal on disk, 2 passed, 0 failed, exit 0; `python
scripts/roadmap_proposals.py check --at e7b593967c9d590112571179976e63f99a325bd5 --start 1162
docs/roadmap/proposals/1088-F-1158.json` exit 0 ("F-1158: todo -> partial; gap set; note + 485 characters"): met. N1:
`git diff --name-only e7b593967 e17692a93` lists the test file, this ADR and the proposal, and nothing else; this
addendum changes only this ADR: met. `python scripts/process_report.py --check`: one failure, "generated file is not
current: docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the registered rule: **partial** (every check
met and every mutation caught, after amendment 1).
