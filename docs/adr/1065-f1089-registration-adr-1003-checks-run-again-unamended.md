# ADR 1065: F-1089 registration: ADR 1003's checks run again, unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code, test or docs file is changed by this
work; the code is that of the merge commit 1fb2d63c5 (`1fb2d63c52a3d0e46a42b5d793dcc639a2c47ff3`). Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05 under
rule 13 (a follow-up of F-1089 with no acceptance clause of its own, registered under that item). It answers the brief
`docs/adr/briefs/f1089-inspect-mesh-recipe.md` ([the brief](briefs/f1089-inspect-mesh-recipe.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1089-inspect-mesh-recipe`.
Scratch folder `E:/projects/cfd/w49i-work/f1089-inspect-mesh-recipe-scratch` (this work's files under its `r1065`).

Size (agent): done; 0; 10; 0; 80000

## Why

[ADR 1003](1003-f1089-registration-inspect-mesh-recipe-and-provided-structures.md) decided **partial**: every row of its
checks was met in one run and every mutation that ran was caught, but after two amendments (amendment 1: the file's
origin is the key `mesh_origin` in `inspect_mesh`, which already had a key `origin`; amendment 2: the committed mutation
MU2 did not compile in its first form and became MU2b), so its decision rule, which asks for no amendment, gave partial.
This registration runs ADR 1003's checks as they stand after its amendments, with the same limits, once each, on the code
merged with main, with no amendment.

ADR 1003's question 1 (the origin on every row of `list_meshes`) is answered, on the lead's word of 2026-12-05: option
(a), the recommended option taken (the origin on the rows of `.rcfdmesh` files only). The code at 1fb2d63c5 already
does (a), so nothing changes for it.

## The merge

`git merge origin/main` (not a rebase) on the branch at fec4d737d made 1fb2d63c5, with no conflict. Its parents are
fec4d737d (ADR 1003's addendum, the branch) and 53edc37ed (`53edc37ed18da26c19975ddc4ec7da365bc39e5c`, origin/main when
merged). `git diff --stat 53edc37ed 1fb2d63c5` names the seven files of ADR 1003's work: ADR 1003,
`crates/rcfd-workspace/src/inventory.rs`, `crates/rcfd-workspace/src/meshes.rs`, `docs/mcp-tools.md`,
`crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.rs`, its `.mutation.patch` and `docs/roadmap/proposals/1003-F-1089.json`.
Main changed neither `inventory.rs` nor `meshes.rs` since 965ae3b7 (`git diff --stat 965ae3b7 53edc37ed` over
`crates/rcfd-workspace` names `build.rs`, `build/solid.rs`, `view.rs` and a new test only; over `crates/rcfd-io/src`,
`crates/rcfd-mesh`, `crates/rcfd-project` and `crates/rcfd-mcp/tests/common` nothing), so the lines that ADR 1003's
mutations change are at the same line numbers (796, 797, 806, 829, 836 and 959 of `inventory.rs`, 719 of `meshes.rs`,
read again at 1fb2d63c5). Every test file, data file and tool ADR 1003 names exists at 1fb2d63c5.

## What was read

ADR 1003 in full (its amendments 1 and 2 and addendum 1), AGENTS.md, the rules (version 6) and the brief, in this
conversation; the acceptance of F-1089 from `docs/roadmap.json` at 1fb2d63c5 by a script (unchanged from ADR 1003's);
ADR 1046 (the form of a run-again registration); the scratch script of ADR 1003's mutation run (the `sed` lines of MU1 and
MU3 to MU7); the lines of `inventory.rs` and `meshes.rs` those mutations change; the test file's names and its D1
environment variables; `scripts/process_report.py` (section r); `python scripts/roadmap_proposals.py check --help`.

## The item

The acceptance of F-1089, unchanged; clauses a1 to a7 as ADR 1003 names them. The design is ADR 1003 D1 to D5 with
amendment 1 (the key `mesh_origin`); the projects P0 and P1, the set D and the fixed folder `<temp>/rcfd-f1089-d1/proj`
are ADR 1003's. Every shell of this work sets `CARGO_TARGET_DIR` (the scratch folder's `target` in the worktree, and the
named folders below on the copies), `CARGO_BUILD_JOBS=8`, and `TMP` and `TEMP` to the scratch folder's `r1065/tmp`, so the
base and the head runs of D1 see the same fixed folder.

## Checks (rule 14)

`<M>` is 1fb2d63c52a3d0e46a42b5d793dcc639a2c47ff3 (the merge commit, the code of every run); `<B>` is
965ae3b7b260b40d610153ea414852567e3e0f92 (ADR 1003's reference commit, the base of D1); `<P>` is
53edc37ed18da26c19975ddc4ec7da365bc39e5c (the merge's main parent); `<R>` is the commit of this registration.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S0 | a1 | step 0: `python scripts/fmt_check.py rcfd-workspace rcfd-mcp`; `cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` | exit 0 each | rule 7 | exit 0 | 1 | code verification |
| C1 | a2, a5 | ADR 1003 C1 as amended (`mesh_origin` `built`), `c1_built_meshes_report_the_recipe_and_counts_of_the_file` | 4 of 4 meshes, 0 differing items | ADR 1003 C1 (the acceptance a2, a5; tolerance table row "Bit-identity of default output") | 0 | 1 | code verification |
| C2 | a2 | ADR 1003 C2 as amended, `c2_a_case_on_a_built_mesh_reports_the_same` | equal | ADR 1003 C2 (the acceptance a2) | equal | 1 | code verification |
| C3 | a2 | ADR 1003 C3 as amended, `c3_provided_structures_report_their_own_counts` | 0 differing items | ADR 1003 C3 (the acceptance a2) | 0 | 1 | code verification |
| C4 | a3 | ADR 1003 C4, `c4_list_meshes_gives_the_origin_of_native_files` | 8 of 8 origins as stated; 0 other rows with another key | ADR 1003 C4 (the acceptance a3) | as stated | 1 | code verification |
| C5 | a2 | ADR 1003 C5, `c5_replies_stay_under_the_budget` | at most 36 000 bytes each | ADR 1003 C5 (the acceptance of F-1023) | under 8 000 | 4.5 | code verification |
| C6 | a2 | ADR 1003 C6, `c6_a_truncated_native_file_is_refused_with_its_place` | refused as stated | ADR 1003 C6 (ADR 0944 D5) | as stated | 1 | code verification |
| C7 | a2, a3 | ADR 1003 C7, `c7_inspect_and_list_write_nothing` | 0 files changed | ADR 1003 C7 (ADR 0938) | 0 | 1 | code verification |
| D0 | a4 | ADR 1003 D0 as amended, `d0_other_meshes_gain_no_new_key` | 0 keys | ADR 1003 D0 (the acceptance a4) | 0 | 1 | unchanged default output |
| D1 | a4, a7 | ADR 1003 D1 as amended: the replies of the set D at `<M>` against those the same test file makes on a `git archive` of `<B>`, `d1_other_meshes_keep_their_bytes_against_the_base` | every reply equal byte for byte; the two native replies equal with the new keys taken out | ADR 1003 D1 (the acceptance a4, a7; tolerance table row "Bit-identity of default output") | equal | 1 | unchanged default output |
| G0 | a6 | `git grep -l -e '"used_by"' -e '"regions_total"' <M> -- '*.json' '*.jsonl' '*.snap'` lists no file, and `git diff --stat <P> <M> -- crates/rcfd-mcp/tests/golden crates/rcfd-mcp/src/project.rs` is empty | 0 files | ADR 1003 G0 (rule 3; the acceptance a6) | 0 | 1 | unchanged default output |
| N1 | a4, a7 | `git diff --name-only <P> <M>` | exactly the seven files of the section "The merge" and none else | ADR 1003 N1 (rule 3; ADR 0996, fixed commits) | 7 files | 1 | unchanged default output |
| N2 | a4, a7 | `git diff --name-only <M> <R>` | this ADR alone | the lead's word (no code or test change); rule 3 | 1 file | 1 | unchanged default output |
| DE | a4, a7 | ADR 1003 DE at `<M>`: `--lib` of `rcfd-workspace` and `rcfd-mcp`; `rcfd-mcp` `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `build_mesh_f1088`, `define_region_f1027`, `mesh_setup_f272`, `doc_counts_f1021`; `rcfd-workspace` `mesh_f272`, `import_units_f1024`; `rcfd-api` `case_hashes_w48u`, `w48v_case_hashes` | 0 failed, files unedited | ADR 1003 DE (rule 3; the acceptance a7) | 0 failed | 1 | unchanged default output |
| B1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes` at `<M>` | pass, file unedited | ADR 1003 B1 (rule 3; the acceptance a7) | pass | 1 | unchanged default output |
| P1 | a1 | `git apply --check` of `crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.mutation.patch` without its first line, at `<M>`; its `# expect-fail:` line names a test of the file | applies; the test exists | rule 16 | applies | 1 | code verification |
| L1 | a1 | after addendum 1: `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1154 docs/roadmap/proposals/1065-F-1089.json` | exit 0 each | rule 7; rule 9 | exit 0 | 1 | code verification |

**The run**, each command once, in this order. Set-up: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` in
the worktree. Then:

1. S0.
2. The base record: `git archive <B>` into the scratch folder's `r1065/base-src`, with the test file of `<M>` copied in,
   `CARGO_TARGET_DIR` the new folder `r1065/target-base`; there `F1089_REPLIES=<scratch>/r1065/base.json cargo test -p
   rcfd-mcp --release --test inspect_mesh_recipe_f1089 d1_ -- --ignored --nocapture` (it records and asserts nothing).
3. In the worktree at `<R>`: `cargo test -p rcfd-mcp --release --test inspect_mesh_recipe_f1089 -- --test-threads=1
   --nocapture` (C1 to C7, D0), then `F1089_REPLIES=<scratch>/r1065/head.json F1089_BASE=<scratch>/r1065/base.json cargo
   test -p rcfd-mcp --release --test inspect_mesh_recipe_f1089 d1_ -- --ignored --nocapture` (D1).
4. G0, N1, N2 and P1 by their commands.
5. DE: `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-mcp --release --test
   inspect_mesh_f1023 --test inspect_mesh_list_f1023 --test build_mesh_f1088 --test define_region_f1027 --test
   mesh_setup_f272 --test doc_counts_f1021`; `cargo test -p rcfd-workspace --release --test mesh_f272 --test
   import_units_f1024`; `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes`. Then B1.
6. The mutations (below).
7. After addendum 1: L1, then `python scripts/process_report.py --check` (reported; only a generated file that is not
   current, such as `docs/adr/index.md`, may fail, and it is left to the lead).

Every limit is ADR 1003's, unchanged; S0, N2, P1 and L1 are the checks rule 7 and rule 16 ask beside them, given rows here
so that each has a limit and a kind.

## Mutations (rule 16)

ADR 1003's MU1, MU2b (amendment 2) and MU3 to MU7, each run once. Each from its own fresh copy: `git archive <M>`
extracted into the new folder `r1065/mu<k>/src`, the mutation made there, then a guard, then `cargo test -p rcfd-mcp
--release --test inspect_mesh_recipe_f1089 -- --test-threads=1` with `CARGO_TARGET_DIR` the new, empty folder
`r1065/mu<k>/target`. The guard: the mutated text is present in the file (a `grep -F` of the text in the column "Guard"
finds it, a text that `<M>`'s file does not hold; MU5's guard compares the line itself) and the file differs from `<M>`'s (`cmp`); a guard that fails stops that mutation before the build, and it is
recorded as not a run. A mutation is caught when its named catcher fails in that run; the other tests' outcomes are
recorded beside it. Line numbers are those of `<M>`, `I` is `crates/rcfd-workspace/src/inventory.rs` and `W` is
`crates/rcfd-workspace/src/meshes.rs`.

| Id | Mutation | Guard | Catcher |
|---|---|---|---|
| MU1 | I 796 `=> "built",` to `=> "recipe",` and I 797 `Some(_) => "recipe",` to `Some(_) => "built",` (D3 inverted) | `Some(_) => "built",` | C1 |
| MU2b | the committed patch, its first line left out, applied with `git apply` (the last entry of `recipe_counts` dropped) | `rc.pop_last();` | C1 |
| MU3 | W 719 `if e.kind == "file" && e.path.ends_with(".rcfdmesh") {` to `if true {` (origin on every row) | `            if true {` | C4 |
| MU4 | I 806 `c.len().saturating_sub(1)` to `c.len()` (lattice planes, not cells) | `c.len()).collect::<Vec<_>>(),` | C3 |
| MU5 | I 836 `continue;` to `{}` (both patches of each pair listed) | the line 836 is `{}` after its indent | C3 |
| MU6 | I 959 `if is_native(&fp) {` to `if false && is_native(&fp) {` (the case form adds no key) | `if false && is_native(&fp) {` | C2 |
| MU7 | I 829 the blocks `a` and `b` swapped (`"a": block(&b.b_patch, &b.b), "b": block(&b.a_patch, &b.a)`) | `"a": block(&b.b_patch, &b.b)` | C3 |

The catcher of MU1 is C1 (ADR 1003's run caught it by C1, C3 and C4); of MU3, C4 (ADR 1003's by C4 and D0); each other's is
the one check ADR 1003 named. The committed mutation stays ADR 1003's MU2b patch, unchanged; P1 checks that it applies.

## Decision rule

**done** for F-1089 if every check (S0, C1 to C7, D0, D1, G0, N1, N2, DE, B1, P1, L1) is met in its one run with no
amendment of this ADR, and each of MU1, MU2b and MU3 to MU7 is caught by its named catcher; **partial** otherwise, naming
the check that missed or the mutation that was not caught or not a run (a guard that fails, or a copy that does not
compile, is not a run). `process_report.py --check` is reported; a failure it names that is only a generated file not
current is left to the lead and does not decide.

## Not covered

As ADR 1003: the solid mesh of a native file and its node sets (`inspect_mesh` refuses a native file without a
finite-volume mesh), a recipe's later steps, the tools' descriptions, the Studio. **The families merged since 965ae3b7.**
ADR 1003's a5 checks were registered on the build-recipe items merged at 965ae3b7, F-1088 alone (`cavity_2d`); main now
holds the build families of F-1091 (`cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`,
`annulus_3d_sector`, `pipe_sweep`, [ADR 1008](1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md))
and the solid families `box` and `fan_blade` of F-1097
([ADR 1012](1012-f1097-registration-build-recipes-of-the-solid-box-and-fan-blade.md)). This run, on the lead's word, adds
no check, so it does not measure a5 on those families; whether a5 asks for them now is for the lead.
