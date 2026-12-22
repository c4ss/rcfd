---
type: source
tags: [adr-thread, hdf5, cgns, import, robustness]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: reading HDF5 without a library, for CGNS (F-014, F-1231)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (one scoping record and registrations with result addenda), December 2026.
**How read:** the addenda of ADR 1210 and the result sections of the others were read in full, and the numbers here come from them; the designs were read by a script-made digest only.

A CGNS mesh is an HDF5 file. rcfd takes no HDF5 library (ADR 0048 D7), so it reads the format itself, from the public specification, with the `miniz_oxide` decompressor it already had. ADR 1210 split the work into parts: A the core, B chunked and filtered data, C dense groups and attributes, D the CGNS mesh reader, and the export. Parts D (ADR 1214) and the export (ADR 1216) are on [[adr-thread-mesh-file-readers]]. ADR number 1215 was not issued.

## Current state

- **The reader is in the library as `rcfd_io::hdf5`** and serves the CGNS reader ([[rcfd-io]]).
- **It is hardened against damaged files.** Each part cut or changed its test files thousands of times; none gave a panic.
- **Parts A, B and C are partial** by their own rules. Part A missed the clippy check and one mutation; parts B and C each missed a gate check because an older test expected a refusal that no longer happens. Three such stale cases were removed with the maintainer's approval (ADR 1217).
- **An unallocated chunk now reads as its fill value** (F-1231 done, ADR 1239).
- **Two public files from cgns.org were read** (ADR 1210 Addendum 3), and neither gave a mesh. `sqnz_s` is refused, because it is structured with 12 zones. `particles_example` is parsed, but its mesh is refused: cell 31 has a degenerate face, and 50 of its 2583 faces have zero area. Its values confirm the type numbers 22 for `NGON_n` and 23 for `NFACE_n`. The numbers of the standard shapes are still not confirmed by an outside file.
- **The format registry still says `NotSupported` for `cgns` and `hdf5`.** ADR 1218 changed the rows, and its Amendment 1 put them back by the maintainer's decision of 2026-12-17.

> [!warning] Contradiction
> The gap of F-014 in `docs/roadmap.json` (d9f1af34a) lists "unallocated chunks" as refused. ADR 1239 (F-1231, done) reads them, and says itself that the sentence no longer holds. The same gap calls the element type numbers unconfirmed; ADR 1210 Addendum 3 confirms two of them.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1210](../../docs/adr/1210-cgns-and-hdf5-reading-and-export-scoping-record.md) | 2026-12-16 | scoping record | F-014 | Our own reader, in which parts? | parts A to D and the export; five addenda |  |
| [1211](../../docs/adr/1211-f014-registration-read-only-hdf5-reader-core.md) | 2026-12-16 | registration | F-014, part A | Superblock, groups, contiguous and compact data | partial: L1 (clippy) missed, mutation M5 not caught by the check named for it |  |
| [1212](../../docs/adr/1212-f014-registration-hdf5-chunked-storage-and-filters.md) | 2026-12-16 | registration | F-014, part B | Chunked and filtered data | partial: D1 and G1 missed | 1217 (the stale cases) |
| [1213](../../docs/adr/1213-f014-registration-hdf5-dense-groups-and-attributes.md) | 2026-12-16 | registration | F-014, part C | Dense groups and attributes | partial: L1, C4 and G1 missed; the corrected C4b met | 1217 (the stale cases) |
| [1217](../../docs/adr/1217-f014-amendment-adr-1211-c8-three-stale-cases-removed.md) | 2026-12-17 | registration (test change) | F-014 | Three stale refusal cases | removed, 13 cases to 10; approved by the maintainer |  |
| [1218](../../docs/adr/1218-f103-amendment-adr-1216-registry-rows-of-cgns-and-hdf5.md) | 2026-12-17 | registration | F-014, F-103 | Registry rows of CGNS and HDF5 | changed, then put back by Amendment 1 |  |
| [1239](../../docs/adr/1239-f1231-registration-hdf5-fill-value-of-unallocated-chunks.md) | 2026-12-18 | registration | F-1231 | The fill value of an unallocated chunk | done; hosted gate run 50278161402 |  |

## Key numbers and limits

- **ADR 1211:** 48 data sets and 96 reads; 12 080 shortened or corrupted files without a panic. Mutation M5 escaped check N1, and check N2 finds it (231 panics). The start value 0 of the lookup3 checksum is confirmed on two public files (ADR 1214).
- **ADR 1212:** 6792 shortened or corrupted files; 11 of 11 mutations caught. Refused by name: paged fixed arrays, and extensible arrays with data blocks.
- **ADR 1213:** 41 200 shortened or inverted files without a panic; 7 of 7 mutations caught.
- **ADR 1239:** all of F1 to F5 met; 8528 shortened or corrupted files; 8 of 8 mutations caught. A read is bounded at $2^{30}$ bytes.
- **ADR 1210 Addendum 4:** hosted gate run 50032857856, 6994 tests passed and none failed.

## Open questions

- A CGNS file with the standard element shapes, written by the CGNS library, whose terms allow it in the repository (F-014).
- The fill value of unallocated contiguous storage is an item of its own in the roadmap.

## Related

- [[adr-thread-mesh-file-readers]], [[doc-interchange-formats]], [[doc-mesh-import]], [[rcfd-io]], [[mutation-testing]]
- [[adr-thread-founding-decisions]] (few dependencies), [[roadmap-meshing-and-mesh-formats]], [[roadmap-post-processing-and-output]]
