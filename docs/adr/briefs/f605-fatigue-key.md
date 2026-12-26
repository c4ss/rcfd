# Brief: F-605, spectral fatigue in the solid case file (2026-12-25)

Size (lead): done; 0; 0; 0; 164473

The size line copies the agent's own, as the lead gave none, except its last value, the sum of the reading list.

F-605: a `[fatigue]` section in the case file (method narrow-band or dirlik; stress = a component or a plane normal) that
reports damage rate and life per integration point. ADR 1537, branch `f605-fatigue-key` from `origin/main`.

- The library computes this already; the item is the key, the refusals and the output. Show that the case-file run gives the
  library's numbers and one hand-checkable value (narrow-band against its closed form).
- `stress = "von-mises"` is refused with the reason of ADR 0516; a key that is not read gives a located error; a case without
  the section keeps its bits and the baseline hashes.
- The output says which stress, which method and which S-N data gave the life; missing material data is an error, never a
  guessed value.
- Limits are fixed and committed before the first run; at least one planted fault is caught by its own test. An edit of a golden
  that only adds entries is approved, with its diff in the ADR; any other edit of an existing test stops and is reported.
- Tests run on hosted runners. Hand back as a draft pull request against main.

## Reading list

- crates/rcfd-api/src/solid_case/random_keys.rs 11392
- crates/rcfd-fem/src/random.rs 56477
- crates/rcfd-fem/src/fatigue.rs 40075
- docs/adr/0516-f589-registration-first-and-fourth-spectral-moments-of-a-random-stress-component-for-broadband-fatigue.md 29294
- docs/adr/1278-f565-registration-random-response-in-the-case-file.md 27235
