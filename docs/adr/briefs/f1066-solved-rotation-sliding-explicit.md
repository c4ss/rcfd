# Brief: F-1066, a solved rotation drives the sliding rotor zone (explicit coupling)

Size (lead): done; 1; 0; 1; 16039

/goal Meet the acceptance of roadmap item F-1066 as written in docs/roadmap.json, on branch f1066-solved-rotation-sliding-explicit, registering ADR 1233 first and alone, and hand back with a hosted gate result.

- Item: F-1066 (scoped by ADR 0941, key solved-rotation-on-sliding-explicit). Read its acceptance in docs/roadmap.json; it is the contract. Do not restate or loosen it.
- ADR number: 1233. Follow-up numbers are assigned by the lead at apply; write proposals with placeholders from F-1211.
- Base: this branch is stacked on F-1065's final head b6dd48f49 (motion-to-mesh interface, ADR 1232, gate 49936142443 green), itself on 58195c682 (batch 4, on origin/main as 2efb73569). Build on `rcfd_fv::motion_mesh` (`SlidingJoin`, `step_explicit`, the trial/accept step) and F-1062's solved DOFs and connectors; add a solved source beside `Prescribed`, do not fork the sliding step.
- Worktree: E:/projects/cfd/rcfd/.claude/worktrees/f1066-solved-rotation-sliding-explicit. Scratch and CARGO_TARGET_DIR: E:/projects/cfd/w49i-work/f1066-solved-rotation-sliding-explicit-scratch (CARGO_BUILD_JOBS=2; the machine is shared).
- Rules: AGENTS.md and docs/process/agent-rules.md in full before any code. Registration (ADR 1233: checks, limits with their derivation, negative controls, mutations, the gate rule and its base run 49811001639) is committed first and alone, before any run.
- Limits the acceptance leaves to the registration (decay, constant torque, table torque, the heavy-rotor factor and its limit, the sector pair: checks or a refusal naming its limit) are derived in the ADR before the run from the quasi-steady error and the mesh error; say where each number comes from.
- An amendment is recorded as such. Only an amendment that changes a check or a limit counts against done; one that corrects a set-up or a refusal's place does not, but say so and let the lead decide.
- Refusals raised at `Case::parse_toml` are tested at parse time, not at `Simulation::new`.
- Defaults stay bit-identical: cases without a solved motion keep their bits. Repeat F-1065's hash comparison (`cargo test -p rcfd-api --release --test motion_mesh_bits_f1065 -- --nocapture`) and run `baseline_hashes`, `motion_mesh_f1065` and the sliding suites of ADR 1232 row E, all unedited.
- Edit no existing test, golden, hash table or `baseline_hashes.rs`. If a new case key is added to the exported schema, name the keys and the Studio inventory rows it needs in the report and change no golden: that is the maintainer's to approve.
- Run every existing test file that exercises code you change, not only your own.
- Format: `cargo fmt -p` fails on this machine (os error 206); run `rustfmt --check` on every tracked .rs file of each crate you touch, and clippy with `-D warnings`, before any gate dispatch.
- Do not dispatch a gate with a test you know will fail; a known miss is kept as an ignored `*_known_miss` record with its limit unchanged.
- Gate: push only `gate/f1066-solved-rotation-sliding-explicit`, dispatch gate.yml with 4 shards, then hand back with first line `WAITING ON GATE: run <id>` and your after-gate steps; the lead resumes you when the run finishes. Push nothing else, merge nothing, never taskkill cargo, stop only processes you started.
- Do not merge main: F-1065 is sent back to reconcile with main first, and this branch follows it.
- Hand back: verdict by the registered rule, a table of check, limit, measured, met; mutations; shared files and public signatures changed; behaviour changes for existing cases; open questions each with a recommendation; `docs/roadmap/proposals/1233-F-1066.json` passing `scripts/roadmap_proposals.py check`.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
