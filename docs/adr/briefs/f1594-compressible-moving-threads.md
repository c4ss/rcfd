# Brief: F-1594, the compressible solver on a moving mesh uses the threads it is given

Branch: compressible-moving-threads
Items: F-1594
ADR: 1679
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 57985

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The acceptance of F-1594, as quoted in ADR 1679, in a draft pull request that compiles and whose static checks are clean.

1. Registration first, then the code and its tests. No test, no benchmark on the maintainer's machine.
2. Branch from origin/main. F-1554 (pull request 1523) also changes `dynmesh.rs`: keep any change there small.
3. The recorded hashes and existing tests are not edited.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1473-f1185-registration-parallel-kernels-with-the-bits-of-one-thread.md 41472
