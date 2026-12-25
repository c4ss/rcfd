# ADR 1360: F-1115 registration: `set_feature` switches a registry feature on or off and attaches it to named regions

Status: **REGISTERED 2026-12-22, written before any code of F-1115 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1115-set-feature.md` ([the brief](briefs/f1115-set-feature.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1115-set-feature` on be2bcb4f1 ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1115-scratch`, one target folder per source tree.

Size (agent): done; 0; 0; 1; 400000

## The acceptance, by clause

- **a.** `set_feature {case, feature, enabled, regions, params}` writes the registry's switch and attachment keys through `edit_case`'s rule: one journal line, one revision of F-1034.
- **b.** It returns the feature's resolved state and the `validate_case` diagnostics of its requirements and conflicts.
- **c.** Off writes the registry's off value; a case toggled on and then off without other edits is byte-equal to the case before.
- **d.** A region of the wrong kind or a missing one is refused with the valid names of that kind and the nearest three, nothing written.
- **e.** A toggled case runs with the bits of the same case edited by hand.
- **f.** The tools-list golden gains only this tool.
- **g.** Defaults keep their bits; `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

The lead adds: the registry is the only source of what is written, with no list of features in the tool's code.

## What was read

ADRs 0942 (A5, A8), 0947, 0956 (D4), 0960, 0965 (D4), 0998, 1007 (D3, D5, D9), 1078 and 1250. Code: `features.rs`, `feature_catalogue.rs`, `case_text.rs`, `validate_case.rs` and `feature_rules.rs`, `solid_case.rs::parse_toml_in`; in
`rcfd-workspace` `write.rs`, `recipes.rs`, `revisions.rs`, `journal.rs`, `feed.rs`; `atomic.rs::replace_if_hash_with`; `rcfd-mcp`'s `project.rs`; the tool-list tests. The registry holds 70 features: 42 flow, 28 solid. No external source is needed. Nothing was run.

## Design

**D1. The call.** `case`, `feature` and `enabled` are required; `regions`, `params`, `base_hash`, `dry_run` and `reason` are optional. The acceptance's call has no `base_hash`: without one the write is compared with the bytes this call read; with one, a changed file is
refused with 1200 as in `edit_case`. The tool is of class `write_files`, listed after `define_region`, and answered by a method of the workspace.

**D2. On, from the registry's switch.** The off form decides, and nothing else does:

- off at a value: the switch's `on` value where the registry gives one; `true` where off is `false`; else (an enumeration such as a model) `params` must hold the switch's path with a value other than off, and without it the call is refused with the schema's allowed values;
- off when `absent`: the table at the path, with the keys given, or its bare header when none is given;
- off when `empty`: one entry per region, or the entries `params` names; with a `variant`, its key and value in each.

**D3. Regions.** `regions` is a list of names, which goes to the feature's attachment when it has exactly one; or an object from an attachment path of the registry to a name or list. A feature with several attachments needs the object. For a path with `{name}` one entry is made per region: an
entry of this feature that already names the region is used again, else the entry gets the region's name, else (taken by another feature) `<region>_<feature>`, else the call is refused. The object may also use the path with the entry's name written in. For `boundaries.{name}` the region is the entry. Several `{name}` paths
are paired by position and need equal lengths. An attachment without `{name}` gets exactly the regions given, in place of what it held. Where the key's own table has a field `zone` whose enumeration holds the key's last part, `zone` is set to it (the convention `validate_case` reads
by, ADR 1007 D3); this is found in the schema, not by feature.

**D4. `params`** are `{dotted path: value}` as `edit_case`'s `set`. A path must lie in the feature's `settings` tables or be its switch; `{name}` stands for each entry of this call; a literal entry must be of this feature. An attachment key is refused there, so no region passes unchecked.

**D5. Region check (d).** The names come from the case with this feature taken out, so that a feature that changes the mesh (excluded zones, joined pairs) is checked against the mesh it acts on. Flow: patches, cell zones and face zones of the built mesh. Solid: the case's sets. The
fault is `validate_case`'s own VC220 (another kind) or VC200 (none), with `valid`, `valid_total` and `nearest`: error 1003, `data.diagnostics`. A patch is refused too, where `validate_case` only warns.

**D6. The write.** As `edit_case`: the file must be a valid case before and after (flow: schema and semantic checks; with a `mesh` key changed the mesh must build; solid: `SolidCase::parse_toml_in`, which `edit_case` does not take); the lines are placed by `case_text`; the new text is parsed
again and must hold exactly the expected document, else 1003 and nothing is written. Then `replace_if_hash_with` with one journal line (`who` `set_feature`, `feature`, `enabled`, `changes`, `undo`) and one revision. A call that changes no byte writes nothing (`written: false`).

**D7. Off and the bytes (c).** The off value alone cannot give the bytes back: when the file did not hold the key, writing `false` adds a line. So the journal line of an "on" holds `undo`: the one byte range where old and new text differ, with the old text (at most 4000 bytes). Off looks for the newest journal line of this case
and feature whose `new_hash` is the file's hash now, puts the old text back and accepts it only if its hash is the line's `old_hash`. Without a usable `undo` it takes the kept revision `old_hash`. While the feature is still on in that text, the search goes on from there. If no such line is found, the
off form is written: the off value at the key; the table removed; the feature's entries removed (only those of its variant).

**Where the bytes cannot come back:** the file was edited between on and off (the edit is kept and the off form written); the journal line is gone; or the difference is over 4000 bytes and the old text is no kept revision. The last happens for a `.json` case that is not in the
writer's own layout, because `edit_case`'s rule writes JSON files anew. The reply says which way was taken: `restored` true or false.

**D8. The reply.** `case`, `feature`, `enabled`, `written`, `restored`, `form`, `old_hash`, `new_hash`; `state` {`on`, `switch` {`path`, `value`, `off`}, `regions` [{`path`, `region`}], `settings` (the resolved spec entries of its tables)}; `diagnostics`: of the check of the new text, the VC240 and VC250 of this feature
or with it in `with`, and the region diagnostics of its attachments; `counts` of the whole check. The check is stored with the revision, as `validate_case` does.

**D9.** `docs/mcp-tools.md` (row and counts), one Studio inventory row, the golden entry, and the coverage page if it is generated from the inventory.

D1 (optional `base_hash`), D3 (names of entries) and D5 (patches refused) are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Checks

L: `crates/rcfd-api/tests/feature_toggle_f1115.rs`. T: `crates/rcfd-mcp/tests/set_feature_f1115.rs`, through the `rcfd-mcp` server on fresh projects. Source of the limits: the acceptance, or the rule named; all are exact.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | a, c | every feature of the registry, with arguments made from the registry and the schema only: on, then off by `undo` | on after the first, equal bytes after the second, 70 of 70 | the acceptance | 70 | exact | code verification |
| L2 | a, c | the same without `undo`: the off form | off, the off value where the switch has one, and every other line kept, 70 of 70 | the acceptance | 70 | exact | code verification |
| L3 | a | the sources of the tool: a registry feature name as a string | 0 of 70 names | the lead's message | 0 | exact | code verification |
| T1 | c | at least 12 toggles through the tool, over all switch forms, flow and solid, TOML and JSON, on files without the key, with the key at off and with comments: on, off | equal bytes, all | the acceptance | all | exact | code verification |
| T2 | c | chains: A on, B on, B off, A off; on for one region, on for a second, off; on, an `edit_case`, off | bytes back; bytes back; feature off, the edit kept and `restored` false | the acceptance; D7 | met | exact | code verification |
| T3 | a | each accepted write of T1: journal lines gained, revision of `new_hash` with the file's bytes, revisions gained | 1; present; at most 1 | the acceptance | 1; yes; 1 | exact | code verification |
| T4 | b | the reply's `diagnostics` against `validate_case`'s on the written file, filtered by D8; one VC240 and one VC250 among the cases | equal, all; at least 1 each | the acceptance | equal | exact | code verification |
| T5 | d | at least 6 wrong regions (wrong kind and missing; cell zone, patch, set; flow and solid) | 1003, all valid names of the kind, the nearest three, and every file of the project as before, all | the acceptance | all | exact | code verification |
| T6 | a, c | refusals: unknown feature (nearest three names), a feature of the other case kind, a model without its value, a path of another feature, a region in `params`, a value out of range, a stale `base_hash` (1200) | each refused, every file as before | the acceptance; `edit_case`'s rule | all | exact | code verification |
| T7 | a | `dry_run`, and on again with the same arguments | nothing written | D6 | met | exact | code verification |
| E1 | e | three flow cases and one solid case, toggled, against the same case written by hand: the resolved settings; the result of the run | equal; equal bits, 4 of 4 | the acceptance | equal | exact | code verification |
| N1 | e | negative control of E1: the hand case with one parameter changed | bits differ | E1 | differ | exact | code verification (negative control) |
| N2 | c | negative control of T1: the bytes after on | differ from before, all | T1 | differ | exact | code verification (negative control) |
| F1 | f | the golden against the base: entries added, removed or changed; `golden_every_tool_f1001`, `project_list_f270`, `tool_list_f275`, `doc_counts_f1021`, unedited | 1; 0; 0; pass | the acceptance | met | exact | unchanged default output |
| G1 | g | unedited: `baseline_hashes`, `case_hashes_w48u`, the mesh hash tests, `default_f1`, `case_revisions_f1034`, `define_region_f1027`, `list_features_f1114`, `validate_case_f1032` and `validate_case_feature_rules_f1116`, `feed_f273`, `project_w48f`, `feature_registry_f1108` to `f1113`; lib tests of `rcfd-api`, `rcfd-workspace`, `rcfd-mcp` | pass | the acceptance; rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | fmt, clippy `-D warnings` of the three crates, `docs_site`, the Studio's inventory test, every `*.mutation.patch` applies, the proposal check, `process_report.py --check` | as stated | rule 7 | met | exact | code verification |

**Mutations:** M1, `undo` is not recorded (T1; committed as `set_feature_f1115.mutation.patch`); M2, the region check is skipped (T5); M3, `zone` is not set beside the region (E1); M4, the off form ignores the variant (L2); M5, no revision is kept (T3); M6, the check after the edit is skipped (T6); M7, `old_hash` is not compared
when the bytes are put back (T2, after a journal line with a changed `undo`).

M7 needs a seed: T2 also runs a chain whose `undo` text was altered in the journal; the limit there is `restored` false and the feature off.

## Decision rule

**Done** if every row holds on one commit and the seven mutations are caught. **Partial** otherwise.

## Not covered

Switching off for some regions only (`regions` with `enabled: false` is refused). Keys the raw solid file holds outside its schemas, which the registry does not list. Settings written inline or over several lines, which `edit_case` refuses too. Rewriting JSON in place.

## Amendment 1, 2026-12-22 (before any build and any run): the word `regions` in L3

One feature of the registry is named `regions` (the per-zone materials), and `regions` is also an argument of the tool, named by the acceptance. The sources of the tool hold that word as a string for the argument, so L3's limit "0 of 70 names" cannot hold as
written, for a reason that has nothing to do with what L3 is for. Corrected check **L3b**: the names of the features other than the tool's own argument names (`case`, `feature`, `enabled`, `regions`, `params`, `base_hash`, `dry_run`, `reason`), of which one, `regions`, is a feature: 0 of
69 occur as a string in `feature_toggle.rs`, `set_feature.rs` and the tool's entry in `project.rs`. For the word `regions` the limit is 0 uses that compare a feature's name with it (`name == "regions"` or `feature("regions")`). L3 is not run. Nothing else changes.

## Amendment 2, 2026-12-22 (before any build and any run): the golden's answer, and the refusals of `edit_case`

From the lead's message of 2026-12-22 on 6179967a0.

**The golden.** The acceptance says that the tools-list golden "waits for the maintainer's word at the merge". That goes before the lead's standing permission for additive entries, on which the brief and D9 of this ADR relied. The entry on this branch was written by hand from the source. F1
gains a part: the golden's entry equals the entry of the live `tools/list`, byte for byte. When a run has confirmed that, the lead asks the maintainer for this one entry. The decision rule becomes: **done** if every row holds on one commit, the seven mutations are caught **and the maintainer
has said yes to the entry**; until that answer the item is not done, whatever the checks give.

**`edit_case`.** The code of this item moved `edit_case`'s file opening and its hash comparison into two functions that `set_feature` shares. That the refusals did not change is to be shown, by two more checks (limits: the lead's message; rule 3):

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | g | `edit_case` of the base's `rcfd-mcp` and of this branch's, the same calls on the same project folder, one per kind of refusal: a `reason` that is no string or too long; a path outside the project; `runs/`, `.rcfd/` and the manifest, also in another letter case; another extension and none; an empty `set`; a missing file; a stale `base_hash`; a file that is not UTF-8; a file that does not parse and one that is not a valid case; an unknown key, a value of the wrong type and one out of range; a semantic error; a mesh file outside the project and a mesh that does not build; a value the file's lines cannot take; a held edit lock; and calls with two faults, for the order of the checks | the whole reply equal byte for byte, all; each a refusal with the code named in the test; no file changed | the lead's message | equal | exact | unchanged default output |
| R2 | g | unedited: `edit_case_refused_f978`, `replace_hold_f978`, `edit_hook_f275`, `project_w48f` of `rcfd-mcp`; `journal_f273`, `mesh_f272`, `save_f270` of `rcfd-workspace` | pass | the lead's message | pass | exact | unchanged default output |

R1 is an ignored test that reads the base's program folder from `F1115_BASE_BIN`; it is run once. Not reachable by a call made on purpose, and so not compared: a file changed between the comparison and the replacement (1200 from `replace_if_hash_with`, code this item does not touch) and other read errors of the
operating system. The base is built from be2bcb4f1 in a source tree and target folder of its own.

## Amendment 3, 2026-12-22 (after the first run of L and T, before the corrected runs): set-up defects

The first run, on 33774eb82, gave: T6 (7 of 7) and T7 met; L1, L2, L3b, T2, T4, T5, T1 with T3 and N2, and E1 with N1 missed. The causes, found from the messages and from hand-written cases given to `validate_case` alone (scratch, no call of `set_feature`), are in the tests and in this ADR's counts, not in the tool. No line of
the tool changes. The tests as run stay as ignored records; the corrected ones have a `b` in their name (L3: `l3c`).

| Row | What the first run gave | Cause | Corrected |
|---|---|---|---|
| L1, L2, L3b | 74 of 74, 74 of 74, 0 of 73 | "What was read" counts 70 features (42 flow). The registry of the base holds 74 (46 flow, 28 solid) | the limit is every feature of the registry: 74 of 74, and 0 of 73 names |
| T1, T3, N2, E1, N1 | stopped: the call was refused (VC101) | `porous` with a permeability needs `model = "darcy_forchheimer"`; the default model wants a particle diameter | the parameter `model` is given |
| T1 | not reached | `cyclic_modal` without `cyclic` and a mixing plane without bands on walls are no valid cases, so the rule refuses them | the solid table is `buckling`; the mixing plane has `bands = 1` and an open upstream patch in the file |
| T2, altered `undo` | `restored` true, and the bytes of before | the old text was the text an earlier step of the test had restored, so it was a kept revision, and D7's second way gave it back, as designed | the file has a comment no revision holds |
| T4 | stopped: refused | as T1; and see below | see below |
| T5 | 6 of 9 | the solid mesh has the set `all` in every kind, and the test's lists of valid names left it out; the three refusals were right | the lists hold `all` |

**T4 and what a refusal carries.** The registry's conditions repeat checks the case itself makes. A write that breaks one is, in every case tried, refused by `edit_case`'s rule, and the VC240 or VC250 comes in the refusal's `data.diagnostics` beside the error (D6 has the refusal carry them). In an accepted write a VC240 can still
stand where only the simulation set-up checks it (`mr_revolution`); no VC250 of that kind was found. So **T4b**: (i) accepted calls: the reply's diagnostics equal `validate_case`'s, filtered by D8, on the written file, at least one VC240; (ii) refused calls: the VC240 and VC250 of `data.diagnostics` equal `validate_case`'s of the same
feature on the same case written by hand, at least one of each; nothing written. For the user: a feature that needs another one is switched on after it, or with it through `edit_case`.

## Amendment 4, 2026-12-22 (after the first run of the corrected tests, before the next): T1 and T4 once more

Of the corrected rows L1b, L2b, L3c, T2b, T3b, T5b, E1b, N1, N2, T6 and T7 are met and stand. Two are missed. No line of the tool changes.

- **T1b, 14 of 15.** The toggle "solid collection" adds the load `q` to a case that already has the load `p`: the feature `loads` was on before the "on". Off then switches the whole feature off, as D7 says ("while the feature is still on in that text, the search goes on; if no such line is found, the off form is written"), so
  both loads are gone and `restored` is false. The acceptance speaks of a case toggled on and then off; this case was not toggled on. **T1c** takes a feature that is off in the file, `supports` with `component` and `stiffness`; limit as before. What off should do for a feature that was on before the tool's first "on" is an open
  question of the addendum.
- **T4b, accepted 4 of 5, refused 2 of 3.** `validate_case` gives its diagnostics again on each page, for `offset` pages the resolved settings; the test's helper added the pages up and counted each diagnostic once per page. **T4c** takes the first page's list, as `validate_case_feature_rules_f1116.rs` does. The rest is as in T4b.

## Amendment 5, 2026-12-22 (after the first run of G1): the tool's place in the list

`define_region_f1027::c9` (G1, unedited) failed on the branch: it holds `define_region` between `inspect_mesh` and `runner_config`, and D1 had put `set_feature` right after it. The place in D1 was the fault, not the test. `validate_case_f1032::v1` holds `validate_case` between `case_facts` and `refine_case_mesh` in the same way. **`set_feature` is
listed right after `refine_case_mesh`, before `list_sites`**, where no test of the repository holds two tools together with a new one still in the list. The golden's entry moves to the same place among the added tools; its text does not change, and the limits of F1 stay. G1 gains every other test that reads the tool list of `rcfd-mcp` with a
project: `build_mesh_f1088`, `list_features_f1026`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `validate_case_corrected_f1032`, `project_runs_w48f`, `solid_tools_f405`. Since the program changes, every row is run again on the commit that holds this change, for the decision rule's "on one commit".

## Addendum 1: results (2026-12-22)

Release profile, 2 build jobs, 2 test threads. The whole set ran on 8d74a83ee. The commit after it, 32814f501, gives a tuple type in `set_feature_f1115.rs` a name (clippy) and changes no program; L, T, E, N, R1, fmt and clippy were run again on it. The numbers are the same on both.

| Row | Measured | Limit | Met |
|---|---|---|---|
| L1b | 74 of 74 features on, and the bytes back by `undo` | 74 of 74 | yes |
| L2b | 74 of 74 off without `undo`, the other lines kept | 74 of 74 | yes |
| L3c | 0 of 73 feature names in the tool's sources | 0 | yes |
| T1c, N2 | 15 of 15 toggles byte-equal after off; 15 of 15 differ after on | all, at least 12 | yes |
| T2b | four chains of four | all | yes |
| T3c | 30 of 30 writes with one journal line, the revision of `new_hash`, at most one more revision | all | yes |
| T4c | accepted 5 of 5 (one VC240); refused 3 of 3 (one VC240, four VC250) | all; amendment 3 | yes |
| T5b | 9 of 9 wrong regions refused with 1003, the valid names, the nearest three, nothing written | all, at least 6 | yes |
| T6, T7 | 7 of 7 refused, files as before; both without a write | all | yes |
| E1b, N1 | settings 4 of 4, result bits 4 of 4; another value differs 4 of 4 | 4 of 4 | yes |
| F1 | 81 to 82 entries: 1 added, 0 removed, 0 changed; without the added entry the golden is the base's byte for byte; the added entry (2597 bytes) equals the live one byte for byte; the four list tests pass | 1; 0; 0; pass | yes |
| R1 | 31 of 31 replies equal the base's (be2bcb4f1) byte for byte, each with the code named, no file changed | all | yes |
| G1, R2 | pass, unedited, among them `baseline_hashes` 3, `case_hashes_w48u` 1, `mesh_transform_w48u` 13, `default_f1` 2; lib tests: `rcfd-api` 169, `rcfd-workspace` 34, `rcfd-mcp` 18 | pass | yes, but see "Not run" |
| Q1 | `fmt_check` and clippy without a finding; `docs_site` 2 of 2; all 437 tracked patches apply; `npm test` 922 passed, 89 skipped, 0 failed, with the inventory test against the engine; the proposal file is accepted; `process_report --check` names only the generated `docs/adr/index.md` and `docs/reference-data.md` as not current | as stated | yes |

**Mutations, seven of seven caught, each by the check named:** M1 (T1: 4 of 15), M2 (T5: 0 of 9), M3 (E1: 2 of 4), M4 (L2: 66 of 74), M5 (T3: 0 of 30), M6 (T6: 5 of 7), M7 (T2, the altered `undo`). M1 is the committed patch.

**Deviations.** Amendments 3 and 4 corrected set-up defects of the tests (among them the count of 70 features; the registry holds 74), after runs whose tests stay as ignored records. Amendment 5 moved the tool in the list, because my first place for it broke an existing test.

**Not run.** `edit_case_refused_f978` has 5 tests, all ignored in the repository (they load every processor and are run once on purpose); I did not run them, so that part of R2 shows nothing. R1 covers the refusals of `edit_case` instead, except the two kinds amendment 2 names as not reachable. `w48v_case_hashes` is ignored in the repository too and was not run.

**What the user should know.** (i) The bytes cannot come back when the file was edited in between, the journal line is gone, or the replaced text is over 4000 bytes and no kept revision holds the old file (mainly JSON not in the writer's layout). The reply then says `restored: false`. (ii) A feature that needs another one is switched on after it: a
write that breaks a condition the case itself checks is refused, with the VC240 or VC250 in `data.diagnostics`.

Size (actual): done, after the maintainer's yes to the golden entry; 0; 0; 2; not measured

**Decision by the rule of amendment 2:** every row holds and the seven mutations are caught, but the maintainer has not answered on the golden entry. **The item is not done yet.** It is done with the yes to question 1; the entries below are written for that case and are not to be applied before it.

## Open questions for the maintainer

1. **The tools-list golden.** `tools_list_project_f270.json` gains one entry, `set_feature`, after `refine_case_mesh`; nothing else in it changes. (a) Yes to this entry (recommended: it equals what the server prints). (b) No: the tool is not merged. The text of the entry is in the golden on this branch and in the report to the lead.
2. **Off for a feature that was on before the tool's first "on".** Example: a case has the load `p`, the tool adds the load `q`, then `loads` is switched off. (a) Off switches the whole feature off, `p` too, and the reply says `restored: false` (as built; recommended: "off" then always means off). (b) Off takes back only the tool's own
   edit, so that `p` stays and the feature remains on. Not needed for the acceptance, which speaks of a case toggled on and then off.

## For the lead: roadmap entries

Status proposed, only after the yes to question 1: done. The same entry is in `docs/roadmap/proposals/1360-F-1115.json`. No follow-up items.

> ADR 1360, 2026-12-22, done: the project tool set_feature {case, feature, enabled, regions, params} switches any feature of the registry on or off in a flow or solid case and attaches it to named regions, with one journal line and one revision. Nothing in its code names a feature: all 74 of the registry go on and off, and 15 of 15 toggles through the tool give the file's bytes back. Nine of nine wrong regions are refused with the valid names and the nearest three, nothing written; four toggled cases run with the bits of the cases written by hand; 31 of 31 refusals of edit_case equal the base's byte for byte. Where the bytes cannot come back (an edit in between, the journal line gone, an old text over 4000 bytes that no revision holds) the off value is written and the reply says restored: false. Seven of seven mutations caught.

## Addendum 2, 2026-12-22: question 2 is decided by the lead

Option (a): off removes the feature whole, as built, also the text from before the tool's first "on". This is a decision of the lead under the maintainer's standing instruction of 2026-11-11 (take the recommendation), not an answer of the maintainer in person. `docs/mcp-tools.md` says it in the row of `set_feature`, with the place where the older
text stays: the revision kept by the "on" that wrote the file, which holds the whole file. Text of the feature that was changed by hand after that "on" is in a revision only if a later tool write or a run start kept one. No code changes. Question 1, the entry of the golden, is still open.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 24, and in this branch since the merge of `f1115-set-feature`, whose golden is the approved one: the entry of `set_feature` in `tools_list_project_f270.json`. The golden equals the live list. Status: **done**.
