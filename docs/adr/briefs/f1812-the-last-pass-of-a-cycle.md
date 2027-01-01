# Brief: F-1812, a cycle with friction that does not repeat writes its last pass

Branch: f1812-last-pass
Items: F-1812
ADR: 1868
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; -; -; -; 32336

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal A user's run of `state_path = "cycle"` crept towards repeating for more than an hour. It was stopped, and there was no file. With `max_passes` reached it would have ended with an error and no file either.

1. Each pass writes its change into the log: the value that `repeat_tolerance` judges, the node, state and contact where it is largest, and how many nodes are above the tolerance. So one sees creep or flapping.
2. At `max_passes` the last pass is written with the verdict "not repeated", its change and the changes of the passes before, and the run ends with exit 5, as a flow run that did not converge. A loud warning stands in the report and in the files of the run, and what reads such a result says so. An existing test that wants the old error goes to the maintainer.
3. A stop (`--stop-file`, the stop of the run service) ends after the pass in hand and writes it with the same verdict. A second stop ends at once, as today.
4. If cheap: an estimate of what is still missing from the ratio of the last changes, only when they fall steadily, and named an estimate.

Base: the solid stack. No key is needed.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1737-f1656-registration-fatigue-states-with-contacts-friction-and-preloads.md 15823
