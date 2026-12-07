# For an agent entering this repository

- **Process:** [docs/process.md](docs/process.md). Branch, run the checks it lists (fmt, clippy with warnings as errors,
  tests), no ADR registration.
- **Clean-room:** every algorithm comes from published literature or first principles, from sources that were read.
  Vendor documentation is never a source. See [CONTRIBUTING.md](CONTRIBUTING.md).
- **Fixed rules:** defaults stay bit-identical; baseline hashes and golden files are never re-recorded; existing tests are
  not weakened.
- **Commits:** plain messages, no trailers, no Co-Authored-By.
- **Studio work** also follows [docs/studio-guardrails.md](docs/studio-guardrails.md).
- **Where things live:** open work in [docs/roadmap.md](docs/roadmap.md), how each part works in
  [docs/design/](docs/design/README.md). `docs/adr/` and `docs/investigations/` are frozen history.
