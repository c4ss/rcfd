# ADR 1030: F-517 registration: a case-file key for the immersed start projection (what the acceptance presupposes, what the flow case file has today, the key and its restart registered for the next issue, and one question of scope that is not taken)

Status: **REGISTERED 2026-12-05, written before any code of F-517 and before any run of its checks.** Before this text
nothing of F-517 was written, compiled or run: the documents and code under "What was read" were read. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f517-immersed-start-projection-key.md` ([the brief](briefs/f517-immersed-start-projection-key.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f517-immersed-start-projection-key`, base a1c91a9171d724ba05756432573d501ce5f8ad49 (main plus the brief). Scratch folder
`E:/projects/cfd/w49i-work/f517-immersed-start-projection-key-scratch`; `CARGO_TARGET_DIR` is its `target`, used by no
other worktree; `CARGO_BUILD_JOBS=8`; `TMP` and `TEMP` its `tmp`. Before this text `df -h /e` gave 434 GB free on E: and
the machine had 12.4 GB of free memory.

Parent: [ADR 0425](0425-f515-registration-immersed-start-projection.md) (F-515: `PimpleSolver::project_immersed_start`,
the lift of the refusal of ADR 0374 D2 for a projected start; its questions Q2, a case-file key, and Q3, the restart of a
projected run, from which F-517 was made).

## What is asked

Acceptance of F-517 (`docs/roadmap.json`, read by a script), clause by clause:

> A case-file key asks for the immersed start projection of ADR 0425 (PimpleSolver::project_immersed_start) and is carried
> through restart so that a restarted projected run is not refused; with the key absent every case gives the bytes it gave
> before (baseline_hashes and the case hash tables unchanged); the schema golden change is approved by the maintainer.

- c1: a case-file key asks for the projection;
- c2: the key is carried through restart, and a restarted projected run is not refused;
- c3: with the key absent the bytes are unchanged (`baseline_hashes`, the case hash tables);
- c4: the schema golden change is approved by the maintainer (at the merge, by the lead).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 0425 in full (D1 to D4, the checks, Addendum 1 with its
deviation on the restart and questions Q2 and Q3); `crates/rcfd-fv/src/pimple.rs`: the field `start_projected` and its
comment, the refusal block of `step_with` (`n_corr == 1 && s.n_outer == 1 && !self.start_projected`), `reinitialise`
(clears the flag), `project_immersed_start`, `start_projected()`; `crates/rcfd-api/src/sim/restart.rs` in full from
`transient_restartable` to the end of `restart_from` (`save_restart`, `load_restart` with `restore`, `transient_state`,
`restart_from` with `reinitialise` on the initialised and transferred paths); the head of
`crates/rcfd-api/tests/case_schema_page.rs`; ADR 0218 questions Q2 to Q4; the roadmap entries of F-517, F-307, F-219,
F-309, F-515 and F-346 (by a script). Searches (shown in the conversation): `immersed`, `ImmersedForcing`, `penalty`,
`forcing` and `.immersed =` over `crates/*/src`, `docs/case-schema.md`, `crates/rcfd-api/src/schema.rs` and
`schema_ui.toml`, on the base and on `origin/main` (c49701bec).

No published source is used: the work is plumbing of a key and a flag; the projection itself is ADR 0425's.

## Findings of the reading (before any code)

1. **The flow case file has no immersed section.** No source file outside `rcfd-fv` builds or sets an `ImmersedForcing`:
   the only line of `rcfd-api` that names one is `sim/adapt.rs:468`, which reads `s.immersed.is_some()`; the only
   assignment `solver.immersed = ...` outside tests is `rcfd-fv/src/immersed_motion.rs:162`. `schema.rs`, `schema_ui.toml`
   and `docs/case-schema.md` have no key with `immersed`, `penalty` or `forcing` in it. The same holds on `origin/main`.
   The brief's "immersed solid keys of the flow case schema" and "the immersed section of the case docs" do not exist.
2. **The section is another item.** F-307 ("Immersed solids in the case tree: optional immersed_solids table", status
   todo, deps F-219 partial and F-309 done) is the item that adds it, from ADR 0218 Q2 and Q3, with its own schema golden
   edit and its own acceptance (a case runs the F-219 forcing from the CLI; the penalty warning). F-517's deps are F-515
   alone.
3. **Without that section the key of c1 can ask for nothing.** `project_immersed_start` fails without a forcing (ADR 0425
   D2, E1 (a)), so in every case the file can express today a key that asks for it is refused. c2 needs a run with a
   forcing and a restart file; none can be made from a case file today.
4. **The restart, as read.** An exact restart (`load_restart`) builds the simulation afresh from the case and calls
   `PimpleSolver::restore`, which leaves `start_projected` as it is (ADR 0425 D3); the initialised and transferred paths of
   `restart_from` call `reinitialise`, which clears it. So, once a case can carry a forcing, a key read at build time
   already carries the flag through an exact restart of the same case, and the other two paths need the projection made
   again (design D3 below). `transient_restartable` does not mention the forcing; whether it admits one is for F-307.

F-517 cannot be built as asked without the section of F-307. Where that section is built changes the scope of F-517, so it
is not taken (rule 6): it is question 1 below, and this registration stops before code.

## Design registered for the next issue (for the day the case file has the section)

- **D1. The key.** `project_start`, a boolean, default `false`, `hash_omit_default` (absent from every hash when false),
  in the table F-307 adds; if that table is a collection of named solids, the key sits beside it at run level (one forcing,
  one start). Documented in the immersed section of `docs/case-schema.md`. The schema golden gains that one key and
  nothing else (additive class of rule 3, re-recorded by the lead with the maintainer's word: c4).
- **D2. The call.** After the transient PISO/PIMPLE solver is built with its forcing and its initial fields, and before
  the first step, the simulation calls `project_immersed_start()` once when the key is true. Its error, and the key with a
  steady engine, with the fractional step or without an immersed solid, is a located diagnostic naming the key.
- **D3. Through restart.** (i) Exact restart of the same case: the fresh simulation has projected at build, `restore`
  keeps the flag, the run continues and is not refused. (ii) The transient restart file gets `"start_projected": true` in
  its meta only when the flag is set (no new byte when it is not); `load_restart` of such a file into a simulation whose
  flag is false is refused with a message that names the key, so a projected run is never resumed unprojected. (iii) The
  initialised and transferred paths, with the key true, call `project_immersed_start()` again after `reinitialise` (the
  new start field is projected at step 0) and say so in the report.

## Checks

The rows S1 to S5 are run in this work; the rows K1 to K6 need the section of F-307 and are registered so that their
limits stand before any code of the next issue.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | c3 | against fixed commits: `git diff --name-only a1c91a917 <head>` lists only this ADR and `docs/roadmap/proposals/1030-F-517.json`; `git diff a1c91a917 <head> -- crates apps` is empty | as stated | rule 3; the brief's owned files | as stated | 1 | unchanged default output |
| S2 | c3 | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unedited | 0 failed | rule 3; acceptance of F-517 | 0 failed | 1 | unchanged default output |
| S3 | none | `cargo test -p rcfd-cli --release --test docs_site` (the links of this ADR) | 0 failed | rule 7 | 0 failed | 1 | code verification |
| S4 | none | `python scripts/roadmap_proposals.py check --start 1146 --at <head> docs/roadmap/proposals/1030-F-517.json` | exit 0 | rule 9 | exit 0 | 1 | code verification |
| S5 | none | `python scripts/process_report.py --check` | no failure but a generated file that is only not current | rule 7 | the index only | 1 | code verification |
| K1 | c3 | key absent: `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, the F-515 test file, unedited | 0 failed | rule 3; acceptance of F-517 | 0 failed | 1 | unchanged default output |
| K2 | c1 | key true, DFG 2D-2 on M1 with `build_second_order_bounded` and one PISO corrector: the solver after the build against the same solver built by library calls followed by `project_immersed_start` | `u`, `p`, `phi` bit-equal; `start_projected()` true | ADR 0425 P2 | equal | exact | code verification |
| K3 | c2 | the case of K2: 3 steps, `save_restart`, a fresh simulation of the same case, `load_restart`, 3 steps; against 6 steps without restart | no stop; `u`, `p`, `phi` bit-equal at step 6 | acceptance of F-517 | equal | exact | code verification |
| K4 | c2 | negative control: the file of K3 loaded into the same case with the key absent | refused at load, the message names the key | D3 (ii) | refused | exact | code verification |
| K5 | c1 | the key with a steady engine; without an immersed solid | located diagnostic naming the key | ADR 0425 E1 (a) | refused | exact | code verification |
| K6 | c4 | the schema golden and the Studio inventory measured on a scratch copy | only the one added key; nothing removed or changed | rule 3, additive class | one row | exact | unchanged default output |

Planned mutations (rule 16), for the day the code exists: MU1 the key not read (caught by K2); MU2 the key true by default
(K1); MU3 `restore` clears the flag (K3); MU4 the meta flag not written (K4); MU5 the call made after the first step
(K2, an `Err`). The committed one: MU3, as `<new test file stem>.mutation.patch`. Negative control: K4.

None of S1 to S5 needs a mutation: they check that nothing changed. No mutation is committed in this work, because no
test of F-517 exists for a patch to fail (rule 16 cannot be met before the code; recorded as not met).

Size (agent): partial; 1; 0; 1; 60000

## Decision rule

The brief's rule, unchanged: **done** for F-517 if every clause holds in its registered run with no amendment, the
defaults are bit-identical and each mutation is caught by a registered check; **partial** otherwise. The outcome expected of
this registration is partial: no clause of the acceptance can be run while question 1 is open. Where nothing of the item
is built, the roadmap status proposed is todo (unchanged), as ADR 0780 did and the lead accepted on 2026-11-23.

## What is not covered

The immersed section of the case file itself (F-307, question 1); a default projection for immersed cases (ADR 0425 Q4:
opt-in kept); moving bodies; Studio controls.

## Open questions for the maintainer

1. **F-517 presupposes an immersed section of the flow case file, which does not exist (findings 1 to 3). Where is it
   built?** Not taken (rule 6: it changes the scope of the item). Options:
   (a) F-517 waits: F-307 (the `immersed_solids` table) is issued first, F-517 gains F-307 as a dep and is issued again
   with D1 to D3 and K1 to K6 of this registration.
   (b) F-517 is widened to build the table of F-307 as well; one larger schema golden edit, and the item takes F-307's
   acceptance (the CLI run of the F-219 forcing, the penalty warning).
   (c) Only D3 (ii) is built now: the restart meta flag and its refusal, reachable by no case file until F-307; tested by
   calls that set the forcing by hand.
   Recommendation: **(a)**. F-307 carries the larger part and has its own acceptance; F-517 is then one key, one call and
   the restart flag on top of it, and its golden row is measured against the table that exists. Issuing F-307 and F-517 to
   one agent in sequence would put both golden rows before the maintainer at one merge.

## Addendum 1: results (2026-12-05)

Registration at 9af02dea6, the roadmap proposal at 7800d9e86. No code of F-517 was written: every clause needs the
immersed section of the case file, and where it is built is question 1, which rule 6 does not let the agent take. S2 and
S3 were run once at 9af02dea6, with the scratch `CARGO_TARGET_DIR`, `TMP` and `TEMP` registered above; S4 once at
7800d9e86; S5 once on the tree of this addendum before its commit.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | only this ADR and the proposal; no change under `crates` or `apps` | given at the head of this addendum's commit, in the report | see the report |
| S2 | 0 failed | `baseline_hashes`: 3 passed, 0 failed, 1 ignored (the existing ignore of `rotating_channel_matches_pre_adr0005_hash`) | met |
| S3 | 0 failed | `docs_site`: 2 passed, 0 failed | met |
| S4 | exit 0 | exit 0; "F-517: todo -> todo; note + 648 characters" | met |
| S5 | no failure but a generated file only not current | one failure: the generated `docs/adr/index.md` is not current (left to the lead, rule 7) | met |
| K1 to K6 | as registered | not run (nothing to run them on) | not decided |

No mutation was run or committed: no test of F-517 exists for a patch to fail (rule 16 not met; it cannot be before the
code). fmt, clippy and `--lib` tests: no crate was touched, so none applies. No golden, schema golden, Studio inventory row
or hash table needs an edit by this work; no additive diff to report. No amendment. Deviations: none from the
registration.

Size (agent), actual: partial; 1; 0; 1; about 70000

### Decision by the registered rule

**partial**: no clause of the acceptance was built or run, because question 1 is open; the defaults are unchanged (S2, and
no source file changed). The roadmap status proposed is **todo** (unchanged), as registered for an item of which nothing
is built. The findings and the design D1 to D3 with checks K1 to K6 stand for the next issue.

### Open questions for the maintainer

Question 1 above, unchanged: options (a), (b), (c); recommendation (a).

## For the lead: roadmap entries

Status proposed: todo (unchanged). The same entry is `docs/roadmap/proposals/1030-F-517.json`.

> ADR 1030, 2026-12-05, todo: registered and stopped before code, because the acceptance presupposes an immersed section of the flow case file and none exists (no source outside rcfd-fv builds an ImmersedForcing; the immersed_solids table is F-307, todo), so a key could only be refused; the key project_start, the call before the first step, the restart carry (restore keeps the flag, a meta flag refused into an unprojected run, a re-projection on the initialised and transferred paths) and checks K1 to K6 are registered for the next issue; where the section is built is open question 1 (recommended: F-517 waits for F-307 and gains it as a dep).
