# Brief: F-1378 (lead, 2026-12-24)

Branch: f1378-spring-wall-start
Items: F-1378
ADR: 1469
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 65898

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's and holds the documents; it also read parts of `crates/rcfd-api/src/comp.rs`, `crates/rcfd-api/src/dynmesh.rs` and `crates/rcfd-fv/src/compressible.rs`.

## Goal

/goal The plate of a mass-spring-damper wall with wall_frame = "mesh" starts with the velocity its face has at the start time, taken from the motion of the case.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1432-f1354-registration-sponge-layer-and-spring-wall-of-a-case-on-a-moving-mesh.md 18933
- docs/adr/1452-f1368-registration-spring-wall-on-a-turning-face-and-under-oblique-waves-on-a-moving-mesh.md 15223
- docs/adr/1464-f1373-registration-sound-of-a-spring-wall-on-a-turning-face.md 14423

## Task

> Next item: your follow-up, now F-1378, ADR 1469: "Start of a spring wall on a mesh that already moves at the first step", acceptance as in docs/roadmap/proposals/1464-F-1373.json. The default of the library call and every case without the key keep their bits.
> If cases WITH wall_frame = "mesh" get other results, say so plainly in the ADR and hand-back: that key came with F-1368 in batch 20 and has not been on origin/main, so changing it is mine to allow, and I allow it; check with git cat-file or git grep on origin/main that this is true. Test files of F-1368 and F-1373 that are not on origin/main may be edited for that, named one by one in the hand-back; nothing that is on origin/main.
> New branch f1378-spring-wall-start in a new worktree from your tip merged with lead-batch20-1223. The machine is at 88 percent CPU: at most 1 build job and 2 test threads for now, one cargo command at a time. Rules otherwise as before; all mutation patches checked; hand-back with tip and what is not proven. No push.
