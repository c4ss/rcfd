# Brief: F-1497, a closed surface with named regions becomes a volume mesh from the project tools and the command line (lead, 2026-12-27)

Branch: surface-to-volume
Items: F-1497
ADR: 1623
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; not given

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

> A closed surface with named regions becomes a volume mesh from the project tools and the command line. The cylinder-in-box STL gives the library chain's mesh bit for bit; regions become patches; an open surface is refused by place and nothing is written; a rebuild gives equal bytes. Claude can go from an STL (and OBJ, glTF, which rcfd-io reads) in the project folder to a run without writing a file by hand; the answer names cells, quality and where the surface is open or bad; extend build_mesh by a surface source or another existing tool, no new tool, request list below 99,200 bytes. Design the recipe step so that layers and a size field can be appended as options of the same step, and write that interface down early. Take 85 degrees as the hard limit for this item and report the share above 70 with a registered bound.

## Reading list

- docs/process/agent-rules.md 17000
- crates/rcfd-workspace/src/build.rs 34000
- crates/rcfd-mesh/src/surface.rs 28000
- crates/rcfd-io/tests/stl_cylinder_in_box.rs 7000
