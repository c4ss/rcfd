# Brief: seven items the audit of 2026-12-22 set back to partial (the lead's messages of 2026-12-22)

The lead gave this task by message, without a brief file. The agent copied it here before the first registration. The lead gave no size: the
fifth value is the sum of the reading list, the others are open.

Branch: audit-gaps-1222
Items: F-070, F-203, F-323, F-760, F-832, F-875, F-1024, F-1204
ADR: 1335, 1336, 1337, 1338, 1339
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 146923

## Goal

> Next: the other items your audit set back to partial. Look at F-070, F-203, F-323, F-760, F-832, F-875 and F-1024 (F-1079, F-1209 and F-1153 are in other hands) and say for each in one line what closes it, how long the runs take and whether an existing test must change. Then close the ones that need only measurement or a small addition, cheapest first, each with its own ADR (1335 onward, one each) and one branch audit-gaps-1222 off 7e7b98342. Limits come from each acceptance and are registered before the run; a miss is recorded with its cause, not tuned away. For a gap that needs real development, write the follow-up item's text instead (title, deps, acceptance) and leave the code.
> CARGO_BUILD_JOBS=2, few test threads: the push run is still testing here. No edit of an existing test.
> /goal Every one of the seven gaps is either measured closed, measured missed, or has an entered-ready follow-up item.

The second message, after the agent's survey:

> Go on as listed. F-1204 is with nobody: take it, and close it by its own acceptance with its own proposal.
> F-070: only with a container engine that is already installed and running on this machine, an official public ParaView image pinned by digest, no network for the run itself, only the files you generate mounted, and your own container and image removed at the end. If that is not available, use a hosted job instead; install nothing.
> F-323: new opt-in as a library setting first; a case key only if the acceptance asks for one, with additive schema rows.
> F-1024: any change to an importer's output for existing files must be additive; name the goldens that see it.
> Report F-760 and F-070 together, then the rest.

The split: F-760 by ADR 1335, F-070 by ADR 1336, F-1204 and with it F-875 by ADR 1337, F-323 by ADR 1338, F-1024 by ADR 1339; F-203 and
F-832 need development and get the text of a follow-up item.

## Reading list

- docs/adr/0685-f760-registration-adr-text-for-the-25-unmapped-integration-test-binaries.md 16700
- docs/adr/0705-f769-registration-adrs-for-the-five-feature-groups-that-no-adr-describes.md 22993
- docs/adr/1119-f971-registration-a-published-rotating-cantilever-reproduced-by-the-solid-solver.md 32508
- docs/adr/0230-f323-registration-droplet-feedback-and-exchange-record.md 36497
- docs/adr/0990-f1024-registration-import-mesh-length-unit-sidecar-and-warnings.md 38225
