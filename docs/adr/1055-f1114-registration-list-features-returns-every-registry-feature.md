# ADR 1055: F-1114 registration: list_features returns every feature of the registry, with its default and conflicts

Status: **REGISTERED 2026-12-05, written before any code of F-1114 and before any run of its checks.** What was done
before this text: reading (below); the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` at the
base, unchanged, into the scratch target (exit 0); to test the commands' spelling at the base, `python
scripts/fmt_check.py rcfd-api` and `python scripts/fmt_check.py rcfd-mcp` (exit 0 each) and `cargo clippy -p rcfd-api -p
rcfd-mcp --all-targets -- -D warnings` (exit 0); `cargo test -p rcfd-cli --release --test docs_site` with this text in
the working tree, to check its links (2 passed). No code is written and no check of this registration was run. The work
stops after this commit (section "Existing tests this work would change"); results, if the work resumes, go in addenda at
the end, and nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1114-list-features-from-registry.md` ([the brief](briefs/f1114-list-features-from-registry.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1114-list-features-from-registry`, at the brief's commit a57f6fb7 (`a57f6fb795e88a752b6a9de85ba87b513041f846`), the base of every
comparison. Scratch folder `E:/projects/cfd/w49i-work/f1114-list-features-from-registry-scratch`.

## The item

The acceptance of F-1114 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. list_features (F-1026) returns the registry's features, each with every field F-1026 states and the registry's switch, default and conflicts; each entry F-1026 returned before is returned with the same path, kinds and variants; a test fails when a feature of the registry is missing from the reply. The reply golden of list_features, if one exists gains only the new fields; that golden edit is additive and waits for the maintainer's word at the merge. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** list_features returns the registry's features; **c2** each with every field F-1026 states and the
registry's switch, default and conflicts; **c3** each entry F-1026 returned before is returned with the same path, kinds
and variants; **c4** a test fails when a feature of the registry is missing from the reply; **c5** the reply golden of
list_features, if one exists, gains only the new fields (additive, held for the maintainer); **c6** defaults keep their
bits, `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. ADR 0942 in full (the plan: A5 "the
feature registry ... `list_features` (F-1026) reads it", A8 the workflow `list_features` then `set_feature`, and its table
"F-1026's 'one table' is the feature registry"). Of ADR 0989 (F-1026) the design D1 to D7, the section on existing tests,
the open questions and the maintainer's answers. The entries F-1026, F-1108 and F-1114 of `docs/roadmap.json`, read by a
script. At the base: `crates/rcfd-api/src/feature_catalogue.rs` in full; of `crates/rcfd-api/src/features.rs` the types
`Off`, `Switch`, `Attachment`, `Condition`, `Feature` and `schema_problems` (the off value against `default_value()`);
`Schema::default_value` and the `default` keys of `to_json_schema` in `crates/rcfd-core/src/settings.rs`; the registry
`crates/rcfd-api/rules/feature_registry.json` by a script (format `rcfd-feature-registry` 1; 69 features, 41 flow and 28
solid, none of case kind `setup`; every feature has the keys name, case, group, switch, attachments, settings,
checked_by, requires, conflicts and validation; 1 feature with conflicts, `statistics`; 1 with requirements; off values:
27 `empty`, 18 `absent`, 24 values); the descriptor and the call of `list_features` in `crates/rcfd-mcp/src/project.rs`;
the `list_features` row of `docs/mcp-tools.md`.

Rule 2, every existing test of `list_features`, of the catalogue and of the registry's listing: in full
`crates/rcfd-mcp/tests/list_features_f1026.rs` (L1, L1a ignored records; L1b, L2, L3, L4, N1, L5, L6); of
`crates/rcfd-mcp/tests/project_list_f270.rs` the block that takes `list_features` off the live list (it checks its place
and access class, not its reply); of `crates/rcfd-mcp/tests/tool_list_f275.rs` the project tool names (a name list);
the files of `crates/rcfd-mcp/tests/golden/` (`project_shapes.json`, `start_run_project_f1002.json`,
`tools_list_default.json`, `tools_list_project_f270.json`): none holds a reply of `list_features` (a search for
`list_features` finds it only in the tool-list golden, as its descriptor); the two readers of
`feature_catalogue::catalogue()` in `crates/rcfd-api/tests/planar_pair_defaults_f1147.rs` (K0, K0b: they print the
entries and assert only that something was printed) and `crates/rcfd-api/tests/planar_pair_tools_f1147.rs` (CA ignored,
CAB: the `sliding` entry's mesh needs, which this work leaves as they are). The hash tables are
`crates/rcfd-api/tests/baseline_hashes.rs`, `case_hashes_w48u.rs` and `w48v_case_hashes.rs`, read by name only: this
work touches no solver, case or mesh code.

Findings that decide the design:

1. **The catalogue already reads the registry.** Since ADR 0989 (D1 to D4) every entry comes from
   `FeatureRegistry::builtin()`; the one table of the module, `MESH_NEEDS`, holds only mesh needs the registry does not
   hold (ADR 0989 question 2). What F-1114 adds is therefore not the source but the reach and two fields.
2. **The reply holds 36 of the 69 features.** `catalogue()` skips a feature with no attachment and no row of
   `MESH_NEEDS` (ADR 0989 D2): the 33 skipped are the flow models and switches (`turbulence`, `energy`, `rheology`,
   `chemistry`, `electric`, `phase_change`, `multiphase`, `radiation`, `compressible_density_based`, `variable_density`,
   `scalars`, `species`, `viscosity_law`, `conductivity_law`, `specific_heat_law`, `thermal_interfaces`,
   `mesh_smoothing`, `layering`, `adaptation`, `statistics`, `udf`) and the solid analyses (`modal`, `buckling`,
   `prestressed_modal`, `rotating`, `cyclic_modal`, `harmonic`, `transient`, `direct_harmonic`, `time_stepping`,
   `fatigue`, `nonlinear`, `mesh_map`). c1 and c4 ("a feature of the registry is missing from the reply") read as every
   feature of the registry; ADR 0942 A8's workflow (`list_features` before `set_feature`, F-1115) needs the toggles that
   attach to no region too.
3. **The entry has no default and no conflicts.** `switch` holds `off`, `on` and `variant`; the registry's `conflicts`
   (and `requires`) are not in the reply.
4. **No reply golden of list_features exists**, so c5 is met by there being none to change, and the tool-list golden
   holds only the descriptor.

## Design

One file changes, `crates/rcfd-api/src/feature_catalogue.rs`; one test file is new. The descriptor of `list_features` in
`crates/rcfd-mcp/src/project.rs`, its arguments and its paging are not changed, so the tool-list golden is not changed.

- **D1, every feature.** `catalogue()` returns one entry per registry feature, in registry order, of every case kind:
  the skip of D2 of ADR 0989 is removed. A feature with no attachment and no mesh need has `attachments: []` and
  `mesh_needs: []`. Today 69 entries (41 flow, 28 solid); a `setup` feature, when one exists, has `case: "setup"`,
  no schema roots and so no variants, and is returned by a call without `case` (the `case` argument keeps its two values).
- **D2, `default`.** A new key of every entry: for a switch off at a value, the schema's default of the switch key
  (`Schema::default_value()` of the node at `switch.path`, read from the schema, not from the registry); for a switch off
  when absent or empty, the strings `"absent"` and `"empty"` (the key has no value of its own: the table is absent or the
  collection empty by default). By F-1108's test (`schema_problems`) it equals `switch.off` for every feature; it is
  read from the schema so that a reader sees the schema's own default.
- **D3, `conflicts`.** A new key of every entry: the registry's conflicts of the feature, each `{id, when,
  enforced_by}` as the registry holds them (`id` null when the registry has none), in registry order; `[]` when none.
  The registry's `requires` is not added (the acceptance names switch, default and conflicts; it is not covered).
- **D4, the keys of an entry F-1026 returned are unchanged.** `default` and `conflicts` are added after `validation` (and
  after `patch_kinds` in the boundaries entry); every other key is built by the code of ADR 0989, unchanged, so each of
  the 36 entries with the two new keys removed serialises to the bytes it had at the base.
- **D5, documentation.** The `list_features` row of `docs/mcp-tools.md` says "every feature of the registry" and names
  `default` and `conflicts` (the show_view section is not touched). The tool's description in `project.rs` is not
  changed (it is held by the tool-list golden; question 2).
- **D6, the tool** answers as before: paged under 36 000 bytes, `case` filter, nothing written.

Nothing that does not call `list_features` or `feature_catalogue::catalogue()` runs a changed line.

## Checks (rule 14)

The new test file `crates/rcfd-mcp/tests/list_features_f1114.rs` (header `ADR 1055`, `F-1114`), its tests on a fresh
project made by the helpers of `tests/common` (as `list_features_f1026.rs` does), each reading every page of
`list_features` by `next_offset`. Its walk of the schemas is the JSON Schema form (`to_json_schema()`), independent of the
module's walk over `Kind`, as ADR 0989's L4 is. BASE is `a57f6fb795e88a752b6a9de85ba87b513041f846`; the comparisons below are against the fixed commits
BASE and the head of this work, never `origin/main`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1 | `r1_every_registry_feature_is_in_the_reply`: names of every page without `case` against `FeatureRegistry::builtin().features`; with `case` flow and solid against that case's features | equal in order (69; 41 and 28 at the base registry) | F-1114 acceptance c1 | 69 equal | exact | code verification |
| N2 | c4 | `n2_a_missing_feature_is_named`: R1's comparison function applied to the reply with each one entry removed in turn | the removed feature named, for each of the 69 | F-1114 acceptance c4 | 69 of 69 | exact | code verification |
| R2 | c2 | `r2_every_entry_has_the_fields_of_f1026`: every entry has `name`, `case`, `case_path`, `switch`, `attachments`, `mesh_needs`, `variants`, `validation` (and `patch_kinds` for `boundary_conditions` alone); `case_path`, `switch`, `attachments` and `validation` equal the registry's by ADR 0989 D4's rule; the variant paths equal those of ADR 0989 D5 by the independent walk; every case, attachment and variant path resolves in the JSON Schema and every variant's values equal its `enum` | 0 entries not as stated | F-1026 acceptance (the fields it states; paths and enumerations equal the schema's); F-1114 acceptance c2 | 0 | exact | code verification |
| R3 | c2 | `r3_default_and_conflicts_are_the_registry_s`: `default` equals the JSON Schema `default` at the switch path for a value switch and `"absent"` or `"empty"` as the off word otherwise; `conflicts` equals the registry's conditions `{id, when, enforced_by}` in order; at least one entry with a conflict | 0 entries not as stated; at least 1 with conflicts | F-1114 acceptance c2 | 0; 1 (`statistics`) | exact | code verification |
| S1 | c3 | `s1_print_the_entries` (prints `S1 <name> <entry>` with only the keys of ADR 0989 D4, the new keys removed, one per entry) run once on a `git archive` copy of BASE with the new test file copied in (it calls only functions that exist at BASE) and once at the head; the scratch script `s1_compare.py` compares the line sets | each of the BASE lines (36) present byte for byte among the head's lines | F-1114 acceptance c3 | 36 of 36 | exact | unchanged default output |
| G1 | c5, c6 | `git diff --name-only <BASE> <head>` | only `feature_catalogue.rs`, the new test file and its mutation patch, `docs/mcp-tools.md`'s `list_features` row, this ADR and `docs/roadmap/proposals/1055-F-1114.json` (and the existing-test edits of the next section, if the maintainer allows them); no golden, `baseline_hashes.rs`, hash table, `view.rs`, `docs/roadmap.json`, ledger or index | the brief's list of owned files; rule 3 | as stated | exact | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; F-1114 acceptance c6 | pass | exact | unchanged default output |
| E1 | c3, c6 | the unedited existing tests: `cargo test -p rcfd-mcp --release --test list_features_f1026 --test tool_list_f275 --test project_list_f270` and `cargo test -p rcfd-api --release --test planar_pair_tools_f1147 cab_` | pass, except L2 and L3 of `list_features_f1026.rs` (next section) | rule 2 | L2, L3 fail; the rest pass | exact | unchanged default output |
| P1 | rule 7 | `python scripts/fmt_check.py rcfd-api`, the same for `rcfd-mcp`; `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`; `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-mcp --release --lib`; `cargo test -p rcfd-cli --release --test docs_site`; `cargo test -p rcfd-mcp --release --test show_view_section_f1007` (docs/mcp-tools.md is read by it); `python scripts/roadmap_proposals.py check --start 1152 --at <BASE> docs/roadmap/proposals/1055-F-1114.json` | exit 0 each | rule 7; rule 9 | pass | exact | code verification |
| L6 | c1 | the existing L6 of `list_features_f1026.rs` on the 69 entries | largest page under 36 000 bytes | ADR 0989 D6 (`TEXT_BUDGET`) | about 42 000 bytes in all, two pages | exact | code verification |

The margin is the limit divided by the estimate; "exact" where the limit is an equality. L6 is a row of E1 named apart
because the reply grows: at an estimated 600 bytes an entry (not measured before this text), 69 entries take two pages
at the default limit. `python scripts/process_report.py --check` is run last and its result reported (rule 7).
Each registered run is made once.

### Negative controls and mutations (rule 16)

N2 is the negative control of c4. Mutations, each on a `git archive` copy of the code commit, applied by a scratch
script with a guard that the original text is present once and the mutated text present after, compiled first
(`cargo build --release -p rcfd-mcp --tests`), then run from a fresh target folder with the named test alone, once:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | the skip of ADR 0989 D2 restored in `catalogue()` (`if f.attachments.is_empty() && needs.is_empty() { continue; }`) | the 33 features without a region | R1 |
| M2 | the last registry feature left out (`for f in reg.features.iter().take(reg.features.len() - 1)`) | `mesh_map`, the last solid feature | R1 |
| M3 | `default` is null for a value switch | the 24 value switches | R3 |
| M4 | `conflicts` always `[]` | `statistics` | R3 |

M1 is committed as `crates/rcfd-mcp/tests/list_features_f1114.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test list_features_f1114 r1_every_registry_feature_is_in_the_reply`.

## Existing tests this work would change

Rule 2, and the lead's instruction for this work that it has no exception: two existing tests of
`crates/rcfd-mcp/tests/list_features_f1026.rs` fail as soon as D1 returns the 33 features without a region, by what they
assert, not by a defect:

- `l2_the_catalogue_holds_the_region_features` asserts the reply's names equal `expected_names`, which keeps only
  features with an attachment or a row of `MESH_NEEDS` (36): the reply would hold 69;
- `l3_each_entry_has_path_kinds_needs_variants_and_status` counts an entry with neither a region kind nor a mesh need as
  not as stated: 33 such entries.

L1b, L4, N1, L5 and L6 hold under the design (L4 and N1 walk whichever entries the reply holds; L6 pages them). The edit
the work would need, in the form of ADR 0989 amendment 2's records: `#[ignore = "ADR 1055: record of L2 (met in ADR
0997's run); list_features now returns every registry feature (F-1114), checked by R1 of list_features_f1114.rs"]` on
L2, and the same on L3 naming R2, with nothing else of either test changed; R1 and R2 take over their clauses for all 69
entries (R2 keeps L3's checks of the mesh needs of `mrf`, `sliding`, the periodic pairs and the patch kinds of
`boundary_conditions` by including L3's code for those entries). So nothing of D1 to D6 is written here; question 1 asks
for the maintainer's word. With it, the code, the run and the two ignore lines follow this registration unamended (the
ignore lines in their own commit before the run, named in the addendum).

## Size

Size (agent): partial; 1; 2; 2; 130000

(Expected outcome partial, as the work stops here for question 1; one further registration expected (the run after the
answer, or an amendment if the answer is (b) or (c)); two heavy runs on the shared machine when it resumes (the release
tests with `baseline_hashes`, and the four mutation runs counted as one); two questions for the maintainer; about
130 000 bytes read.)

## Decision rule

**done** for F-1114 if R1, N2, R2, R3, S1, G1, B1, E1 (with L2 and L3 as ignored records by the maintainer's word) and
P1 are met in their registered run with no amendment, and each of M1 to M4 is caught by its registered check;
**partial** otherwise, naming the check that missed or was not run. A missed limit is recorded with its number and held
as a `*_known_miss` record (rule 2). If the work stops here, F-1114 stays todo with this registration as its record.

## Not covered

- The registry's `requires` and `checked_by` in the reply (not named by the acceptance).
- The tool's description text, which still says "features that attach to named regions" (question 2).
- A `setup` feature: none exists; D1 returns it without variants.
- The whole crates' integration suites (rule 7).

## Open questions for the maintainer

1. **The two existing tests that hold the reply to the region features.** L2 and L3 of `list_features_f1026.rs` assert
   that the reply holds only features with a region or a mesh need. (a) Allow the two ignore lines of the section above
   (records of L2 and L3, nothing else changed), with R1 and R2 taking over their clauses for every feature
   (recommended: c1 and c4 ask for every feature, and ADR 0942 A8's `set_feature` needs the toggles that attach to no
   region); (b) keep the default reply at the 36 region features and return the others only for a new argument (say
   `all: true`), which still changes an existing test (L1b asserts the arguments are exactly `case`, `offset` and
   `limit`) and adds a property to the tool-list golden's entry; (c) read "the registry's features" as the region
   features already returned and add only `default` and `conflicts` to them, which changes no existing test but leaves
   the toggles out of the reply and misreads c4. Recommended (a). Not taken: it needs an edit of existing tests, which
   only the maintainer can allow. Until it is answered the work stops here.
2. **The tool's description.** It says "catalogue of the flow and solid case features that attach to named regions"
   and lists the fields; with D1 that first phrase is no longer exact. (a) Leave it, and say it in the
   `docs/mcp-tools.md` row (registered: no golden changes); (b) change the description to "every feature of the feature
   registry" with `default` and `conflicts`, which changes the existing text of the tool-list golden's entry (not an
   additive edit) and needs the maintainer's word at the merge. Recommended (b) at the merge, after the run of this
   registration, because the description is what a client reads; not taken, as it changes a golden.

## Addendum 1 (2026-12-05): the maintainer's answers, the new base, and the description's wording, before any code

Written before any code of D1 to D6 and before any run of a check above.

**The answers.** The maintainer's answer of 2026-12-05, recommended option taken, to both questions, as the lead gave it:

> Question 1 (a): add the two ignore lines that turn list_features_f1026's L2 and L3 into records, exactly as the
> registration states, with nothing else changed in them. The new R1 and R2 take over their clauses for all 69 features.

> Question 2 (b): change the tool description so it no longer says "features that attach to named regions". Name the
> new wording in Addendum 1 before the code. This edits the existing text of the recorded tool-list golden, and the
> maintainer approved that edit. Make it on your branch, list the exact diff in the addendum, and run every test that
> reads the tool list or docs/mcp-tools.md (`show_view_section_f1007` included). Correct the docs row too.

**The new base.** `git merge origin/main` on the branch was a fast-forward (the registration commit d063ffab is already
on main), so there is no merge commit: the branch head after it, `53edc37ed18da26c19975ddc4ec7da365bc39e5c` (53edc37e),
is the new base. No file under `crates/` differs between the registration's base a57f6fb7 and 53edc37e (`git diff
--stat` of the two under `crates/` is empty), so S1's archive of BASE is made of 53edc37e, and G1 is `git diff
--name-only 53edc37e <head>`; every comparison is between that commit and the head of this work, never `origin/main`.

**The commits that follow, in order.** (1) This addendum alone. (2) The two ignore lines alone, on
`crates/rcfd-mcp/tests/list_features_f1026.rs`, as the section "Existing tests this work would change" states them:

    #[ignore = "ADR 1055: record of L2 (met in ADR 0997's run); list_features now returns every registry feature (F-1114), checked by R1 of list_features_f1114.rs"]
    #[ignore = "ADR 1055: record of L3 (met in ADR 0997's run); list_features now returns every registry feature (F-1114), checked by R2 of list_features_f1114.rs"]

the first above `l2_the_catalogue_holds_the_region_features`, the second above
`l3_each_entry_has_path_kinds_needs_variants_and_status`, nothing else of the file changed. (3) The code of D1 to D4,
the new test file, the description, the golden and the docs row. (4) The mutation patch. Then the run, and the results
in a further addendum.

**The description (question 2 (b)).** D5's sentence "The tool's description in `project.rs` is not changed" is replaced
by the answer: the `description` of `list_features` in `crates/rcfd-mcp/src/project.rs`, and the same string in the
`list_features` entry of `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`, change in exactly two places,
nothing else of the descriptor or the golden changed (its arguments, access and place are as before):

    - Read-only catalogue of the flow and solid case features that attach to named regions, built from the feature registry (F-1108), the case schemas and a table of mesh needs: for each feature
    + Read-only catalogue of every feature of the feature registry (F-1108), with or without a region to attach to, built from the registry, the case schemas and a table of mesh needs: for each feature

    - variants [{path, values}] (the schema's enumerations of its switch and settings) and validation {status, items} (the roadmap status and the items that state it). Filter by case;
    + variants [{path, values}] (the schema's enumerations of its switch and settings), validation {status, items} (the roadmap status and the items that state it), default (the schema's default of the switch key, or absent or empty) and conflicts [{id, when, enforced_by}] (the registry's conflicts of the feature). Filter by case;

The comment above the descriptor (`// ADR 0989 (F-1026) D6: the catalogue of the features that attach to named
regions, ...`) and the module comment of `feature_catalogue.rs` say "every feature of the registry (ADR 1055)" in the
same commit. The `list_features` row of `docs/mcp-tools.md` changes in the same two places, in its own words: "the
catalogue of every feature of the feature registry, with or without a region to attach to" followed by links to ADR 0989 and ADR 1055, and, after `validation` {`status`, `items`}, "`default` (the schema's default of the switch key, or `absent`
or `empty`), `conflicts` [{`id`, `when`, `enforced_by`}] (the registry's conflicts of the feature)"; nothing outside that
row, and nothing of the show_view section.

**What this changes in the checks, stated before the run.** G1's list of changed files gains, by the maintainer's word,
`crates/rcfd-mcp/src/project.rs` (the description and its comment) and
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` (the description only); its limit is otherwise as
registered. A new row, **E2**, runs every test that reads the tool list or `docs/mcp-tools.md`, unedited, limit pass:
in rcfd-mcp `build_mesh_f1088`, `doc_counts_f1021`, `golden_every_tool_f1001`, `import_mesh_units_f1024`,
`inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `project_list_f270`, `project_runs_w48f`, `project_w48f`,
`show_view_description_f1005`, `show_view_section_f1007`, `solid_tools_f405`, `tool_list_f275` (the files under
`crates/rcfd-mcp/tests` that name the tool-list golden, `list_features` or `mcp-tools.md`), and in rcfd-api
`errors_catalogue_adr0730` (it names `mcp-tools.md`). The set-up build `cargo build --release -p rcfd-cli -p rcfd-runner
-p rcfd-mcp` (the tests of rcfd-mcp spawn rcfd-runner) is run at the head before the tests, exit 0 required. P1's
proposal check is run as the lead now gives it, `python scripts/roadmap_proposals.py check --start 1154 --at
53edc37ed18da26c19975ddc4ec7da365bc39e5c docs/roadmap/proposals/1055-F-1114.json` (main has issued F-1152 and F-1153
since the registration). Every other row, limit and mutation is as registered. Whether the widening of G1 and the new
row count as an amendment under the decision rule is for the lead; they follow from the maintainer's answer, and no
limit of the registration is changed.

## Addendum 2 (2026-12-05): results

The run of the code of 66789b79 (`66789b7906cb916e290b14338bd5a202f6bea33b` is the head before this addendum), each
registered run made once, in the release profile, into the scratch target
`E:/projects/cfd/w49i-work/f1114-list-features-from-registry-scratch/target`. Commits after the registration, in order:
7d3488ac (Addendum 1 alone), e1d95330 (the two ignore lines alone), 7ae3a5e5 (the code of D1 to D4, the new test file,
the description, the golden's text and the docs row), 66789b79 (the M1 patch), then this addendum with the proposal
file. The set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` at the head: exit 0.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | equal in order, 3 of 3 calls | 3 of 3: 69 of 69 without `case`, 41 of 41 flow, 28 of 28 solid | met |
| N2 | the removed feature named, for each of the 69 | 69 of 69 named, baseline 0 problems | met |
| R2 | 0 entries not as stated | 69 entries, 0 not as stated | met |
| R3 | 0 entries not as stated; at least 1 with conflicts | 0 of 69 not as stated (24 value switches); 41 with conflicts | met |
| S1 | each BASE line (36) present byte for byte at the head | 36 of 36 (69 lines at the head) | met |
| G1 | only the files registered and widened by Addendum 1 | 9 files: feature_catalogue.rs, project.rs, tools_list_project_f270.json, list_features_f1026.rs (the two ignore lines), list_features_f1114.rs and its mutation patch, this ADR, docs/mcp-tools.md, the proposal file; no hash table, other golden, view.rs, roadmap, ledger or index | met |
| B1 | pass | 3 passed, 1 ignored (an existing record) | met |
| E1 | pass, L2 and L3 as records | list_features_f1026 5 passed, 4 ignored (L1, L1a, L2, L3 records); tool_list_f275 8 passed; project_list_f270 1 passed; planar_pair_tools_f1147 cab_ 1 passed | met |
| L6 | largest page under 36 000 bytes | 35 619 bytes; the entries of limit 1 equal byte for byte | met |
| E2 | pass | build_mesh_f1088 9, doc_counts_f1021 4, golden_every_tool_f1001 1, import_mesh_units_f1024 1, inspect_mesh_f1023 9, inspect_mesh_list_f1023 1, project_runs_w48f 3, project_w48f 10, show_view_description_f1005 4, show_view_section_f1007 7, solid_tools_f405 5 passed (existing ignored records only); errors_catalogue_adr0730 5 passed | met |
| P1 | exit 0 each | fmt rcfd-api and rcfd-mcp 0; clippy -D warnings 0; rcfd-api --lib 160 passed; rcfd-mcp --lib 18 passed; docs_site and the proposal check below | met |

Mutations (each on a `git archive` copy of 66789b79, guarded, built with `cargo build --release -p rcfd-mcp --tests
--target-dir target/mutation` (exit 0 each), then the named test alone, once; one target folder, new for these runs,
served the four builds in turn, not one folder each):

| Id | Caught by | What it printed |
|---|---|---|
| M1 | R1 | 0 of 3 calls equal; 36 entries without `case`, solid 16 of 28 |
| M2 | R1 | 1 of 3 calls equal; `missing mesh_map` |
| M3 | R3 | 24 of 69 not as stated (each value switch's default null) |
| M4 | R3 | 41 of 69 not as stated, 0 with conflicts |

4 of 4 caught. M1 is committed as `crates/rcfd-mcp/tests/list_features_f1114.mutation.patch`; `git apply --check` of it
on the head: applies.

**Deviations.** (1) R3's estimate was 1 entry with conflicts (`statistics`), counted from the conflicts written inside
the registry file's features; the registry as `FeatureRegistry::builtin()` loads it also merges the file's top-level
`conditions` lists into the features (`features.rs`, the `kind` "conflicts" of each condition), so 41 features have
conflicts. The reply gives the registry's conflicts as it holds them (D3), and the limit (at least 1) is met; the
estimate was wrong, not the limit. (2) The four mutation builds shared one new target folder, built in turn, where the
registration says "a fresh target folder"; each build compiled the mutated source and its test ran on it. (3) D5's
description sentence and G1's file list follow Addendum 1 (the maintainer's answer to question 2), written before the
code. No limit was changed and no check was run twice.

**Not run.** The whole crates' integration suites (rule 7); the lead's run of the committed patch.

**Decision by the registered rule.** Every check met and each of M1 to M4 caught by its registered check, defaults
bit-identical (B1, S1, the unedited E1 and E2). The rule asks also for "no amendment": the only change after the
registration is Addendum 1, which records the maintainer's answers, both options the registration offered, and changes
no check or limit. Proposed **done**; if the lead counts Addendum 1 as an amendment under the rule, partial with the
reason "the description changed by Addendum 1".

Size (actual): done; 0; 2; 2; 160000 (no further registration; the release tests and the mutation runs as the two heavy
runs, with the base copy's build for S1 beside them; the two questions answered on 2026-12-05).

### Golden edit for the maintainer at the merge

`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`: in the `list_features` entry the `description` only, the
two replacements Addendum 1 lists, approved by the maintainer's answer of 2026-12-05 to question 2; the other 79 tools
and every other key of the entry are unchanged (compared as JSON).

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Status: done.

> ADR 1055, 2026-12-05, done: list_features returns all 69 features of the feature registry (41 flow, 28 solid, each case filter equal to the registry in order), each with the fields of F-1026, the schema's default of its switch and the registry's conflicts (41 with conflicts); the 36 entries returned before keep their bytes, a missing feature is named (69 of 69), 4 of 4 mutations caught, baseline_hashes unedited; L2 and L3 of F-1026 became records and the tool's description changed by the maintainer's answers of that day.
