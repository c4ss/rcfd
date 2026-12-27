# Brief: F-1603, a file that a `set` entry names stays inside the project

Branch: set-files-confined
Items: F-1603
ADR: 1688
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 16513

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal `start_run` with `set` `mesh.file=...` is confined to the project, in a draft pull request.

1. Find every place where an entry of `set` can name a file: mesh file, include and restart files, tables, profiles, mechanisms, external
   surfaces, output folders; the same for `new_case`, studies, chains and the command line of the project.
2. One rule in one place; refused at its key before anything is read or written. Cover `..`, absolute paths, links and junctions, other letter
   case on Windows, a quoted key and white space in the entry. The plain command line outside a project stays free. A planted fault.
3. A study does not notice that the contents of `mesh.file` changed: only here if the stored fingerprints of present studies stay equal, else
   a follow-up of its own.
4. No edit of an existing test, golden or mutation patch.

## Reading list

- docs/process/agent-rules.md 16513
