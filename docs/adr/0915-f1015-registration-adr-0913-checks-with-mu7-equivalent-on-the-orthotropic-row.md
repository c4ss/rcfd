# ADR 0915: F-1015 registration: ADR 0913's checks run again with MU7 declared equivalent on the orthotropic row

Status: **REGISTERED 2026-11-30, written before any code of F-1015 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0913's measured numbers of its registered run, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1015-orthotropic-equivalent.md` ([the brief](briefs/f1015-orthotropic-equivalent.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1015-orthotropic-equivalent`,
at the brief's commit 47f21af0 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1015-orthotropic-equivalent-scratch`. This is a further registration of roadmap item F-1015
under rule 13 (it adds no acceptance clause of its own); its parent is
[ADR 0913](0913-f1015-registration-visco-clone-refusals-beyond-j2.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-1015 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The damped modes at a reference frequency refuse, each by its key, a model with a viscoelastic material beside a Beam2 block, beside an orthotropic material on another set and beside a tabulated material on another set, as the clone check of ADR 0495 does on main; each row fails under ADR 0898's MU7; no library change; every default unchanged.

ADR 0913's clauses are kept as it numbered them: **c0** every limit registered; **c1** a viscoelastic material beside a
Beam2 block refused by its key; **c2** beside an orthotropic material on another set, refused by its key; **c3** beside a
tabulated material on another set, refused by its key; **c4** each of the rows c1 to c3 fails under ADR 0898's MU7; **c5**
no library change; **c6** every default unchanged.

The lead's decision (the brief, 2026-11-29): ADR 0913's question 1 was answered (a) in the form the re-run rule allows;
this registration runs ADR 0913's checks again on main, with MU7 declared equivalent on the orthotropic row before any
run, with the reason and the lines on main that show it, outside the decision rule; ADR 0913's rows, controls and other
mutations as it registered them and no amendment, as ADRs [0855](0855-f683-registration-adr-0611-checks-run-unamended.md),
[0856](0856-f633-registration-adr-0567-checks-run-unamended.md) and
[0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). The scope ADR 0913 names as not covered (the
shell and support refusals of its question 2, the numbers of the damped modes) is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0913 in full (the acceptance and its clauses, the
keys, the models, the check table, the controls NC1 to NC4, the mutations MU7, MB, MO, MT, the decision rule, Addendum 1
with the diagnosis of MK for RO, its questions and the lead's answer); the test file on main
`crates/rcfd-fem/tests/sa_damped_visco_clone_refusals.rs` in full (238 lines) and its committed patch
`sa_damped_visco_clone_refusals.mutation.patch` (14 lines, MU7); on 47f21af0, `crates/rcfd-fem/src/damped.rs` lines 575 to
592 and 675 to 695, `crates/rcfd-fem/src/assemble.rs` lines 180 to 195, `crates/rcfd-fem/src/model.rs` lines 1354 to 1372,
1405 to 1448 and 1505 to 1536, `crates/rcfd-fem/src/mat_ortho.rs` lines 188 to 200; ADR 0874 lines 1 to 120, for the form;
ADR 0913's scratch scripts `mutate.py` and `run1.sh` and its MU7 log (in
`w49i-work/f1015-visco-clone-refusals-scratch`), for the exact texts of MB, MO and MT; the roadmap entry of F-1015 (by a
script).

No arithmetic was done: every row is an exact comparison, every margin 1.

## Design

No design of its own and no new code. The design is ADR 0913's; the library and the test file are those on main, none
changed. No new test is written: every clause has a test on main (the table below gives the assertion of each). The
mutation patch of rule 16 is on main already (MU7, `sa_damped_visco_clone_refusals.mutation.patch`, its first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_damped_visco_clone_refusals
f1015_clone_refusals`, a test that exists and runs); none is added.

### MU7 declared equivalent on the orthotropic row (before any run)

MU7 replaces the clone check's `} else {` at `damped.rs` line 585 by `} else if visco.is_none() {`, so that for a model
with a viscoelastic material the storage clone is not checked by `check_supported` (lines 583 to 587). On main, after
that check, the orthotropic model M-O of ADR 0913 meets these lines in this order:

- `damped.rs` line 685, `modal_analysis(model, &options.modal)`: takes the per-point materials (ADR 0913 Addendum 1; the
  run of MU7 there passed it).
- `damped.rs` line 687, `let k = stiffness_with(model, threads)?;`, on the same storage clone `model`.
- `assemble.rs` line 188 to 189: `stiffness_with` begins with `model.check_elements_supported_with_structures()?`.
- `model.rs` line 1368 to 1369: that is `self.check_elements(true, true, false, false)?`, the argument
  `point_materials` false, as in the clone check's `check_elements_supported` (line 1354 to 1355,
  `check_elements(false, false, false, false)`).
- `model.rs` lines 1518 to 1525: with `point_materials` false, a material for which `mat_ortho::is_point_material` is true
  (`mat_ortho.rs` line 194 to 196: `Orthotropic` or `Tabulated`) is refused with item `material`, variant `m.name()`,
  location `material {i}, element set '{set}'` and package `crate::mat_ortho::FOLLOW_UP`: the key of RO, field for field,
  with `i` and `set` those of the same material loop over the same clone.

So under MU7 M-O is refused by the same routine (`check_elements`, line 1518) with the same key, one call later; no
observable result of `damped_modes` on M-O differs, and no row of any test can tell MU7 from main on this model. MU7 is
therefore declared **equivalent for the orthotropic row** (the reason ADR 0913 found after its run, declared here before
this run). The tabulated model M-T, whose material is also a per-point material, would reach the same refusal at line
1518, but ADR 0913's run of MU7 showed it refused earlier by another key (`temperature`, on the path between lines 587 and
687), so it is not declared equivalent and RT must fail under MU7 as registered. The Beam2 model M-B passes
`check_elements(true, ...)` (beams taken) and reaches the solve, so RB must fail too.

The declaration is outside the decision rule: under MU7 the run records RO's outcome against the declaration (row MK-O,
expected `met`, refused with RO's key); clause c4 is then met for the orthotropic row by the declaration, and the rows
that decide c4 are RB and RT. If RO prints `MISSED` under MU7 instead, the declaration is recorded as wrong, and the row
has caught MU7 (c4 is then met for it by the row itself); either way the decision does not turn on MK-O.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit of this registration (no other commit precedes them), by one script:

1. T-1: `cargo test -p rcfd-fem --release --test sa_damped_visco_clone_refusals -- --nocapture`.
2. T-2: `cargo test -p rcfd-fem --release --test sa_damped_visco` (the existing test of ADR 0495).
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0913's, unchanged. Estimates are ADR 0913's measured outcomes in its registered run. The line is that
of the assertion or call in `sa_damped_visco_clone_refusals.rs` on main; every row is printed with `met` or `MISSED`
(`Checks::holds`, line 20) before the test's one assertion (`Checks::finish`, line 27).

| Id | Clause | Check (test `f1015_clone_refusals`, line 202, unless named) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| RB | c1 | `damped_modes(&with_beam(), &opt)` (line 207) against `KEY_B` (line 180) by `refused_by` (line 40, each field equal, line 50), row at line 209 | `Err(NotYetSupported)` with item `element kind`, variant `Beam2`, location `block 1`, package `beam::FOLLOW_UP` | the acceptance; ADR 0913 RB; ADR 0495 D1 | met (ADR 0913) | 1 | code verification |
| RO | c2 | `damped_modes(&two_sets(visco(), orthotropic()), &opt)` (line 212) against `KEY_O` (line 187), row at line 214 | item `material`, variant `Orthotropic`, location `material 1, element set 'right'`, package `mat_ortho::FOLLOW_UP` | as RB; ADR 0913 RO | met | 1 | code verification |
| RT | c3 | `damped_modes(&two_sets(visco(), tabulated()), &opt)` (line 217) against `KEY_T` (line 194), row at line 219 | as RO with variant `Tabulated` | as RB; ADR 0913 RT | met | 1 | code verification |
| MK | c4 | RB and RT on the MU7 mutant (the committed patch, its own command) | each prints `MISSED`, or the test stops inside that row's call | the acceptance ("each row fails under ADR 0898's MU7"); ADR 0913 MK | both fail (ADR 0913: RB accepted with 3 roots, RT refused by key `temperature`) | 1 | code verification |
| MK-O | c4 (declared) | RO on the MU7 mutant | MU7 declared equivalent (above); expected `met`, RO's key; recorded, outside the decision rule | the lead's decision (the brief); `damped.rs` 687, `assemble.rs` 189, `model.rs` 1369 and 1518 | met (ADR 0913) | 1 | code verification |
| S1 | c5 | `git diff 47f21af0 --stat -- crates` at the end | empty (no crate file changed by this work) | the acceptance ("no library change"); rule 3 | empty | 1 | unchanged default output |
| G1 | c6 | `baseline_hashes` passes; the file unchanged | passes | the acceptance ("every default unchanged"); rule 3; tolerance table, "Bit-identity of default output" | 3 passed, 1 ignored (ADR 0913) | 1 | unchanged default output |
| L | c6 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7; ADR 0913 L | 17 passed, 1 ignored | 1 | unchanged default output |
| T-2 | c6 | `sa_damped_visco`, every test that is not ignored | passes | ADR 0913 T-2; ADR 0898 T-1 | 1 passed | 1 | unchanged default output |

Clause c0 is this table. No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (in the same script), then `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` on the proposal file only, and `python scripts/process_report.py --check`. Each is made
once; an output already shown is not made again.

## Negative controls and planned mutations

The controls of ADR 0913, unchanged, in `f1015_clone_refusals`:

| Id | Check | Expected | Estimate (ADR 0913) |
|---|---|---|---|
| NC1 | `damped_modes(&two_sets(visco(), base()), &opt)` (line 222) | `Ok`, at least one root, every root finite | accepted, 2 roots, finite |
| NC2 | `damped_modes(&solid_alone(), &opt)` (line 224) | `Ok`, at least one root, every root finite | accepted, 2 roots, finite |
| NC3 | RB's result against RB's key with package `mat_ortho::FOLLOW_UP` (line 232) | the comparison is false | false |
| NC4 | RO's result against `KEY_T` (line 234) | the comparison is false | false |

A control that does not come out as expected is a miss of that row.

The mutations of ADR 0913, unchanged, each an exact text replacement of a single occurrence in a library file of
47f21af0 (each site checked there by reading: `damped.rs` 585, `model.rs` 1444, the only occurrence of `package:
crate::beam::FOLLOW_UP,` in the file, `mat_ortho.rs` 195):

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| MU7 (committed, rule 16) | `damped.rs` line 585: `} else {` becomes `} else if visco.is_none() {` (the committed patch) | RB and RT (row MK); RO declared equivalent (row MK-O) |
| MB | `model.rs` line 1444: `package: crate::beam::FOLLOW_UP,` becomes `package: crate::shell::FOLLOW_UP,` | RB |
| MO | `mat_ortho.rs` line 195, the body of `is_point_material`: the pattern `Material::Orthotropic { .. }` and the pattern bar after it are removed, so that it reads `matches!(m, Material::Tabulated { .. })` | RO |
| MT | the same line: the pattern bar and the pattern `Material::Tabulated { .. }` after it are removed, so that it reads `matches!(m, Material::Orthotropic { .. })` | RT |

The mutations are applied by a script, one at a time, to a single `git archive` copy of the registration commit in the
scratch folder, with a git repository made there, the source restored before the next and the change checked with `git
diff --stat` in the copy before each run (one changed file) and after each restore (empty), all built in the copy's
`target/mutation`. Every mutated line is reached by T-1: line 585 by every `damped_modes` call of a model with a
viscoelastic material, line 1444 by RB's model (a Beam2 block on a path that does not take beams), line 195 by RO's and
RT's models in the clone check. The unmutated copy is run first. For each mutation, once: `cargo test -p rcfd-fem
--release --target-dir target/mutation --test sa_damped_visco_clone_refusals -- --nocapture`; MU7 by `git apply` of the
committed patch with its first line's command. A mutation is caught by a row if that row prints `MISSED`, or if the test
stops inside that row's call before the row prints. A mutant that does not compile is not a run and is reported. Every
committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 2; 0; 60000

(Expected done: ADR 0913's run met every row and caught MB, MO, MT, and RB and RT under MU7; with RO declared equivalent
before the run, nothing else is open. Two heavy runs: the fresh release build of `rcfd-fem` and `rcfd-api` in a new target
folder, and the build of the mutation copy. No question for the maintainer expected. Bytes to read: the reading list 38669
and the code read above.)

## Decision rule

- **done** for F-1015 (the brief's rule): every clause c1 to c6 holds in its single registered run with no amendment of
  this registration (RB, RO, RT, MK, S1, G1, L, T-2 met; c4 for the orthotropic row by the declaration above); NC1 to NC4
  as expected; the defaults bit-identical (G1); and each mutation caught by a registered check (MU7 by RB and RT, MB by RB,
  MO by RO, MT by RT).
- **partial**: otherwise: a row missed (recorded as a miss with its value and cause, held by rule 2 with its limit intact),
  a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run.

MK-O does not enter the rule (the lead's decision).

## Open questions for the maintainer

None at registration. Scope questions that come up are added in the addendum with options and a recommendation.

## What is not covered

- The shell and support refusals of ADR 0913's question 2 (answered (a), left out).
- Any check of the damped modes' numbers (ADR 0495's and ADR 0898's).
- The whole crate's integration tests (rule 7; the lead's push script and the full run do them).

## Addendum 1: results (2026-11-30)

Commits: the registration a088daa2 (alone); this addendum with the proposal file. No library or test file changed, and
nothing was amended. The registered runs T-1, T-2, L and G1, with fmt and clippy, were made once each at a088daa2 by one
script (log `f1015-orthotropic-equivalent-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| RB | refused, key (`element kind`, `Beam2`, `block 1`, ADR 0417's package) | `element kind Beam2 (block 1) is not supported yet: it is added by a follow-up of ADR 0417` | yes |
| RO | refused, key (`material`, `Orthotropic`, `material 1, element set 'right'`, ADR 0452's package) | `material Orthotropic (material 1, element set 'right') ... a follow-up of ADR 0452` | yes |
| RT | as RO with `Tabulated` | `material Tabulated (material 1, element set 'right') ... a follow-up of ADR 0452` | yes |
| MK | RB and RT each fail under MU7 | RB `accepted, 3 roots` (MISSED); RT refused by another key (`key 'temperature': material 1, element set 'right': a Tabulated material needs the model's temperature field`, MISSED); exit 101 | yes |
| MK-O | declared equivalent, expected `met` with RO's key (outside the rule) | `refused: material Orthotropic (material 1, element set 'right') ... ADR 0452 met`: as declared | as declared |
| S1 | `git diff 47f21af0 --stat -- crates` empty | empty | yes |
| G1 | passes | 3 passed, 1 ignored (its own); the file unchanged | yes |
| L | passes | `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| T-2 | passes | `sa_damped_visco` 1 passed | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| NC1 | accepted, roots finite | accepted, 2 roots, finite | yes |
| NC2 | accepted, roots finite | accepted, 2 roots, finite | yes |
| NC3 | comparison false | false | yes |
| NC4 | comparison false | false | yes |

T-1: 1 passed. `python scripts/fmt_check.py rcfd-fem`: 389 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings`: exit 0. All 129 committed `*.mutation.patch` files apply to the branch head
(`git apply --check`).

**Mutations** (one `git archive` copy of a088daa2 with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed one changed line of the named file before each run and an
empty diff after each restore; every mutant compiled; the unmutated copy passed first; each run once; logs `mut_*.log`;
the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU7 (committed; the patch's own command, exit 101) | RB and RT; RO declared equivalent | RB (`accepted, 3 roots`) and RT (key `temperature`); RO met with its key, as declared | yes |
| MB Beam2 refusal under the shell package | RB | RB (`... a follow-up of ADR 0432`) | yes |
| MO Orthotropic dropped from `is_point_material` | RO | RO (`accepted, 2 roots`) | yes |
| MT Tabulated dropped from `is_point_material` | RT | RT (refused by another key: `element 2: material Tabulated (the element-constant elasticity matrix) ...`) | yes |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed. The mutation copy was built
while the registered script ran in the worktree's own target (two builds at once on the shared machine); neither run
was disturbed.

What was not run: nothing registered was left out. `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
written; their results are in the report to the lead.

Size (actual): done; 0; 2; 0; 75000

**Decision by the registered rule: done.** Every clause c1 to c6 holds in its single registered run with no amendment
(RB, RO, RT, MK, S1, G1, L, T-2 met; c4 for the orthotropic row by the declaration made before the run, which the run of
MU7 bore out); NC1 to NC4 as expected; the defaults bit-identical; MU7 caught by RB and RT, MB by RB, MO by RO, MT by RT.

### Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0915, 2026-11-30, done: ADR 0913's rows run again on main with no amendment, MU7 declared equivalent on the orthotropic row before the run (stiffness_with repeats its refusal with the same key, damped.rs line 687 to model.rs line 1518); RB, RO, RT and the controls met, MU7 caught by RB (3 roots) and RT (another key), MB, MO, MT caught, the defaults unchanged.
