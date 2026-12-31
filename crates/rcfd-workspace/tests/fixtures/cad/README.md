CAD files for `cad_surface_f1534.rs` (ADR 1639). Made for this repository; no part of another project's files.

| File | What | Made with |
| --- | --- | --- |
| `box_mm.step` | box 20 x 30 x 40 mm | Open CASCADE 7.8, 2026-11-24, for the branch `cad-import` |
| `box_mm.igs` | the same box | Gmsh 4.15.2 with Open CASCADE 7.8, 2026-12-27; the author's name in the header replaced by `rcfd` |
| `pipe_mm.step` | pipe, radii 10 and 20 mm, length 50 mm | Gmsh 4.15.2 with Open CASCADE 7.8, 2026-12-27 |
| `<file>.stl` | what Gmsh 4.15.2 wrote from that file with the arguments of ADR 1639 D5 | `size` 0.02; `curvature_angle` 0.5 for the boxes, 1.05 for the pipe. For the pipe `size` 0.015 gives the same bytes |
