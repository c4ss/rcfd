# Changelog

What changed in each release of rcfd, newest first, written for people who use it. Each release has its version and date, and
groups its changes as Added, Changed, Deprecated, Removed, Fixed and Security, followed by Known limitations where a release has
them. Changes merged since the last release are under Unreleased.

Before 1.0 a minor version (0.1 to 0.2) may break command-line options, case files, MCP tools, the service protocol, the UDF ABI,
the Python functions, output formats or default numerical results; a patch version (0.1.0 to 0.1.1) does not.

[docs/releasing.md](docs/releasing.md) says what a version number promises and how a release is made.
[docs/ROADMAP.md](docs/ROADMAP.md) holds the full per-item record, and `docs/adr/` holds the decision records.

## Unreleased

Nothing yet.

## 0.1.0 - not yet released

The first release. Everything in it is new.

rcfd is early-stage software. It has not been validated for engineering decisions, must not be used for safety-critical work, and
comes with no warranty. Of the 1078 roadmap items, 634 are done, 284 partly done and 160 not started; a partly done item works for some
cases and its roadmap note states the gap.

### Added

* A finite-volume solver for incompressible and compressible flow on unstructured meshes, with a range of turbulence models, heat
  transfer, species transport and one-way coupled particle tracking.
* Mesh import and export in common formats, a mesh quality check, and VTK output.
* The `rcfd` command-line tool, a JSON-RPC solver service, and an MCP server through which an AI assistant can set up, run and read
  cases.
* A Python package that drives the command-line tool (no wheel; see `docs/python.md`) and sandboxed WebAssembly user functions
  (`docs/udf-abi.md`).
* For the computer-fan target, the parts that do not need a converged fan solve: parametric blade geometry and sector meshes,
  tolerance tools, a reduced-order fan performance model, rotor-dynamics checks and a design ledger that keeps every variant.
* For the new desktop application (Studio), its libraries, tested without a window: the project folder format, a background run
  service and a time-series store. (The wgpu render core and the Claude Code bridge library `rcfd-claude` of the egui Studio were
  removed with it, F-449 and F-838.)
* Tutorials that the test suite executes, a validation data pack with fetch scripts and checksums, and a suite of about 7,500 tests
  whose numeric limits were written down before each run.

### Known limitations

* The FAN-01 reference fan does not reach its operating point. The steady rotating-frame solve stalls, the comparison with the
  measured fan misses, and the cause has not been found ([fan milestone](docs/milestone-fan.md)). No fan prediction in this
  release is validated against measurement.
* Fan noise: the FW-H solver, the tonal estimate and the broadband proxies exist, but none is validated.
* The structural solver (`docs/structural-solver.md`) is new: many of its roadmap items are partly done and none is validated
  against measurement.
* Sliding-mesh transient solves run from a case file, laminar or with k-omega SST, but no rotor-stator interaction is
  validated against measurement.
* The old desktop app is frozen and the new one has no window yet.
* The CUDA backend is optional and off by default. Without a GPU, the GPU tests skip and count as passed.
* The project's own test gate, the full check of a commit, runs on `main` in CI on Windows, not before each merge. Linux is checked by CI (build, clippy,
  unit tests); macOS is not checked.
* The Rust crates are not published and their library API may change in any release.
