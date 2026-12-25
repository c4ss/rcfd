# ADR 1436: F-1357 registration: the service reports a diverged run as diverged

Status: **REGISTERED 2026-12-24, written before any code of F-1357 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1357-service-diverged.md) (`docs/adr/briefs/f1357-service-diverged.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1357-service-diverged` at 109fa90e3 (lead-batch20-1223, which holds F-1336 at 818a2579b), scratch folder `E:/projects/cfd/w49i-work/f1357-scratch`.

Size (agent): done; 0; 1; 0; 300000

## The acceptance, by clause

(a) A run started in the service whose divergence guard trips has state, flag and event that say diverged, with the message. (b) What Studio and the MCP tools show of it is looked at and named. (c) A run that ends well keeps its answer. (d) At least one mutation. From the brief: (e) `run.wait` does not return before the event of the end is there; (f) no existing test, golden or patch is edited.

## What was read, and what is wrong

`worker`, `run_step` and `run_headless` in `crates/rcfd-api/src/service.rs`, `runctl::drive`, the MCP tools `run` and `status`, the Studio's `plots/words.ts`.

1. `worker` asks a run that is done only whether it converged or is transient. The guard of a transient run sets `failure` and `done`, so the answer is `finished` and `converged` true. The same holds for every other `failure`, such as a user function that failed: `drive` calls that `failed`, the service `finished`. `run_step` has the same lines.
2. If the guard trips in the last step that `max_steps` allows, the worker goes back to `ready` and says `chunk_done`.
3. The ends set the state first and send the event after it, so a caller of `run.wait` can ask for the events before the last one is there. The other order would only turn the race round: a client that reads the state when the event comes, as the Studio does, would read `running`.

## Design

**D1, the word of the state.** The state stays one of the seven of `docs/service-protocol.md`: a diverged run is `failed`, as a steady run with a tripped guard is since ADR 0077 amendment 3 (`w35b_steady_guard.rs` line 260 pins that) and as `run.headless` leaves the session. An eighth word would leave the Studio and the panel without a pictogram or a sentence and would need an edit of that test. That the run diverged is said by a new member `diverged: true` of the status, beside `error` with the message; there is no outer `converged`. The `error` event has the message and `diverged: true`. Both are absent where nothing diverged.

**D2, which ends.** All ends of a session's run by divergence: the guards of a transient run and of a steady run, `turbulence.stop_on_runaway`, residuals that are not finite, and `run.headless` with outcome `diverged`. A `failure` that is no divergence ends as `failed` with its message, without `diverged`, as `drive` has it. Residuals that are not finite keep their state text; if a guard tripped in that step its message is taken, as `drive` does, and the event has the text of the state instead of the bare word "diverged".

**D3, when.** Right after the step, before the limit of `max_steps` is looked at.

**D4, one act.** The state is changed and the event of the change is put into the log under the lock of the state. Who waits for the state finds the event; who gets the event and asks for the state gets the new one. This is for the ends of `worker`, `run_step` and `run_headless`, `finished`, `stopped` and `chunk_done` among them.

**D5, `run.step`** ends a run that is done as D1 and D2 say. A steady run whose guard tripped is not done, and a client that steps by hand can step on as today.

**Not here**: the exit code and state of `drive` (F-1358 has that), the solver, and the texts of the Studio.

## Checks

The cases of V1 are small transient cases; "well" below means a run that converges, reaches its end time, meets its iteration limit, its step limit or a stop.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V1 | a | `run.start` of a transient case whose Courant guard trips, fixed mesh and sliding annulus: state, `error`, `diverged`, `converged`, the last event | `failed`; the guard's message, that of `drive`; `true`; absent; one `error` event with the message and `diverged: true`, no `finished` | acceptance, D1 | as stated | exact | code verification |
| V2 | a | the same with `max_steps` at the step of the trip, and by `run.step` | as V1, no `chunk_done` | D3, D5 | as stated | exact | code verification |
| V3 | a | the steady guard, residuals that are not finite or `stop_on_runaway`, and `run.headless` of V1 | `failed`, message, `diverged: true` in status and event | D2 | as stated | exact | code verification |
| V4 | a | a `failure` that is no divergence (a user function that fails), `run.start` and `run.step` | `failed`, its message, no `diverged` | D2 | as stated | exact | code verification |
| V5 | e | at the instant `run.wait` returns, the event of the end is in the log, and at the instant the event comes `run.status` gives the new state: 200 runs each of a run that finishes and one that diverges | 0 misses in 800 | brief | 0 | exact | code verification |
| V6 | c | six runs that end well: status, events and log (without times and ids), this library against that of 109fa90e3 | equal bytes | acceptance | equal | exact | unchanged default output |
| V7 | b | the MCP tools `run` and `status` on V1; the Studio's words for the reply | the tools give `failed`, `error`, `diverged`; the Studio's are named | acceptance | as stated | exact | code verification |
| V8 | c, f | unedited: every test file that calls the service's run methods, `--lib` of rcfd-api and rcfd-mcp, `docs_site` | 0 failed; a failure of the base is shown on the base | rule 3 | 0 | exact | unchanged default output |
| Q | f | rustfmt, clippy, `process_report.py --check`, `git apply --check` of all tracked mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

If an existing test pins the wrong state, it is named with file, line, old and new text, and not edited.

### Mutations

MA the worker takes a done run for finished, as before: V1. MB `diverged` is left out of the status: V1. MC the check after the step is left out: V2. MD `run_step` as before: V2. ME the event is sent after the lock is released, 1 ms later: V5. MF every failure is called diverged: V4. **MA and ME are committed beside the test.**

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. A miss becomes an ignored `*_known_miss` and the item is **partial**.


## Addendum 1 (2026-12-24): results

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| V1 | as registered | cavity, Courant guard at step 10, and sliding annulus, at step 1: `failed`, the message of `drive`, `diverged: true`, no `converged`, one `error` event | yes |
| V2 | as V1, no `chunk_done` | so, with `max_steps` at the step of the trip and by `run.step` | yes |
| V3 | as registered | the steady guard at iteration 5; `run.headless` | yes |
| V4 | `failed`, its message, no `diverged` | so, by `run.start` and `run.step`; the failure is a rotor's coupling, see below | yes |
| V5 | 0 misses in 800 | 0; the base cannot be counted, since its diverging runs end as `finished`; mutation ME, which sends the event 1 ms after the state, misses 400 of 400 at the state | yes |
| V6 | equal bytes | six runs (end time, rotor, converged, iteration limit, step limit, by step), equal | yes |
| V7 | as registered | the tools `run` and `status` give `failed`, `error` and `diverged: true`, and for the run that ends well what they gave | yes |
| V8 | 0 failed | 58 test files and the lib tests of rcfd-api 510 passed, 8 files of rcfd-cli with `docs_site` 27, 30 files and the lib tests of rcfd-mcp 190; ignored tests did not run | yes |
| Q | clean | rustfmt and clippy clean; `process_report.py --check` names `docs/adr/index.md` only; all 546 tracked mutation patches still apply | yes |

The new tests on the base: V1 to V5 fail, V6 passes.

**What the Studio shows (V7).** Its plots draw the pictogram `failed` and say "has failed" for such a session; before, they drew `converged` and said "has finished and converged". Neither the message in `error` nor `diverged` is shown; that is a follow-up. Its pages read the state again on `error` events as on `finished` ones, so nothing waits for a `finished` that no longer comes. The other MCP tools of a project read the runner's records, not the service's session, and are not touched.

**Mutations.** Six of six caught; the control passed first in the same copy. MA: V1, V2, V4, V5. MB: V1, V2, V3. MC: V2. MD: V2, V4. ME: V1 to V5. MF: V4. MA and ME are committed beside the test.

**By clause.** (a) V1 to V3. (b) V7 and the paragraph on the Studio. (c) V6, V8. (d) the mutations. (e) V5. (f) V8, Q: no existing test pins the wrong state, and none was edited.

**Deviations.**

- V4 names a user function that fails as an example. The run is that of a rotor whose implicit coupling does not converge within its cap, a `failure` too. In its first run the case text did not load, since the coupling's keys were in the wrong table; the text was corrected and no limit was changed.
- `error: <message>` is now a line of the session's log at every such end; before, only the end of ADR 1425 had it.
- `paused` is one act with its event too.

Size (actual): done; 0; 1; 0; about 300000

**Decision by the rule: done.**

**Not shown.** No run ends here by residuals that are not finite without a guard; that arm keeps its text and is held by reading only. The Studio's window was not opened; its words were read in the source. `run.step` still lets a client step on after the guard of a steady run tripped (D5).

## Open questions for the maintainer

None. The acceptance says "state, flag and event say diverged"; D1 reads it as the state `failed` with `diverged: true`, because a new word would need an edit of `w35b_steady_guard.rs` line 260.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1436, 2026-12-24, done: a run of the service that diverged is failed with the message of the guard, and its status and its error event have diverged: true; before, a transient run whose guard tripped was finished with converged true. The word of the state stays one of the seven of the protocol, since an existing test pins failed for a steady run with a tripped guard and the Studio knows no other. The same holds in the last step that max_steps allows, step by step (run.step) and for run.headless. A run that failed for another reason, such as a coupling that does not converge within its cap, was finished too and is failed now, without diverged. State and event of an end change as one act, so run.wait does not return before the event can be polled, and who gets the event reads the new state. The MCP tools run and status give the three members; the Studio shows the run as failed, but neither the message nor that it diverged. Runs that end well keep their answer byte for byte. Six of six mutations caught.

> Follow-up `studio-says-diverged` (The Studio says why a session's run failed and that it diverged; after F-1357): Every limit not stated here is registered in the ADR before the run. The run status of a session has error and, for a diverged run, diverged: true (ADR 1436); the Studio's plots say only that the session has failed. The sentence beside the pictogram says that the run diverged and gives the message of the engine; a run that ended well keeps its words. Existing tests are not changed. At least one mutation.
